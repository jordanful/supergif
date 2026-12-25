# Supergif

**Supergif is a new GIF encoder built from scratch in Rust.** It uses the cost of compressing each pixel to guide color choices, all within the standard GIF89a format.

Across 11 benchmark clips, Supergif used **26–32% fewer bytes** than gifski, FFmpeg and gifsicle at comparable measured image quality.

[Download Supergif](https://github.com/jordanful/supergif/releases/latest) · [Install with Homebrew](#install) · [Explore the interactive benchmark report](https://jordanful.github.io/supergif/)

## Supergif vs. gifski

Both GIFs show the same five-second sunset at 512 × 288 and 20 fps. **Supergif’s file is 24.5% smaller.**

| Supergif · 3.42 MB | gifski · 4.54 MB |
| :---: | :---: |
| ![Sunset time-lapse encoded with Supergif](examples/sunset-8f4270b88bc6/review-r2.gif) | ![Sunset time-lapse encoded with gifski](examples/sunset-8f4270b88bc6/gifski-100.gif) |
| `--rate 2` | `--quality 100` |

*Five-second excerpt from [Clouds at sunset](https://commons.wikimedia.org/wiki/File:Clouds_at_sunset_(time_lapse).webm) by Editor, converted to GIF under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/).*

## How it works

Supergif builds a color palette for each scene and reuses parts of the previous frame that haven’t changed. As it draws the rest, it looks for pixel patterns the compressor already knows how to store efficiently.

## Install

On macOS or Linux, Homebrew installs Supergif with Python and FFmpeg.

```sh
brew install jordanful/tap/supergif
supergif --fps 20 --width 640 input.mp4 output.gif
```

**Manual install** — [Download the latest release](https://github.com/jordanful/supergif/releases/latest) for Apple silicon, Intel Mac, Linux ARM64 or Linux x86-64. Install Python 3.11+ and FFmpeg (including `ffprobe`), extract the archive and run `./supergif` from that directory. Keep both executables together.

**Build from source** — With stable Rust, Python and FFmpeg installed, run `cargo build --release --locked` in the repository root, then use `./supergif`.

## Try the CLI

Use `--rate` to trade detail for file size. The default is `1`. Try `0.5` for finer detail or `2.5` for a smaller file.

```sh
supergif --fps 20 --width 640 --rate 2.5 input.mp4 smaller.gif
```

Start with a short clip. Supergif stores the decoded frames in a temporary file while it encodes, about 1.5 GB per minute at 854 × 480 and 20 fps.

## Benchmarks

We estimated total file size savings at matched image quality using five-second clips of wildlife, fast action, screen recordings and more.

| Compared with | File size reduction |
| --- | ---: |
| gifski | 25.8% |
| FFmpeg | 30.7% |
| FFmpeg + gifsicle `--lossy=80` | 32.2% |

[Technical guide](GUIDE.md) · [Reproduce the benchmarks](GUIDE.md#reproduce-the-benchmarks) · [Raw measurements](RESULTS.csv) · [Footage and credits](CORPUS.md)

## License

Supergif is licensed under the [MIT License](LICENSE). Third-party footage in the example GIFs and benchmarks retains its [original licenses and credits](CORPUS.md).
