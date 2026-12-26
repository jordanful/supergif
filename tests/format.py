"""Check emitted blocks and cross-decode fixtures with FFmpeg (and gifsicle when installed)."""
import random
import shutil
import struct
import subprocess as sp
import tempfile
from pathlib import Path

ENC = 'target/release/supergif'


def write_timestamps(path, timestamps_ms):
    lines = ['# timecode format v2', *(str(t) for t in timestamps_ms)]
    path.write_text('\n'.join(lines) + '\n')


def write_ppm(path, w, h, data):
    stride = 3 * w * h
    header = f'P6\n{w} {h}\n255\n'.encode()
    with path.open('wb') as f:
        for pos in range(0, len(data), stride):
            f.write(header)
            f.write(data[pos:pos + stride])


def inspect(gif, w, h, frames, delay):
    delays = [delay] * frames if isinstance(delay, int) else list(delay)
    assert len(delays) == frames
    buf = gif.read_bytes()
    assert buf[:6] == b'GIF89a' and buf[-1:] == b';'
    screen = buf[10]
    global_bits = (screen & 7) + 1
    assert 2 <= global_bits <= 8 and screen & 248 == 240
    assert struct.unpack_from('<HHBBB', buf, 6) == (w, h, screen, 0, 0)
    loop = b'\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0'
    pos = 13 + (3 << global_bits)
    assert buf[pos:pos + len(loop)] == loop
    pos += len(loop)
    locals_used = 0
    for i in range(frames):
        assert buf[pos:pos + 4] == b'\x21\xf9\x04\x05'
        gce = struct.unpack_from('<HBBB', buf, pos + 4)
        x, y, r, b, flags = struct.unpack_from('<HHHHB', buf, pos + 9)
        assert r > 0 and b > 0 and x + r <= w and y + b <= h
        if i == 0:
            assert (x, y, r, b) == (0, 0, w, h)
        assert flags == 0 or 129 <= flags <= 135
        bits = (flags & 7) + 1 if flags else global_bits
        assert gce == (delays[i], (1 << bits) - 1, 0, 44), (i, gce, delays[i])
        pos += 18
        if flags:
            locals_used += 1
            pos += 3 << bits
        assert buf[pos] == bits and buf[pos + 1] > 0
        pos += 1
        while buf[pos]:
            pos += 1 + buf[pos]
        pos += 1
    assert pos == len(buf) - 1
    return locals_used


