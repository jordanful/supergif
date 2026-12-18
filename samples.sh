#!/bin/sh
# Rebuild the local 5 second, 20 fps corpus without overwriting existing clips.
set -eu
cd "$(dirname "$0")"
mkdir -p samples work
wildlife() {
    test -f "samples/$1.mkv" && return
    src="work/${2##*/}"
    if [ ! -f "$src" ]; then
        curl -fLsS --retry 3 "https://upload.wikimedia.org/wikipedia/commons/$2" -o "$src.part"
        mv "$src.part" "$src"
    fi
    echo "$3  $src" | shasum -a 256 -c -
    ffmpeg -loglevel error -y -i "$src" -an -vf "fps=20,scale=$4:flags=lanczos,format=bgr0" \
        -frames:v 100 -c:v ffv1 "work/$1.mkv"
    mv "work/$1.mkv" samples/
}
wildlife elephant 7/74/Elephant.webm a3fe16885785956d1316059d6a7f0e9d2f13161e526a59dcc73d3b1cf19994df 854:480
wildlife egret 'e/e0/Great_egret_(Ardea_alba).webm' 36410ad1d821af3a9df7caf8493346c2fa218eac99756b99576561262b28ad88 640:368
if [ ! -f samples/orbit.mkv ]; then
    ffmpeg -loglevel error -y -f lavfi -i "nullsrc=s=640x360:r=20:d=5,format=gbrp,geq=r='25+145*X/W':g='25+90*Y/H':b='95+145*Y/H'" \
      -f lavfi -i "color=c=0xffb62e:s=106x84:r=20:d=5,drawbox=x=7:y=7:w=92:h=70:c=0x251970:t=fill,drawgrid=w=16:h=14:t=2:c=white" \
      -filter_complex "[0][1]overlay=x='260+230*cos(t*2*PI/5)':y='130+110*sin(t*2*PI/5)':format=rgb,format=bgr0" \
      -c:v ffv1 work/orbit.mkv
    mv work/orbit.mkv samples/
fi
python3 expand.py
