"""Run from the project root after a release build."""
import os
import runpy
import struct
import subprocess as sp
import sys
import tempfile
import threading
from pathlib import Path

mod = runpy.run_path('supergif')
rate = mod['rate']
fps_arg = mod['fps_arg']
assert rate('20000/1000') == rate('20/1') == 20
assert all(rate(s) is None for s in ('0/0', 'N/A', None))
assert fps_arg('30000/1001') == '30000/1001'
assert fps_arg('29.97') == '29.97'
for bad_fps in ('0', '-5', '0/0', 'abc'):
    try:
        fps_arg(bad_fps)
        raise AssertionError(f'expected failure for {bad_fps}')
    except Exception:
        pass


def gif_delays(path):
    buf = path.read_bytes()
    assert buf[:6] == b'GIF89a' and buf[-1:] == b';'
    screen = buf[10]
    global_bits = (screen & 7) + 1
    pos = 13 + (3 << global_bits) + len(b'\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0')
    delays = []
    while pos < len(buf) - 1:
        assert buf[pos:pos + 4] == b'\x21\xf9\x04\x05'
        delays.append(struct.unpack_from('<H', buf, pos + 4)[0])
        flags = buf[pos + 17]
        bits = (flags & 7) + 1 if flags else global_bits
        pos += 18
        if flags:
            pos += 3 << bits
        pos += 1  # LZW minimum code size
        while buf[pos]:
            pos += 1 + buf[pos]
        pos += 1
    assert pos == len(buf) - 1
    return delays


def write_sparse_ppm(path, w, h, n_frames):
    header = f'P6\n{w} {h}\n255\n'.encode()
    stride = 3 * w * h
    pos = 0
    with path.open('wb') as f:
        for _ in range(n_frames):
            f.seek(pos)
            f.write(header)
            pos += len(header) + stride
        f.truncate(pos)
    return pos


