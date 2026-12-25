### What's new in 0.1.2

Supergif uses less memory on long clips and encodes low-color animations faster. The command line and default image settings are unchanged.

- The encoder reads regular RGB files a few frames at a time. The video CLI still needs temporary disk space for decoded frames, about 1.5 GB per minute at 854 × 480 and 20 fps. Piped RGB input stays in memory.
- Shots with up to 255 colors use direct palette lookup. This helps lossless screen captures and graphics. Video compression can add enough colors to bypass this shortcut.
- The encoder shares work across overlapping LZW searches while keeping the same reset choices.

In one run on an Apple M4 Max, the Rust encoder took **19.47 seconds** across the 11 benchmark clips, down from **23.30 seconds** with 0.1.1. This excludes video decoding. All 11 GIFs matched the previous version byte for byte at the default rate.

Keep raw input files unchanged during encoding. If the encoder detects a size or modification time change, it stops before writing the GIF.

### Homebrew

```sh
brew install jordanful/tap/supergif
supergif --fps 20 --width 640 input.mp4 output.gif
```

### Manual installation

Each archive includes the Rust GIF89a encoder and the video CLI.

| Machine | Archive suffix |
| --- | --- |
| Mac with Apple silicon | `aarch64-apple-darwin.tar.gz` |
| Intel Mac | `x86_64-apple-darwin.tar.gz` |
| Linux x86-64 | `x86_64-unknown-linux-musl.tar.gz` |
| Linux ARM64 | `aarch64-unknown-linux-musl.tar.gz` |

Install Python 3.11+ and FFmpeg (including ffprobe) for video input. Extract the archive for your machine, open the extracted directory and run the CLI with a short video.

```sh
./supergif --version
./supergif --fps 20 --width 640 input.mp4 output.gif
```

Keep both executables together. The macOS builds are not notarized. Use `SHA256SUMS` to verify downloads.

[Compare example GIFs](https://jordanful.github.io/supergif/) · [Encoder guide](https://github.com/jordanful/supergif/blob/v0.1.2/GUIDE.md)
