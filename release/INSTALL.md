# Supergif

Keep `supergif` and `supergif-encoder` together. The video CLI uses Python 3.11+ and FFmpeg, including ffprobe. The raw RGB encoder runs independently.

From the extracted directory, run the following commands with your own video.

```sh
./supergif --version
./supergif --fps 20 --width 640 input.mp4 output.gif
```

For a permanent install, move the directory to a stable location and symlink its `supergif` script into a directory on your PATH.

[Documentation](https://github.com/jordanful/supergif) · [Raw RGB usage](https://github.com/jordanful/supergif/blob/master/GUIDE.md#encode-a-clip)