with tempfile.TemporaryDirectory() as directory:
    directory = Path(directory)
    source = directory / 'tone.wav'
    out = directory / 'audio.gif'
    sp.run(['ffmpeg', '-v', 'error', '-f', 'lavfi', '-i', 'anullsrc', '-t', '0.1', source], check=True)
    for args in [[], ['--fps', '20']]:
        proc = sp.run(['./supergif', *args, source, out], text=True, capture_output=True)
        assert proc.returncode == 2 and 'no video stream' in proc.stderr
        assert 'Traceback' not in proc.stderr and not out.exists()

    # Peak memory must stay far below a long clip. The black frames are sparse.
    clip = directory / 'long.ppm'
    ts = directory / 'long.ts'
    n_frames = 300
    size = write_sparse_ppm(clip, 640, 360, n_frames)
    ts.write_text('# timecode format v2\n' + '\n'.join(str(i * 50) for i in range(n_frames)) + '\n')
    proc = sp.Popen(['target/release/supergif', '--ppm', clip, '--timestamps', ts, out])
    _, status, usage = os.wait4(proc.pid, 0)
    proc.returncode = os.waitstatus_to_exitcode(status)
    peak = usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)
    assert proc.returncode == 0 and peak < size / 4, (proc.returncode, peak)
    assert gif_delays(out) == [5] * n_frames

    # A pipe cannot be read twice. It must still give the same GIF.
    piped = directory / 'piped.gif'
    with sp.Popen(['cat', clip], stdout=sp.PIPE) as cat:
        sp.run(['target/release/supergif', '--ppm', '/dev/stdin', '--timestamps', ts, piped],
               stdin=cat.stdout, check=True)
    assert piped.read_bytes() == out.read_bytes()

    # Both PPM and timestamps via OS pipes simultaneously (large enough to exceed pipe buffer).
    small_ppm = directory / 'dual.ppm'
    small_ts = directory / 'dual.ts'
    dual_file_gif = directory / 'dual-file.gif'
    dual_pipe_gif = directory / 'dual-pipe.gif'
    w, h, count = 32, 24, 60
    header = f'P6\n{w} {h}\n255\n'.encode()
    ppm_bytes = b''.join(header + bytes([(i * 7) % 256, 40, 200]) * (w * h) for i in range(count))
    ts_bytes = ('# timecode format v2\n' + '\n'.join(str(i * 50) for i in range(count)) + '\n').encode()
    small_ppm.write_bytes(ppm_bytes)
    small_ts.write_bytes(ts_bytes)
    sp.run(['target/release/supergif', '--ppm', small_ppm, '--timestamps', small_ts, dual_file_gif], check=True)
    r_ppm, w_ppm = os.pipe()
    r_ts, w_ts = os.pipe()
    enc = sp.Popen(
        ['target/release/supergif', '--ppm', f'/dev/fd/{r_ppm}', '--timestamps', f'/dev/fd/{r_ts}', dual_pipe_gif],
        pass_fds=(r_ppm, r_ts),
    )
    os.close(r_ppm)
    os.close(r_ts)

    def feed(fd, payload):
        with os.fdopen(fd, 'wb') as f:
            f.write(payload)

    t1 = threading.Thread(target=feed, args=(w_ppm, ppm_bytes))
    t2 = threading.Thread(target=feed, args=(w_ts, ts_bytes))
    t1.start()
    t2.start()
    t1.join()
    t2.join()
    assert enc.wait() == 0
    assert dual_pipe_gif.read_bytes() == dual_file_gif.read_bytes()

    # End-to-end ./supergif: VFR preservation, >50fps modes, and stream inputs (stdin, FIFO, /dev/fd).
    vfr_mkv = directory / 'vfr.mkv'
    sp.run([
        'ffmpeg', '-v', 'error', '-f', 'lavfi', '-i', 'testsrc=duration=0.4:size=32x24:rate=10',
        '-vf', "settb=1/1000,setpts='if(eq(N,0),0,if(eq(N,1),40,if(eq(N,2),240,290)))'",
        '-enc_time_base', '1/1000', '-fps_mode', 'vfr', '-c:v', 'ffv1', vfr_mkv,
    ], check=True)
    vfr_gif = directory / 'vfr.gif'
    sp.run(['./supergif', vfr_mkv, vfr_gif], check=True)
    assert gif_delays(vfr_gif) == [4, 20, 5, 5], gif_delays(vfr_gif)

    # Stream input via stdin ("-")
    stdin_gif = directory / 'stdin.gif'
    with vfr_mkv.open('rb') as f:
        sp.run(['./supergif', '-', stdin_gif], stdin=f, check=True)
    assert stdin_gif.read_bytes() == vfr_gif.read_bytes()

    # Stream input via named FIFO
    fifo = directory / 'input.fifo'
    os.mkfifo(fifo)
    fifo_gif = directory / 'fifo.gif'
    writer = threading.Thread(target=lambda: fifo.write_bytes(vfr_mkv.read_bytes()))
    writer.start()
    sp.run(['./supergif', fifo, fifo_gif], check=True)
    writer.join()
    assert fifo_gif.read_bytes() == vfr_gif.read_bytes()

    # Stream input via /dev/fd/N (simulating process substitution)
    r_in, w_in = os.pipe()
    fd_gif = directory / 'fd.gif'
    fd_writer = threading.Thread(target=feed, args=(w_in, vfr_mkv.read_bytes()))
    fd_writer.start()
    sp.run(['./supergif', f'/dev/fd/{r_in}', fd_gif], pass_fds=(r_in,), check=True)
    os.close(r_in)
    fd_writer.join()
    assert fd_gif.read_bytes() == vfr_gif.read_bytes()

    # >50fps handling via ./supergif (60fps input: 15 frames = 250 ms)
    fps60_mkv = directory / 'fps60.mkv'
    sp.run([
        'ffmpeg', '-v', 'error', '-f', 'lavfi', '-i', 'testsrc=duration=0.25:size=32x24:rate=60',
        '-c:v', 'ffv1', fps60_mkv,
    ], check=True)
    for mode, expected_delays in [
        ('clamp', [2, 3, 2, 3, 2, 3, 2, 3, 2, 3]),
        ('slowdown', [2] * 15),
        ('keep', [2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 1, 2]),
    ]:
        mode_gif = directory / f'fps60-{mode}.gif'
        sp.run(['./supergif', '--over-50fps', mode, fps60_mkv, mode_gif], check=True)
        assert gif_delays(mode_gif) == expected_delays, (mode, gif_delays(mode_gif))

    # Explicit non-divisor --fps resampling (30 fps)
    fps30_gif = directory / 'fps30.gif'
    sp.run(['./supergif', '--fps', '30', fps60_mkv, fps30_gif], check=True)
    delays_30 = gif_delays(fps30_gif)
    assert all(d in (3, 4) for d in delays_30) and abs(sum(delays_30) - 25) <= 2, delays_30

    # --width scaling combined with VFR preservation
    scaled_gif = directory / 'vfr-scaled.gif'
    sp.run(['./supergif', '--width', '16', vfr_mkv, scaled_gif], check=True)
    assert gif_delays(scaled_gif) == [4, 20, 5, 5]
    assert struct.unpack_from('<HH', scaled_gif.read_bytes(), 6) == (16, 12)

    # Bounded memory also holds when --over-50fps clamp drops frames from a regular file.
    ts60 = directory / 'long60.ts'
    out60 = directory / 'long60.gif'
    ts60.write_text('# timecode format v2\n' + '\n'.join(str(round(i * 1000 / 60)) for i in range(n_frames)) + '\n')
    proc = sp.Popen(['target/release/supergif', '--ppm', clip, '--timestamps', ts60, '--over-50fps', 'clamp', out60])
    _, status, usage = os.wait4(proc.pid, 0)
    proc.returncode = os.waitstatus_to_exitcode(status)
    peak = usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)
    assert proc.returncode == 0 and peak < size / 4, (proc.returncode, peak)
    delays_60 = gif_delays(out60)
    assert len(delays_60) < n_frames and all(d >= 2 for d in delays_60)

print('Passed rate/fps parsing, audio-only input, bounded memory, pipe/stream, VFR and >50fps checks')
