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

`--rate` is a penalty on additional bits and canvas changes, from 0 to 12. Start at 1. Try 0.5 for detail, 2.5 for a smaller output, or 4–8 for tighter limits. Expect detail loss and possible motion trails as this increases. A rate of 0 still uses palette quantization. File size need not change monotonically. Review the result at playback speed.

For interleaved 8-bit sRGB input, invoke the binary directly. Supply tightly packed frames, top row first.

```sh
target/release/supergif 854 480 20 input.rgb --rate 1 out.gif
```

The encoder reads the entire clip and buffers its output. The video front end also uses a temporary RGB file. Five seconds at 854×480 and 20 fps needs about 123 MB of input storage. Use short clips. The first frame initializes an opaque canvas. Index 255 is reserved for unchanged pixels. Input alpha, HDR tone mapping and variable frame durations are outside this implementation.

## Compare the GIFs

Open [REPORT.html](REPORT.html) and choose a clip and two encoder settings. Click either GIF to see it at its native size. **Restart both** reloads the pair together. Browser decoding can introduce small playback offsets. Each preview uses the original measured file and shows its own size, DSSIM and flicker.

The [examples](examples/) directory contains Supergif rate 2.5 and gifski Q100 outputs for the four-cut edit, the moving grid and the Wikipedia recording. Keep this directory and [CORPUS.md](CORPUS.md) beside the HTML when sharing the examples. The chart works without these assets. With the full local benchmark cache, all 253 GIFs are selectable. Regenerate the six bundled files with `python3 report.py --bundle-examples` after a new sweep.

## Results on 11 clips

The [offline chart](REPORT.html) and [measurements](RESULTS.csv) cover 23 settings on 11 five-second videos. The [corpus notes](CORPUS.md) list the source footage, credits and time ranges. Eight development clips cover wildlife, a synthetic gradient, a fast train, surf, a sunset, a screen capture and a four-cut edit. Three additional recordings of aerial surfing, an aircraft window and a terminal stayed out of the quick optimization runs. Full runs use 100 frames per clip. The totals sum decimal MB and average per-clip errors with equal weight. Lower is better in all three columns.

| Method | MB | DSSIM ×1000 | Flicker |
|:--|--:|--:|--:|
| Supergif 0.5 | 91.97 | 0.536 | 0.890 |
| Supergif 1 | 89.72 | 0.568 | 0.860 |
| Supergif 2 | 84.76 | 0.642 | 0.836 |
| Supergif 2.5 | 82.71 | 0.683 | 0.832 |
| Supergif 4 | 77.52 | 0.814 | 0.836 |
| Supergif 8 | 67.73 | 1.232 | 0.877 |
| Previous 1 | 84.80 | 0.776 | 0.934 |
| Previous 2 | 78.36 | 0.966 | 0.922 |
| Previous 4 | 68.51 | 1.407 | 0.930 |
| FFmpeg 256 / sierra2_4a | 107.24 | 0.947 | 2.458 |
| gifsicle lossy80 on that GIF | 96.49 | 1.331 | 2.660 |
| FFmpeg 256 / no dithering | 83.90 | 1.310 | 0.933 |
| gifsicle lossy80 on undithered GIF | 75.81 | 1.692 | 1.241 |
| gifski Q100 | 99.27 | 0.805 | 1.215 |
| gifski Q90 | 70.47 | 2.591 | 1.465 |

**Choosing a setting.** The new default spends 5.8% more bytes than the previous default and reduces mean DSSIM by 26.8%. For a tighter budget, rate 2.5 saves 2.5% against the previous default while reducing mean DSSIM by 12.0% and static-region flicker by 11.0%. Rates 2.5, 4 and 8 improve all three aggregate measurements over the previous rates 1, 2 and 4, respectively. Rate 2.5 is an extra measured point added after reviewing the first full sweep.

On the three held-out clips the default used 20.09 MB at 0.418 DSSIM ×1000 and 0.782 flicker. The corresponding results were 25.11 / 0.738 / 1.810 for FFmpeg sierra2_4a, 20.53 / 1.754 / 2.333 for its lossy80 derivative and 22.21 / 0.750 / 1.036 for gifski Q100. The previous default used 17.83 MB at 0.639 / 0.825. The sample count is too small to predict performance on arbitrary footage.

**Limitations.** The edited sequence and body surfing clip are larger than FFmpeg sierra2_4a at rate 1. Gifski Q100 preserved the wiki screen recording better by DSSIM. Smooth skies can show fine grain. Static-region flicker does not capture motion trails. Watch moving content at the intended size and speed before choosing a rate.

In single-clip runs on this Apple silicon Mac, the default took **9.45 s** on elephant and **11.46 s** on aerial. Both are five seconds at 854×480 and 20 fps. Times include the Rust process reading RGB and writing GIF, excluding video extraction and quality scoring.

## How it works

