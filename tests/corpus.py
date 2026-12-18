#!/usr/bin/env python3
"""Validate saved container structure, sizes and, optionally, recompute metrics."""
import argparse
import hashlib
import json
import math
import subprocess as sp
from pathlib import Path
import sys

from format import inspect
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bench


def cross_decode(gif, w, h, n):
    """Compare composited pixels from independent decoders, without resampling."""
    from PIL import Image

    command = [*bench.FF, '-xerror', '-i', gif, '-fps_mode', 'passthrough',
               '-pix_fmt', 'rgb24', '-f', 'rawvideo', '-']
    with Image.open(gif) as im, sp.Popen(command, stdout=sp.PIPE) as process:
        try:
            assert im.n_frames == n and im.info['loop'] == 0, gif
            for i in range(n):
                im.seek(i)
                assert im.info['duration'] == 50 and im.size == (w, h), (gif, i)
                rgba = im.convert('RGBA')
                assert rgba.getextrema()[3] == (255, 255), (gif, i, 'partially transparent canvas')
                rgb = process.stdout.read(3 * w * h)
                assert rgba.convert('RGB').tobytes() == rgb, (gif, i, 'different pixels')
            assert process.stdout.read(1) == b'', (gif, 'extra FFmpeg frames')
            assert process.wait() == 0, gif
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('methods', nargs='+')
    parser.add_argument('--cross-decode', action='store_true',
                        help='check FFmpeg against Pillow for each displayed frame')
    parser.add_argument('--rescore', action='store_true')
    parser.add_argument('--samples', type=Path, default=Path('samples'))
    args = parser.parse_args()
    checked = images = local = 0
    for src in sorted(args.samples.rglob('*.mkv')):
        with src.open('rb') as f:
            digest = hashlib.file_digest(f, 'sha256').hexdigest()[:12]
        root = Path('work/full') / (src.stem+'-'+digest)
        w, h, n = bench.prepare(src, root, False)
        for method in args.methods:
            gif = root/(method+'.gif')
            data = json.loads((root/(method+'.json')).read_text())
            assert data['bytes'] == gif.stat().st_size, gif
            tables = inspect(gif, w, h, n, 5)
            if args.cross_decode:
                cross_decode(gif, w, h, n)
            if args.rescore:
                fresh = bench.measure(root, gif, w, h, n, True)
                for k, val in fresh.items():
                    if val is None or data[k] is None:
                        assert val == data[k], (gif, k)
                    else:
                        assert math.isclose(val, data[k], rel_tol=1e-7, abs_tol=1e-8), (gif, k, val, data[k])
            checked += 1
            images += n
            local += tables
            print(method, src.stem, n, 'frames,', tables, 'local tables', flush=True)
    assert checked
    print(f'Validated {checked} GIFs, {images} frames, {local} local tables')


if __name__ == '__main__':
    main()
