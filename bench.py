#!/usr/bin/env python3
"""Generate rate/distortion observations on a common, opaque RGB24 timeline."""
from concurrent.futures import ThreadPoolExecutor
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess as sp
import time

os.chdir(Path(__file__).resolve().parent)
os.environ.setdefault('RAYON_NUM_THREADS', '8')
if not shutil.which("cargo") and Path('/opt/homebrew/opt/rustup/bin/cargo').exists():
    os.environ['PATH'] = '/opt/homebrew/opt/rustup/bin:' + os.environ['PATH']
FF = ['ffmpeg', '-hide_banner', '-loglevel', 'error', '-nostdin', '-y']
SCORE = 'metrics/target/release/gif-score'
ENC = 'target/release/supergif'
LOG = Path('BENCHMARKS.md')


def run(*args, capture=False):
    result = sp.run(list(map(str, args)), check=True, stdout=sp.PIPE if capture else None)
    return result.stdout.decode().strip() if capture else None


def probe(path, stream=False):
    options = ['-show_streams'] if stream else ['-min_delay', '0', '-show_frames',
               '-show_entries', 'frame=pts,duration,width,height']
    obj = json.loads(run('ffprobe', '-v', 'error', '-select_streams', 'v:0',
                         *options, '-of', 'json', path, capture=True))
    return obj['streams'][0] if stream else obj['frames']


def prepare(src, root, quick):
    ref = root/'ref.rgb'
    stream = probe(src, True)
    w, h = stream['width'], stream['height']
    if quick and w > 320:
        w, h = 320, round(160*h/w)*2
    if not ref.exists():
        run(*FF, '-noautorotate', '-i', src, '-an', '-vf', f'fps=20,scale={w}:{h}:flags=lanczos',
            *(['-frames:v', 40] if quick else []), '-pix_fmt', 'rgb24', '-f', 'rawvideo', root/'tmp.rgb')
        (root/'tmp.rgb').replace(ref)
    n, r = divmod(ref.stat().st_size, 3*w*h)
    assert n and not r
    ppm = root/'ref.ppm'
    if not ppm.exists():
        stride = 3 * w * h
        header = f'P6\n{w} {h}\n255\n'.encode()
        tmp_ppm = root/'tmp.ppm'
        with ref.open('rb') as src_f, tmp_ppm.open('wb') as dst_f:
            for _ in range(n):
                dst_f.write(header)
                dst_f.write(src_f.read(stride))
        tmp_ppm.replace(ppm)
    ts = root/'ref.ts'
    if not ts.exists():
        ts.write_text('# timecode format v2\n' + '\n'.join(str(i * 50) for i in range(n)) + '\n')
    return w, h, n


def measure(root, gif, w, h, n, strict):
    frames = probe(gif)
    t = 0
    for f in frames:
        if f['pts'] != t or f['duration'] < 2 or (w,h) != (f['width'], f['height']):
            raise ValueError(f'{gif}: invalid geometry, delay or timestamps {f}')
        t += f['duration']
    if t != n*5 or (strict and any(f['duration'] != 5 for f in frames)):
        raise ValueError(f'{gif}: got {t}cs for {n} input frames')
    rgb = gif.with_suffix('.decoded.rgb')
    run(*FF, '-xerror', '-i', gif, '-vf', 'fps=20', '-pix_fmt', 'rgb24', '-f', 'rawvideo', rgb)
    scores = run(SCORE, w, h, root/'ref.rgb', rgb, capture=True)
    rgb.unlink()
    d, p95, flicker, count = map(float, scores.split())
    return dict(bytes=gif.stat().st_size, d=d*1000, p95=p95*1000,
                flicker=flicker if count else None, static=int(count))


def baselines(root, w, h, dense=False):
    inp = ['-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{w}x{h}', '-framerate', 20,
           '-i', root/'ref.rgb']
    settings = [(256, 'sierra2_4a'), (128, 'sierra2_4a'), (64, 'sierra2_4a'),
                (256, 'bayer'), (256, 'none')]
    if dense:
        settings += [(k, d) for k in range(224, 0, -32) for d in ('none', 'sierra2_4a')
                     if (k, d) not in settings]
    for k, dith in settings:
        name = f'ff-{k}-{dith}'
        graph = f'split[a][b];[a]palettegen=max_colors={k}[p];[b][p]paletteuse=dither={dith}'
        yield name, [*FF, *inp, '-filter_complex', graph, '-loop', 0]
        yield name.replace('ff-', 'lossy80-'), ['gifsicle', '-O3', '--lossy=80',
                                                 root/(name+'.gif'), '-o']
    if shutil.which('gifski'):
        run(*FF, *inp, '-compression_level', 1, root/'f%06d.png')
        for q in [90, 75, 50, 100] + ([95, 98, 99] if dense else []):
            yield f'gifski-{q}', ['gifski', '-q', '-r', '20', '-W', w, '-H', h,
                                  '-Q', q, *sorted(root.glob('f*.png')), '-o']
        for f in root.glob('f*.png'):
            f.unlink()


