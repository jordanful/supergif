# Supergif

A CPU encoder for opaque RGB video. The Rust binary implements palette learning, dithering, delta frames, GIF89a serialization and LZW using the standard library. The optional video front end uses FFmpeg to decode input. The DSSIM scorer lives in a separate crate and never runs inside the encoder.

[Explore the measured rate–distortion curves](REPORT.html) · [Read the experiment log](BENCHMARKS.md)

## Encode a clip

Use a current stable Rust toolchain, FFmpeg with ffprobe and Python 3.11 or later. On this Mac the Homebrew rustup tools are in `/opt/homebrew/opt/rustup/bin`.

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
cargo build --release --locked
./samples.sh
./supergif samples/elephant.mkv elephant.gif
./supergif --fps 20 --width 640 --rate 2 samples/egret.mkv egret.gif
```

The front end preserves supported constant rates by default. Supply `--fps` to explicitly resample other material. GIF delays use integer hundredths of a second. The encoder accepts **1, 2, 4, 5, 10, 20, 25 and 50 fps** for uniform delays of at least 20 ms. A uniform 30 fps interval cannot be expressed exactly. Each input frame gets one image descriptor and one nonzero delay. Playback depends on browser scheduling and display refresh.

`--rate` is a penalty on additional bits and canvas changes, from 0 to 12. Start at 1. Try 0.45 for detail, 2 for a smaller output, or 3–5 for tighter limits. Expect detail loss and possible motion trails as this increases. A rate of 0 still uses palette quantization. File size need not change monotonically. Review the result at playback speed.

For interleaved 8-bit sRGB input, invoke the binary directly. Supply tightly packed frames, top row first.

```sh
target/release/supergif 854 480 20 input.rgb --rate 1 out.gif
```

The encoder reads the entire clip and buffers its output. The video front end also uses a temporary RGB file. Five seconds at 854×480 and 20 fps needs about 123 MB of input storage. Use short clips. The first frame initializes an opaque canvas. Index 255 is reserved for unchanged pixels. Input alpha, HDR tone mapping and variable frame durations are outside this implementation.

## Results

Each run used three five-second clips at 20 fps. Sizes are summed. DSSIM ×1000 and static-region flicker are unweighted means of clip scores. Lower is better. The default took **12.06 s** on the 854×480 clip, excluding input decoding. The slowest measured setting on that clip took 12.63 s.

| Method | MB | DSSIM ×1000 | Flicker |
|---|---:|---:|---:|
| Supergif 0.45 | 43.63 | 0.848 | 0.755 |
| **Supergif 1** | **42.44** | **0.917** | **0.692** |
| Supergif 2 | 39.43 | 1.092 | 0.660 |
| Supergif 5 | 33.92 | 1.724 | 0.633 |
| FFmpeg 256 / sierra2_4a | 52.96 | 1.096 | 3.005 |
| gifsicle lossy80 on that GIF | 50.51 | 1.193 | 3.036 |
| FFmpeg 256 / no dithering | 44.28 | 1.934 | 0.747 |
| gifsicle lossy80 on undithered GIF | 41.97 | 2.035 | 0.803 |
| gifski Q100 | 49.90 | 1.025 | 1.530 |
| gifski Q90 | 40.28 | 2.507 | 1.743 |

At rate 1, Supergif beat the FFmpeg sierra2_4a, corresponding gifsicle and gifski Q100 outputs on all three measures on **each** full clip. Gifski Q90 was smaller in aggregate. Rate 2 beat Q90 in aggregate, though Q90 was still smaller on the elephant. The undithered FFmpeg egret had lower DSSIM than rate 1. Size savings depend heavily on motion and texture. The three clips were used during development and cannot establish general superiority. Static-region flicker does not capture ghosting in moving regions.

## How it works

1. Sample across the entire shot, split high-variance Oklab clusters and refine with six Lloyd passes. A k-d tree finds the closest actual palette entry after conversion to sRGB. Smooth shots receive additional lightness resolution in training. The transform follows [Ottosson's Oklab equations](https://bottosson.github.io/posts/oklab/).
2. Use Oklab error diffusion predominantly in smooth areas. Lock unchanged pixels and penalize color changes against the last reconstructed canvas. Crop differences to one rectangle with disposal 1. Even a fully unchanged frame carries a timed transparent pixel.
3. Walk live LZW dictionary extensions to score alternative symbols against the exact cost of emitting the current prefix and any required CLEAR. Compare the recompressed candidate with the original using actual byte counts, including sub-block overhead. This is a greedy search with a frame-level check. It does not solve the entire sequence optimally.
4. Try transparent gaps, repainting from the canvas, several dictionary limits and a dynamic program over CLEAR positions every 512 pixels. The search bounds segments at 12,288 pixels. Keep a smaller lossless candidate when available.
5. On large histogram changes, compare a global encode with one using shot-specific tables, accounting for repeated local table bytes. No zero-delay tiling is used. The [GIF89a specification](https://www.w3.org/Graphics/GIF/spec-gif89a.txt) defines graphic control, transparency and variable-width LZW. A NETSCAPE2.0 application extension requests continuous looping.

## Reproduce the benchmarks

Install gifsicle and optionally gifski. Cargo builds the pinned dssim-core dependency for the separate scorer. The harness looks in `/samples` if it exists, otherwise `./samples`. Use `--samples samples` to select the generated corpus explicitly. Full sweeps use the whole source at native coded dimensions on a shared 20 fps timeline. Quick sweeps use at most 320 pixels of width and the first 40 frames.

```sh
./samples.sh
python3 bench.py --quick --baseline
python3 bench.py --quick --name trial --note "New candidate"
python3 bench.py --baseline
for r in 0.45 1 2 3 5 8; do
    python3 bench.py --name "release-r$r" --args="--rate $r" --note "Release sweep"
