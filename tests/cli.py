"""Run from the project root after a release build."""
import os
import runpy
import subprocess as sp
import sys
import tempfile
from pathlib import Path

rate = runpy.run_path('supergif')['rate']
assert rate('20000/1000') == rate('20/1') == 20
assert all(rate(s) is None for s in ('0/0', 'N/A', None))
with tempfile.TemporaryDirectory() as directory:
    source = Path(directory) / 'tone.wav'
    out = Path(directory) / 'audio.gif'
    sp.run(['ffmpeg', '-v', 'error', '-f', 'lavfi', '-i', 'anullsrc', '-t', '0.1', source], check=True)
    for args in [[], ['--fps', '20']]:
        proc = sp.run(['./supergif', *args, source, out], text=True, capture_output=True)
        assert proc.returncode == 2 and 'no video stream' in proc.stderr
        assert 'Traceback' not in proc.stderr and not out.exists()
    # Peak memory must stay far below a long clip. The black frames are sparse.
    clip = Path(directory) / 'long.rgb'
    size = 640*360*3 * 300
    with clip.open('wb') as f:
        f.truncate(size)
    proc = sp.Popen(['target/release/supergif', '640', '360', '20', clip, out])
    _, status, usage = os.wait4(proc.pid, 0)
    proc.returncode = os.waitstatus_to_exitcode(status)
    peak = usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)
    assert proc.returncode == 0 and peak < size / 4, (proc.returncode, peak)
    # A pipe cannot be read twice. It must still give the same GIF.
    piped = Path(directory) / 'piped.gif'
    with sp.Popen(['cat', clip], stdout=sp.PIPE) as cat:
        sp.run(['target/release/supergif', '640', '360', '20', '/dev/stdin', piped],
               stdin=cat.stdout, check=True)
    assert piped.read_bytes() == out.read_bytes()
print('Passed rate parsing, audio-only input, bounded memory and piped input checks')