1. Detect abrupt histogram changes and accumulated color drift in Oklab. Compare the whole clip against a partition into shots, including all repeated palette bytes. The longest shot uses the global palette. Other shots can carry local tables. The two encodes run concurrently.
2. Sample across each shot, split high-variance clusters and refine with six Lloyd passes. Share nearest-neighbor searches for exact duplicates while preserving accumulation order. A k-d tree searches the final palette after rounding to sRGB. Smooth shots receive additional lightness resolution. The transform follows [Ottosson's Oklab equations](https://bottosson.github.io/posts/oklab/).
3. Scale the price of an update by the measured palette error. Use Oklab error diffusion predominantly in smooth areas. Consider the next frame, the change from the previous source pixel and the last reconstructed canvas. Lock exact repeats. Crop changes to one rectangle with disposal 1. Even a fully unchanged frame carries a timed transparent pixel.
4. Walk live LZW phrase extensions to score alternative symbols against the bits needed to emit the pending prefix and any required CLEAR. Compare the candidate with the original using exact fixed-limit byte counts including sub-block overhead. This is a greedy pixel search with a frame-level check. It does not solve the entire sequence optimally.
5. Price several dictionary limits and find a shortest path through possible reset points spaced 256 pixels apart. At a reset the encoder can switch between transparent gaps, short-gap repainting, extending matching colors and full repainting without changing the displayed frame. Search up to 12,288 pixels ahead and try sparse longer spans up to 196,608 on compressible regions. Four workers can price independent spans. Only the selected path is packed.
6. Literal pairs use a 128 KiB table with four generation bits. Long prefixes have a direct successor for transparency and a hash table for other symbols. Compute the exact bit count from the current dictionary size and the code width thresholds. The [GIF89a specification](https://www.w3.org/Graphics/GIF/spec-gif89a.txt) defines graphic control, transparency and variable-width LZW. A NETSCAPE2.0 application extension requests continuous looping. No zero-delay tiling is used.

## Reproduce the benchmarks

Install gifsicle and optionally gifski. Cargo builds the pinned dssim-core dependency for the separate scorer. The harness looks in `/samples` if it exists, otherwise `./samples`. The commands below explicitly select the local corpus. Full sweeps use native coded dimensions on a shared 20 fps timeline. Quick sweeps use at most 320 pixels of width and the first 40 frames. A complete run caches many gigabytes of footage in `work/`.

```sh
./samples.sh
python3 bench.py --samples samples --quick --development --baseline --jobs 4
python3 bench.py --samples samples --quick --development --name trial --note "New candidate" --jobs 4
python3 bench.py --samples samples --baseline --resume --jobs 3
for r in 0.5 1 2 2.5 4 8; do
    python3 bench.py --samples samples --name "final-r$r" --args="--rate $r" --note "Full sweep" --jobs 4
done
python3 report.py
```

To include the previous encoder in a fresh report, build its tracked sources separately and run it on the same cached RGB inputs.

```sh
mkdir -p work/previous
git archive 1f7144f Cargo.toml Cargo.lock src | tar -x -C work/previous
cargo build --release --locked --manifest-path work/previous/Cargo.toml
for r in 1 2 4; do
    python3 -c 'import bench; bench.ENC="work/previous/target/release/supergif"; bench.main()' \
        --samples samples --name "prev-r$r" --args="--rate $r" --jobs 3 --note "Encoder 1f7144f"
done
python3 report.py
```

Each run appends measurements to [BENCHMARKS.md](BENCHMARKS.md). Use unique names to preserve previous GIFs and JSON in `work/{quick,full}/`. Commit code before measuring. An asterisk marks a dirty tree. A source hash identifies each input. Use one job for latency measurements. The default report includes all matching `final-r`, `prev-r` and baseline results from the current corpus. Use `--prefix` for another sweep. The CSV identifies `prev-r` as encoder revision `1f7144f`. Concurrent runs measure throughput and can interfere with one another's timings.

The FFmpeg baseline uses palettegen/paletteuse with 64, 128 and 256 entries plus Bayer and undithered 256-entry runs. Each goes through gifsicle -O3 --lossy=80. Gifski gets RGB PNGs at Q50, Q75, Q90 and Q100 with explicit dimensions.

The harness checks dimensions, presentation times and duration, decodes the composited GIF with FFmpeg, and samples at the reference cadence. It compares every frame with DSSIM and reports the mean and 95th percentile. Flicker measures the RMS difference between source and reconstruction frame-to-frame RGB changes where every channel in a 3×3 source neighborhood changed by at most three levels. The frame count and all delays must agree with the reference for Supergif.

## Validation

```sh
cargo test
python3 tests/format.py
# After the full sweep, with Pillow installed for independent decoding
python3 tests/corpus.py final-r0.5 final-r1 final-r2 final-r2.5 final-r4 final-r8 --cross-decode
npm install --prefix work/browser playwright@1.66.1 pngjs@7
work/browser/node_modules/.bin/playwright install firefox webkit
TMPDIR="$PWD/work/browser" NODE_PATH="$PWD/work/browser/node_modules" node tests/browsers.cjs
NODE_PATH="$PWD/work/browser/node_modules" node tests/report.cjs --full
```

The release sweep passed GIF block, bounds and timing checks for 66 GIFs containing 6,600 images. FFmpeg and Pillow agreed on every displayed RGB pixel. All canvases were opaque and all frame delays were 50 ms. Each reconstruction matched iteration 35 across all six rates. The optional `--rescore` flag also recomputes DSSIM and flicker.

The browser test uses installed Chrome plus Playwright Firefox and WebKit. It samples the compositor for a moving marker and a static color bar. Screenshot timing is approximate. On this Mac the test observed 20.01, 20.17 and 20.65 fps respectively. Safari 27.2 decoded and visibly animated the marker in an earlier manual check. Its exact frame cadence was not measured. The tests cover selected files and browser builds, without a guarantee for every decoder or display.
