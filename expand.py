#!/usr/bin/env python3
"""Fetch checksummed Commons originals and build the additional 20 fps corpus.
See CORPUS.md for authors, licensing, excerpts and test split.
"""
import hashlib
from pathlib import Path
import subprocess as sp
import os

os.chdir(Path(__file__).resolve().parent)
CACHE = Path('work/sources')
DEST = Path('samples')
FF = ['ffmpeg', '-v', 'error', '-nostdin', '-y']
SOURCES = {
    'terminal': ('7/7b/EDEX-UI_terminal_emulator.webm', '18161a5b0921464b15d4e6abc3216b07817e4c525a420e77f568e6c92d693cad'),
    'surf': ('2/21/Body_surfing_a_wave.webm', 'c8d5875f7b9c87a2f486d46d5fa97434726227444f69356bed0b56a802ceed99'),
    'train': ('6/62/Train_street_20220807_1205.webm', '44bcf562fef0b01951a0c0d9b1bcb4c7618557e099139459fd5f97cd59c21bda'),
    'sunset': ('4/47/Clouds_at_sunset_(time_lapse).webm', '3cf9cba55da490fbb7b71b73af74c8b115e091e590647ec2c500f53af9fcbfd1'),
    'wiki': ('3/34/Screen_Recording_2026-03-20_at_6.49.19_PM.webm', '9f4dfff5cbff8e8d6d2c45e0e8765d4344a1b554b999f8ed1d8b2aa4f9e383b4'),
    'flight': ('2/2d/Flight_over_clouds.webm', 'b9fb9f05b919a6f45248fdfd463bde2421fbd1c33d31560a8c3d124d232298f2'),
    'aerial': ('d/da/Aerial_Surfing.webm', '8a37f1dee61ce8c227f0718cdc0aebfd499a56b0de0282eace82209d7699b4f9'),
}
CLIPS = {
    'terminal': (253, 640, 360),
    'train': (0, 270, 480),
    'surf': (6, 640, 360),
    'sunset': (2, 512, 288),
    'wiki': (10, 854, 408),
    'flight': (3, 270, 480),
    'aerial': (0, 854, 480),
}
# Use disjoint time ranges for the mixed edit. First quick window contains one cut.
EDIT = [('sunset',16), ('surf',1), ('wiki',21), ('surf',12), ('sunset',24)]


def source(key):
    suffix, sha = SOURCES[key]
    path = CACHE / Path(suffix).name
    tmp = path.with_suffix('.part')
    if not path.exists():
        sp.run(['curl', '-fsSL', '--retry', '3',
                'https://upload.wikimedia.org/wikipedia/commons/'+suffix, '-o', tmp],check=True)
    with (path if path.exists() else tmp).open('rb') as f:
        if hashlib.file_digest(f, 'sha256').hexdigest() != sha:
            raise ValueError(f'checksum mismatch for {suffix}')
    if not path.exists():
        tmp.rename(path)
    return path


def make(name, parts, w, h):
    output = DEST/f'{name}.mkv'
    if output.exists():
        return
    temp = CACHE/f'{name}.mkv'
    sink = [*FF,'-f','rawvideo','-pix_fmt','bgr0','-s',f'{w}x{h}','-r','20',
            '-i','pipe:0','-c:v','ffv1','-fflags','+bitexact',temp]
    with sp.Popen(sink,stdin=sp.PIPE) as p:
        for key, start in parts:
            vf=f'fps=20,scale={w}:{h}:flags=lanczos:force_original_aspect_ratio=increase,crop={w}:{h}'
            sp.run([*FF,'-ss',str(start),'-i',source(key),'-an','-vf',vf,
                    '-frames:v',str(100//len(parts)),'-f','rawvideo','-pix_fmt','bgr0','pipe:1'],
                   stdout=p.stdin,check=True)
    if p.returncode:
        raise RuntimeError(f'Error creating {name}')
    count=sp.check_output(['ffprobe','-v','error','-count_packets','-select_streams','v:0',
                           '-show_entries','stream=nb_read_packets','-of','csv=p=0',temp])
    if int(count)!=100:
        raise ValueError(f'{name} has {count!r} frames')
    temp.replace(output)
    print(output,flush=True)


if __name__=='__main__':
    CACHE.mkdir(parents=True,exist_ok=True)
    DEST.mkdir(exist_ok=True)
    for key,(start,w,h) in CLIPS.items():
        make(key,[(key,start)],w,h)
    make('edit',EDIT,512,288)
