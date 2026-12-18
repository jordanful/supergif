"""Build the two deterministic low-color fixtures used to evaluate i61."""
import random
import subprocess
from pathlib import Path

OUT = Path('work/palette-fixtures')
WIDTH, HEIGHT = 224, 120


def write(name, frames):
    subprocess.run([
        'ffmpeg', '-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgb24',
        '-s', f'{WIDTH}x{HEIGHT}', '-r', '20', '-i', '-', '-c:v', 'ffv1',
        '-pix_fmt', 'bgr0', '-fflags', '+bitexact', OUT / f'{name}.mkv'
    ], check=True, input=b''.join(frames))


def tiles(palette, count, dx, dy):
    return [b''.join(palette[((x + t*6)//dx + y//dy) % len(palette)]
                     for y in range(HEIGHT) for x in range(WIDTH))
            for t in range(count)]


if __name__ == '__main__':
    OUT.mkdir(exist_ok=True, parents=True)
    colors = [bytes([v*13, 205-v*9, 249-v*12]) for v in range(15)]
    write('tiles', tiles(colors, 12, 4, 6))
    rng = random.Random(1914)
    palette = [bytes((121 + (i % 8)*18, (i//8 % 8)*16, (i//64)*31)) for i in range(256)]
    first = [b''.join(rng.choices(palette, k=WIDTH*HEIGHT)) for _ in range(16)]
    colors = [bytes((i*3, 128+i*2, 254-i*3)) for i in range(63)]
    rest = tiles(colors, 10, 3, 4)
    write('palette-cut', first + rest + [rest[-1]]*2)