def run():
    has_gifsicle = shutil.which('gifsicle') is not None
    with tempfile.TemporaryDirectory() as root:
        root = Path(root)
        ppm = root / 'frame.ppm'
        ts = root / 'timestamps.txt'
        gif = root / 'test.gif'
        unpacked = root / 'flat.gif'

        def decode(path):
            return sp.check_output([
                'ffmpeg', '-v', 'error', '-xerror', '-i', path,
                '-fps_mode', 'passthrough', '-pix_fmt', 'rgb24', '-f', 'rawvideo', '-',
            ])

        def case(w, h, fps, data, exact=True, rate=1):
            n = len(data) // (w * h * 3)
            write_ppm(ppm, w, h, data)
            write_timestamps(ts, [i * (1000 // fps) for i in range(n)])
            sp.run([ENC, '--ppm', ppm, '--timestamps', ts, '--rate', str(rate), gif], check=True)
            expected_delay = 10 if n == 1 else 100 // fps
            inspect(gif, w, h, n, expected_delay)
            actual = decode(gif)
            assert len(actual) == len(data)
            if has_gifsicle:
                sp.run(['gifsicle', '--unoptimize', gif, '-o', unpacked], check=True)
                assert actual == decode(unpacked)
            if exact:
                assert actual == data

        red, green, blue = b'\xff\0\0', b'\0\xff\0', b'\0\0\xff'
        for fps in [1, 2, 4, 5, 10, 20, 25, 50]:
            case(1, 1, fps, red + red + blue)
        # Even a color seen once outside the training sample must survive.
        ramp = b''.join(bytes([v, v // 3, 254 - v]) for v in range(255))
        case(255, 1, 20, ramp + ramp[3:] + ramp[:3])
        case(512, 512, 20, red * 262143 + blue)
        case(13, 17, 20, red * 221 + blue + red * 220 + red * 220 + blue)
        case(1, 80, 25, red * 80 + blue * 80 + red * 80)
        case(180, 1, 20, blue * 360)
        rng = random.Random(777)
        for colors in [3, 4, 7, 15, 31, 63, 127, 128]:
            palette = [bytes([v, 200 - v, 2 * v]) for v in range(colors)]
            case(160, 120, 20, b''.join(rng.choices(palette, k=160 * 120)))
        # Exact palettes bypass the lossy pass even with a high bit price.
        case(255, 1, 20, ramp + ramp[6:] + ramp[:6], rate=12)
        case(173, 121, 20, random.Random(7).randbytes(3 * 173 * 121 * 4), False, rate=0)
        case(173, 121, 20, random.Random(6).randbytes(3 * 173 * 121 * 4), False)

        # VFR timestamps with both flagged and positional invocations.
        vfr_data = red * 4 + green * 4 + blue * 4 + (red + blue) * 2
        write_ppm(ppm, 2, 2, vfr_data)
        write_timestamps(ts, [0, 40, 240, 290])
        sp.run([ENC, ppm, ts, gif], check=True)
        inspect(gif, 2, 2, 4, [4, 20, 5, 5])
        assert decode(gif) == vfr_data

        # 30 fps drift-free alternating 3/4 cs cadence.
        frames_30 = [bytes([i * 30, 0, 255 - i * 30]) for i in range(8)]
        write_ppm(ppm, 1, 1, b''.join(frames_30))
        write_timestamps(ts, [0, 33, 67, 100, 133, 167, 200, 233])
        sp.run([ENC, '--ppm', ppm, '--timestamps', ts, gif], check=True)
        inspect(gif, 1, 1, 8, [3, 4, 3, 3, 4, 3, 3, 4])
        assert decode(gif) == b''.join(frames_30)

        # >50 fps modes: clamp drops frames, slowdown enforces 2 cs min, keep preserves 1 cs.
        frames_100 = [bytes([i * 60, 20, 200 - i * 40]) for i in range(4)]
        write_ppm(ppm, 1, 1, b''.join(frames_100))
        write_timestamps(ts, [0, 10, 20, 30])
        sp.run([ENC, '--ppm', ppm, '--timestamps', ts, '--over-50fps', 'clamp', gif], check=True)
        inspect(gif, 1, 1, 2, [2, 2])
        assert decode(gif) == frames_100[0] + frames_100[2]

        sp.run([ENC, '--ppm', ppm, '--timestamps', ts, '--over-50fps', 'slowdown', gif], check=True)
        inspect(gif, 1, 1, 4, [2, 2, 2, 2])
        assert decode(gif) == b''.join(frames_100)

        sp.run([ENC, '--ppm', ppm, '--timestamps', ts, '--over-50fps', 'keep', gif], check=True)
        inspect(gif, 1, 1, 4, [1, 1, 1, 1])
        assert decode(gif) == b''.join(frames_100)

        # Invalid inputs: bad PPM headers/truncation, old raw/fps flags, bad/mismatched timestamps, bad mode.
        write_ppm(ppm, 1, 1, red + blue)
        write_timestamps(ts, [0, 50])
        bad_dim_zero = root / 'bad-zero.ppm'
        bad_dim_zero.write_bytes(b'P6\n0 1\n255\n')
        bad_dim_huge = root / 'bad-huge.ppm'
        bad_dim_huge.write_bytes(b'P6\n65536 1\n255\n')
        bad_trunc = root / 'bad-trunc.ppm'
        bad_trunc.write_bytes(b'P6\n1 1\n255\n\xff\x00')
        bad_ts_header = root / 'bad-header.txt'
        bad_ts_header.write_text('0\n50\n')
        bad_ts_order = root / 'bad-order.txt'
        bad_ts_order.write_text('# timecode format v2\n50\n20\n')
        bad_ts_count = root / 'bad-count.txt'
        bad_ts_count.write_text('# timecode format v2\n0\n50\n100\n')
        invalid_cmds = [
            [ENC, '--ppm', bad_dim_zero, '--timestamps', ts, gif],
            [ENC, '--ppm', bad_dim_huge, '--timestamps', ts, gif],
            [ENC, '--ppm', bad_trunc, '--timestamps', ts, gif],
            [ENC, '1', '1', '20', ppm, gif],
            [ENC, '1', '1', ppm, ts, gif],
            [ENC, '-fps', '20', '--ppm', ppm, '--timestamps', ts, gif],
            [ENC, '--fps', '20', '--ppm', ppm, '--timestamps', ts, gif],
            [ENC, '--ppm', ppm, '--timestamps', bad_ts_header, gif],
            [ENC, '--ppm', ppm, '--timestamps', bad_ts_order, gif],
            [ENC, '--ppm', ppm, '--timestamps', bad_ts_count, gif],
            [ENC, '--ppm', ppm, '--timestamps', ts, '--over-50fps', 'invalid', gif],
        ]
        for cmd in invalid_cmds:
            result = sp.run(cmd, stderr=sp.PIPE)
            assert result.returncode != 0, cmd
    print('Passed GIF89a layout, timing, VFR, >50fps, PPM, invalid input, crop and cross-decoder fixtures.')


if __name__ == '__main__':
    run()
