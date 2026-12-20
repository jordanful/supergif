Prebuilt Supergif binaries for macOS and Linux. Each archive includes the Rust GIF89a encoder and the video CLI.

### Homebrew

```sh
brew install jordanful/tap/supergif
supergif --fps 20 --width 640 input.mp4 output.gif
```

### Manual installation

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

[Compare example GIFs](https://jordanful.github.io/supergif/) · [Encoder guide](https://github.com/jordanful/supergif/blob/master/GUIDE.md)
