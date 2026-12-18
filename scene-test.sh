#!/bin/sh
# Cross-scene stress test, kept out of the main set since it reuses footage.
set -eu
mkdir -p work/cuts
ffmpeg -loglevel error -y -i samples/orbit.mkv -i samples/elephant.mkv \
  -filter_complex '[0]trim=end_frame=20,scale=320:180,setsar=1[a];[1]trim=end_frame=20,scale=320:180,setsar=1[b];[a][b]concat=n=2:v=1:a=0,format=bgr0' -c:v ffv1 work/cuts/cut.mkv
python3 bench.py --samples work/cuts --quick --baseline
