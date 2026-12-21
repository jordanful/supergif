### What's new in 0.1.1

The default encoder finished the 11-clip benchmark in **41.16 seconds**, down from 52.00 seconds on the same Apple silicon Mac. All 11 GIFs were byte-identical at rate 1. The encoder now caches palette candidates, skips redundant work on held pixels and repeated frames, and uses two rows of memory for error diffusion.

An optional texture-aware dithering experiment saved an estimated 3.77% in pooled bytes at matched DSSIM. Savings fell to 0.39% on the three holdout clips, and flicker increased on some footage. The prebuilt binaries use the default encoder. To try the experiment, [build from source](https://github.com/jordanful/supergif/blob/v0.1.1/GUIDE.md#experimental-dithering-for-detailed-footage) with `--features experimental-texture`.

[Full benchmarks and tradeoffs](https://github.com/jordanful/supergif/blob/v0.1.1/BENCHMARKS.md#iteration-66)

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

[Compare example GIFs](https://jordanful.github.io/supergif/) · [Encoder guide](https://github.com/jordanful/supergif/blob/v0.1.1/GUIDE.md)
