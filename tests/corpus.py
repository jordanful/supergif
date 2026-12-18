#!/usr/bin/env python3
"""Validate saved container structure, sizes and, optionally, recompute metrics."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import sys

from format import inspect
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bench


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('methods', nargs='+')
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
