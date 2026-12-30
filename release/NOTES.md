### What's new in 0.1.3

Supergif encodes multi-shot and high-resolution clips roughly 2–4× faster while producing byte-identical GIFs. The command line, default settings and image output are unchanged.

- Independent shots in a multi-shot clip now train palettes and encode in parallel over a shared worker pool, while the competing whole-clip alternative probes quantization error and aborts early as soon as it can no longer win.
- RGB-to-Oklab conversion and four-neighbor activity run on a bounded background prefetch thread, reusing unchanged rows, horizontal runs and a small color cache.
- Dithering and color lookup eliminate hash-table saturation fallbacks, skip unused temporal math on unchanged pixels, carry diffusion accumulators in registers, and skip unchanged static rows.
- LZW pricing uses generation-tagged sized hash tables without per-reset zeroing, runs the four fixed dictionary limits concurrently alongside RDO refinement, and accelerates lockstep trie runs and resets.

In paired alternating runs on an Apple M4 Max across seven 100-frame (and 40-frame 1080p) RGB test clips at `--rate 1`, total Rust encoder wall time fell from **8.91 s to 3.76 s (2.37× faster)** and CPU time fell from **40.70 s to 23.69 s**, with byte-identical GIFs on every clip. On 30-second looped clips, wall time dropped **2.59×** on `wiki` (6.83 s → 2.64 s, 83.7 MB peak RSS) and **4.33×** on `edit` (7.13 s → 1.65 s, 197.8 MB peak RSS).

### Homebrew

```sh
brew install jordanful/tap/supergif
supergif --fps 20 --width 640 input.mp4 output.gif
```

### Manual installation

Each archive includes the Rust GIF89a encoder, the video CLI and the MIT license.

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

[Compare example GIFs](https://jordanful.github.io/supergif/) · [Encoder guide](https://github.com/jordanful/supergif/blob/v0.1.3/GUIDE.md)