def log(line):
    print(line, flush=True)
    with LOG.open('a') as f:
        f.write(line+'\n')


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--samples', type=Path, default='/samples' if Path('/samples').is_dir() else 'samples')
    ap.add_argument('--quick', action='store_true', help='first 40 frames, at most 320 pixels wide')
    ap.add_argument('--baseline', action='store_true')
    ap.add_argument('--dense', action='store_true',
                    help='expand baseline palette and quality sweeps for BD-rate')
    ap.add_argument('--name', help='experiment name, one path component')
    ap.add_argument('--note', default='')
    ap.add_argument('--only', help='restrict to a single clip by stem')
    ap.add_argument('--jobs', type=int, default=1, help='encode independent clips concurrently')
    ap.add_argument('--resume', action='store_true', help='skip previously measured baseline settings')
    ap.add_argument('--development', action='store_true', help='omit aerial, flight and terminal holdouts')
    ap.add_argument('--args', default='', help='extra encoder arguments, e.g. --args="--rate 2"')
    args = ap.parse_args()
    if args.dense and not args.baseline:
        ap.error('--dense requires --baseline')
    if not args.baseline and (not args.name or Path(args.name).name != args.name or args.name.startswith(('ff-', 'lossy80-', 'gifski-'))):
        ap.error('provide --baseline or --name NAME')
    sources = sorted(s for s in args.samples.rglob('*') if s.is_file()
                     and s.suffix.lower()[1:] in
                     'mkv mp4 avi mov webm y4m mpg mpeg m4v wmv ts m2ts flv ogv 3gp gif'.split()
                     and (not args.development or s.stem not in ('aerial','flight','terminal'))
                     and (not args.only or s.stem == args.only))
    if not sources:
        ap.error('no clips found, run ./samples.sh')
    run('cargo', 'build', '--release', '--locked', '--manifest-path', 'metrics/Cargo.toml')
    if not args.baseline:
        run('cargo', 'build', '--release', '--locked')
    rev = run('git', 'rev-parse', '--short', 'HEAD', capture=True)
    if run('git', 'status', '--porcelain', '--', '.', ':!BENCHMARKS.md', capture=True):
        rev += '*'
    mode = 'quick' if args.quick else 'full'
    if args.jobs < 1:
        ap.error('--jobs must be positive')
    if args.jobs>1:
        os.environ['RAYON_NUM_THREADS']=str(max(1,8//args.jobs))
    def process(src):
        lines=[]
        log=lines.append
        with src.open('rb') as stream:
            digest = hashlib.file_digest(stream, 'sha256').hexdigest()[:12]
        root = Path('work')/mode/(src.stem+'-'+digest)
        root.mkdir(exist_ok=True, parents=True)
        w,h,n = prepare(src, root, args.quick)
        if args.baseline:
            jobs = baselines(root, w, h, args.dense)
        else:
            if not (root/'ff-256-sierra2_4a.json').exists():
                ap.error(f'run --baseline with the same sample and resolution before scoring {src}')
            jobs = [(args.name, [ENC, '--ppm', root/'ref.ppm', '--timestamps', root/'ref.ts', *args.args.split()])]
        basefile = root/'ff-256-sierra2_4a.json'
        log(f'\n### {mode} · {src.name} ({digest}) · {w}×{h}, {n} frames · {rev}\n')
        if args.note or args.args:
            log(f'{args.note} {args.args}'.strip()+'\n')
        log('| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |')
        log('|:--|--:|--:|--:|--:|--:|--:|--:|')
        if args.jobs>1:
            lines.insert(1,f'Concurrent run, up to {args.jobs} clips at once.\n')
        for name, cmd in jobs:
            if args.baseline and args.resume and (root/(name+'.json')).is_file() and (root/(name+'.gif')).is_file():
                continue
            out = root/(name+'.gif')
            print('Encoding',src.name,name,flush=True)
            start = time.perf_counter()
            run(*cmd, out)
            elapsed = time.perf_counter()-start
            result = measure(root,out,w,h,n,not args.baseline)
            result.update(name=name, revision=rev, seconds=elapsed, args=args.args,
                          command=list(map(str,cmd)), jobs=args.jobs, source=src.name, digest=digest)
            (root/(name+'.json')).write_text(json.dumps(result,indent=2))
            base = json.loads(basefile.read_text())
            size, d, f = result['bytes'], result['d'], result['flicker']
            flick = '—' if f is None else f'{f:.4f}'
            log(f"| {name} | {size/1000:.2f} | {100*(size/base['bytes']-1):+.2f}% | {d:.5f} | "
                f"{d-base['d']:+.5f} | {result['p95']:.5f} | {flick} | {elapsed:.3f} |")


        if any(line.startswith('| ') and not line.startswith('| Method') for line in lines):
            return '\n'.join(lines)
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        for result in pool.map(process, sources):
            if result:
                log(result)


if __name__ == '__main__':
    main()
