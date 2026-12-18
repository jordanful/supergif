"""Run from the project root after a release build."""
import runpy
import subprocess as sp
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
print('Passed rate parsing and audio-only input checks')