done
python3 report.py
./scene-test.sh
python3 bench.py --quick --samples work/cuts --name shots
```

Each run appends measurements to BENCHMARKS.md. Use unique names to preserve previous GIFs and JSON in `work/{quick,full}/`. Commit code before measuring. An asterisk marks a dirty tree. Source hashes identify the input. The FFmpeg baseline uses palettegen/paletteuse with 64, 128 and 256 entries plus Bayer and undithered 256-entry runs. Each goes through gifsicle -O3 --lossy=80. Gifski gets RGB PNGs at Q50, Q75, Q90 and Q100 with explicit dimensions.

The scorer checks displayed dimensions, presentation times and total duration, decodes the composited GIF with FFmpeg, and samples at the reference cadence. It compares every frame with DSSIM and reports the mean and 95th percentile. Flicker measures the RMS difference between source and reconstruction frame-to-frame RGB changes where every channel in a 3×3 source neighborhood changed by at most three levels. The frame count and summed duration must agree with the reference for Supergif.

The corpus includes five-second excerpts from [Elephant by OJjnr](https://commons.wikimedia.org/wiki/File:Elephant.webm) and [Great egret by Ace of Spades](https://commons.wikimedia.org/wiki/File:Great_egret_(Ardea_alba).webm), both CC0. The third clip is a generated moving grid over a smooth gradient. The scene-cut test recombines existing footage and is excluded from the primary totals.

## Validation

```sh
cargo test
python3 tests/format.py
npm install --prefix work/browser playwright@1.66.1 pngjs@7
work/browser/node_modules/.bin/playwright install firefox webkit
NODE_PATH="$PWD/work/browser/node_modules" node tests/browsers.cjs
```

The browser test uses installed Chrome plus Playwright Firefox and WebKit. It samples the compositor for a moving marker and a static color bar. Screenshot timing is approximate. On this Mac the release test observed 19.93, 20.13 and 20.59 fps respectively. Safari 27.2 decoded and visibly animated the marker in a separate check. Its exact frame cadence was not measured. The tests cover selected files and browser builds, without a guarantee for every decoder or display.
