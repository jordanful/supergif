# Supergif technical guide

A CPU encoder for opaque RGB video. The Rust binary implements palette learning, dithering, delta frames, GIF89a serialization and LZW using the standard library. The optional video front end uses FFmpeg to decode input. The DSSIM scorer lives in a separate crate and never runs inside the encoder.

[Explore the measured rate–distortion curves](REPORT.html) · [Read the experiment log](BENCHMARKS.md) · [Review follow-up](REVIEW.md)

## Encode a clip

Use a current stable Rust toolchain, FFmpeg with ffprobe and Python 3.11 or later.

```sh
cargo build --release --locked
./samples.sh
./supergif samples/elephant.mkv elephant.gif
./supergif --fps 20 --width 640 --rate 2 samples/egret.mkv egret.gif
```

The front end preserves supported constant rates by default. Supply `--fps` to explicitly resample other material. GIF delays use integer hundredths of a second. The encoder accepts **1, 2, 4, 5, 10, 20, 25 and 50 fps** for uniform delays of at least 20 ms. A uniform 30 fps interval cannot be expressed exactly. Each input frame gets one image descriptor and one nonzero delay. Playback depends on browser scheduling and display refresh.

`--rate` is a penalty on additional bits and canvas changes, from 0 to 12. Start at 1. Try 0.5 for detail, 2.5 for a smaller output, or 4–8 for tighter limits. Expect detail loss and possible motion trails as this increases. A rate of 0 still uses palette quantization. File size need not change monotonically. Review the result at playback speed.

### Experimental dithering for detailed footage

The [optimization trials](BENCHMARKS.md#iteration-66) include a separate build that diffuses more quantization error in textured regions and varies the cost of updates with local detail. On the 11 full clips it saved an estimated 3.77% in pooled bytes at matched DSSIM. The saving was 0.39% on the three holdouts. It increased flicker on some clips, especially egret. The default build keeps the original rendering policy.

To try the experiment with the video front end, build it in a separate directory and place the wrapper beside its encoder.

```sh
cargo build --release --locked --features experimental-texture --target-dir work/texture
cp supergif work/texture/supergif
cp work/texture/release/supergif work/texture/supergif-encoder
work/texture/supergif samples/egret.mkv work/texture/egret.gif
```

### Raw RGB input

For interleaved 8-bit sRGB input, invoke the binary directly. Supply tightly packed frames, top row first.

```sh
target/release/supergif 854 480 20 input.rgb --rate 1 out.gif
```

The encoder reads a regular input file several times, a few frames at a time, and buffers its output. Memory includes the active frames, compression workers, shot boundaries and buffered GIF output. The input must not change during the encode. If the encoder detects a size or modification time change, it stops before writing the output. Input from a pipe is still held in memory. The video front end uses a temporary RGB file. Five seconds at 854×480 and 20 fps needs about 123 MB of that storage. Use short clips. The first frame initializes an opaque canvas. Internally, index 255 denotes an unchanged pixel. On the wire the highest index of the active table is transparent. Input alpha, HDR tone mapping and variable frame durations are outside this implementation.

## Compare the GIFs

Open [REPORT.html](REPORT.html) and choose a clip and two encoder settings. Click either GIF to see it at its native size. **Restart both** reloads the pair together. Browser decoding can introduce small playback offsets. Each preview uses the original measured file and shows its own size, DSSIM and flicker.

The [examples](examples/) directory contains Supergif rate 2.5 and gifski Q100 outputs for the four-cut edit, the moving grid and the Wikipedia recording, plus Supergif rate 2 and gifski Q100 for the sunset. Keep this directory, [CORPUS.md](CORPUS.md) and [BD_RATE.csv](BD_RATE.csv) beside the HTML when sharing the examples and CSV download. The chart and BD-rate tables work without these assets. With the full local benchmark cache, all 660 GIFs are selectable. Regenerate the eight bundled files with `python3 report.py --bundle-examples` after a new sweep.

## BD-rate at matched DSSIM

The [BD-rate section of the report](REPORT.html#bd-rate) compares Supergif with each baseline over the quality range both reached. A BD-rate of −20% means Supergif needed an estimated 20% fewer bytes at equal DSSIM, averaged over that range. The mean gives each eligible clip equal weight.

| Baseline | Mean per clip | Smaller / eligible | Mean on the same 7 clips | Pooled across 11 clips |
|:--|--:|--:|--:|--:|
| FFmpeg palettegen/paletteuse | −19.12% | 9 / 9 | −19.70% | −30.65% |
| gifsicle -O3 --lossy=80 | −17.05% | 6 / 7 | −17.05% | −32.19% |
| gifski | −31.85% | 11 / 11 | −27.14% | −25.80% |

**Coverage matters.** The edit and moving grid had no shared error range with FFmpeg or gifsicle. Flight and terminal also had none with gifsicle. The Wikipedia recording used 2.87% more bytes than gifsicle over their shared range. Two pairwise comparisons covered less than 10% of Supergif’s error range. Excluding aerial versus gifsicle and the moving grid versus gifski changes those means to −13.51% and −29.38%, respectively.

Choose **All four encoders** in the report to require the same error interval for every baseline within each clip. Seven clips qualify. For the separate pooled comparison, each setting contributes total bytes and mean DSSIM across all 11 clips. Restricting these pooled curves to their common interval of 1.3310–1.9069 DSSIM × 1,000 gives −27.03% against FFmpeg, −32.19% against gifsicle and −26.33% against gifski. A pooled comparison can include clips that lack individual overlap. DSSIM does not measure temporal flicker or encode time.

### Recalculate from the published measurements

```sh
python3 bdrate.py --csv RESULTS.csv --output BD_RATE.csv
python3 tests/bdrate_test.py
```

These commands need only the Python standard library. [BD_RATE.csv](BD_RATE.csv) contains the per-clip and pooled estimates, intervals, point counts and exclusions. For group rows, `bd_rate_pct` is pooled and `clip_mean_pct` is the arithmetic mean of eligible per-clip estimates. Columns starting with `common_` use the four-encoder intersection. Columns containing `wide_` exclude overlaps below 10% of Supergif’s measured DSSIM span.

[bdrate.py](bdrate.py) keeps the smallest file for each error and drops dominated points. It requires four distinct points on each frontier and a positive overlap. All clips are five seconds long, so byte ratios equal bitrate ratios. The calculation integrates piecewise cubic Hermite interpolants (PCHIP) of log bytes against linear DSSIM over the shared interval without extrapolation. It exponentiates the mean log-rate difference and reports the percentage change. The report also checks the effect of using log DSSIM. See [ITU-T HSTP-VID-WPOM](https://www.itu.int/dms_pub/itu-t/opb/tut/T-TUT-ASC-2020-HSTP1-PDF-E.pdf#page=11) and [Herglotz et al.](https://arxiv.org/abs/2304.12852) for the method and its limitations.

For an independent numerical check, install [bjontegaard](https://github.com/FAU-LMS/bjontegaard) version 1.3.0 in a virtual environment and run the same tests there. The reference check covers the linear and log DSSIM comparisons and the restricted four-encoder intervals.

## Results on 11 clips

The [offline chart](REPORT.html) and [measurements](RESULTS.csv) cover 60 settings on 11 five-second videos. The [corpus notes](CORPUS.md) list the source footage, credits and time ranges. Eight development clips cover wildlife, a synthetic gradient, a fast train, surf, a sunset, a screen capture and a four-cut edit. Three additional recordings of aerial surfing, an aircraft window and a terminal stayed out of the quick optimization runs. Full runs use 100 frames per clip. The totals sum decimal MB and average per-clip errors with equal weight. Lower is better in all three columns.

| Method | MB | DSSIM ×1000 | Flicker |
|:--|--:|--:|--:|
| Supergif 0.5 | 88.64 | 0.551 | 0.872 |
| Supergif 1 | 85.08 | 0.600 | 0.844 |
| Supergif 2 | 78.55 | 0.704 | 0.831 |
| Supergif 2.5 | 76.08 | 0.761 | 0.832 |
| Supergif 4 | 70.04 | 0.936 | 0.843 |
| Supergif 8 | 60.29 | 1.415 | 0.869 |
| Pre-review 0.5 | 91.97 | 0.536 | 0.890 |
| Pre-review 1 | 89.72 | 0.568 | 0.860 |
| Pre-review 2 | 84.76 | 0.642 | 0.836 |
| Pre-review 2.5 | 82.71 | 0.683 | 0.832 |
| Pre-review 4 | 77.52 | 0.814 | 0.836 |
| Pre-review 8 | 67.73 | 1.232 | 0.877 |
| FFmpeg 256 / sierra2_4a | 107.24 | 0.947 | 2.458 |
| gifsicle lossy80 on that GIF | 96.49 | 1.331 | 2.660 |
| FFmpeg 256 / no dithering | 83.90 | 1.310 | 0.933 |
| gifsicle lossy80 on undithered GIF | 75.81 | 1.692 | 1.241 |
| gifski Q100 | 99.27 | 0.805 | 1.215 |
| gifski Q90 | 70.47 | 2.591 | 1.465 |

**Rate selection.** On this corpus rate 2.5 beats the pre-review rate 4 in total size, DSSIM and flicker. It uses 1.9% fewer bytes and has 6.5% lower mean DSSIM and 0.5% lower flicker. At the same default setting, rate 1 uses 5.2% fewer bytes and flicker falls 1.9%, with 5.6% higher DSSIM. Rate 0.5 gives lower DSSIM than the previous default at 1.2% less total size, with 1.4% more flicker. These are measured points. The same numeric rate has different effects after the change to clip-level pricing.

On the three held-out clips the default used 18.87 MB at 0.433 DSSIM ×1000 and 0.772 flicker. FFmpeg sierra2_4a measured 25.11 / 0.738 / 1.810, its lossy80 derivative 20.53 / 1.754 / 2.333 and gifski Q100 22.21 / 0.750 / 1.036. These clips were excluded from short development runs. They have appeared in prior release evaluations.

**Limitations.** The four-cut edit is still larger than the FFmpeg sierra2_4a output at rate 1. The Wikipedia screen recording has higher DSSIM than gifski Q100. Two new palette weighting experiments made that score worse and were dropped. Smooth skies can show grain. Static-region flicker does not measure motion trails. Review moving content at its intended size and speed.

The published release took **5.38 s** on elephant and **6.49 s** on aerial in its original isolated runs on this Apple silicon Mac. Both clips are five seconds at 854×480 and 20 fps. Times include the Rust process reading RGB and writing GIF, excluding video extraction and scoring. For version 0.1.1 before the input and search changes, see the [paired timings against a fresh build of the original encoder](BENCHMARKS.md#iteration-66).

## How it works

1. Detect abrupt histogram changes and accumulated color drift in Oklab. Compare the whole clip against a partition into shots, including all repeated palette bytes. The longest shot uses the global palette. Other shots can carry local tables. The two encodes run concurrently.
2. Check for up to 255 distinct RGB values during scene detection, skipping unchanged spans. For an exact palette, map source colors directly to indices and skip unchanged rows. Otherwise sample across each shot using stratified offsets, split high-variance clusters and refine with six Lloyd passes. Refill duplicate palette slots from poorly represented colors. Share nearest-neighbor searches for exact duplicates while preserving accumulation order. After rounding to sRGB, cache a list of possible nearest colors for each visited Oklab cube. Fall back to the k-d tree on ties, overflow and small inputs. Smooth shots receive additional lightness resolution. The transform follows [Ottosson's Oklab equations](https://bottosson.github.io/posts/oklab/).
3. Calibrate the bit price once from the whole clip. At rate zero the bit penalty is zero and the lossy phrase search is skipped. Diffuse Oklab errors in alternating directions using two rows of storage and activity on all four sides. Consider the next frame, the change from the previous source pixel and the last reconstructed canvas. Detect repeated RGB frames before conversion and reuse the current pixels for lookahead. Recompute crop bounds after refinement and use disposal 1. Even a fully unchanged frame carries a timed transparent pixel.
4. Walk live LZW phrase extensions to score alternative symbols against the bits needed to emit the pending prefix and any required CLEAR. Compare the candidate with the original using exact fixed-limit byte counts including sub-block overhead. This is a greedy pixel search with a frame-level check. It does not solve the entire sequence optimally.
5. Price several dictionary limits and find a shortest path through possible reset points spaced 256 pixels apart. At a reset the encoder can switch between transparent gaps, short-gap repainting, extending matching colors and full repainting without changing the displayed frame. Price overlapping searches together in a shared trie while retaining each start’s dictionary membership. Search up to 12,288 pixels ahead and try sparse longer spans up to 196,608 on compressible regions. Freeze the dictionary after saturation until the selected reset, charging twelve bits for each additional emission. A bounded worker pool handles lossless frame compression. Results are serialized in display order.
6. Literal pairs use a 128 KiB table with four generation bits. Long prefixes have a direct successor for transparency and a hash table for other symbols. Compute the exact bit count from the current dictionary size and the code width thresholds. Rebase the selected LZW codes for compact color tables when up to 127 opaque entries suffice. The [GIF89a specification](https://www.w3.org/Graphics/GIF/spec-gif89a.txt) defines graphic control, transparency and variable-width LZW. A NETSCAPE2.0 application extension requests continuous looping. No zero-delay tiling is used.

## Reproduce the benchmarks

Install gifsicle and optionally gifski. Cargo builds the pinned dssim-core dependency for the separate scorer. The harness looks in `/samples` if it exists, otherwise `./samples`. The commands below explicitly select the local corpus. Full sweeps use native coded dimensions on a shared 20 fps timeline. Quick sweeps use at most 320 pixels of width and the first 40 frames. A complete run caches many gigabytes of footage in `work/`.

```sh
./samples.sh
python3 bench.py --samples samples --quick --development --baseline --jobs 4
python3 bench.py --samples samples --quick --development --name trial --note "New candidate" --jobs 4
python3 bench.py --samples samples --baseline --dense --resume --jobs 3
for r in 0 0.5 1 2 2.5 4 6 8 10 12; do
    python3 bench.py --samples samples --name "review-r$r" --args="--rate $r" --note "Full sweep" --jobs 4
done
python3 report.py --bundle-examples
```

To include the two previous encoders in a fresh report, build their tracked sources separately and run them on the same cached RGB inputs.

```sh
mkdir -p work/pre-review
git archive 83c3747 Cargo.toml Cargo.lock src | tar -x -C work/pre-review
cargo build --release --locked --manifest-path work/pre-review/Cargo.toml
for r in 0.5 1 2 2.5 4 8; do
    python3 -c 'import bench; bench.ENC="work/pre-review/target/release/supergif"; bench.main()' \
        --samples samples --name "final-r$r" --args="--rate $r" --jobs 4 --note "Encoder 83c3747"
done
mkdir -p work/previous
git archive 1f7144f Cargo.toml Cargo.lock src | tar -x -C work/previous
cargo build --release --locked --manifest-path work/previous/Cargo.toml
for r in 1 2 4; do
    python3 -c 'import bench; bench.ENC="work/previous/target/release/supergif"; bench.main()' \
        --samples samples --name "prev-r$r" --args="--rate $r" --jobs 3 --note "Encoder 1f7144f"
done
python3 report.py
```

Each run appends measurements to [BENCHMARKS.md](BENCHMARKS.md). Use unique names to preserve previous GIFs and JSON in `work/{quick,full}/`. Commit code before measuring. An asterisk marks a dirty tree. A source hash identifies each input. Use one job for latency measurements. The default report includes all matching `review-r`, `final-r`, `prev-r` and baseline results from the current corpus. Use `--prefix` for another sweep. The CSV identifies `final-r` as encoder revision `83c3747` and `prev-r` as encoder revision `1f7144f`. Concurrent runs measure throughput and can interfere with one another's timings.

The dense FFmpeg sweep runs palettegen/paletteuse with palette limits from 32 to 256 in steps of 32, both undithered and with sierra2_4a, plus Bayer at 256. Each of these 17 GIFs goes through `gifsicle -O3 --lossy=80`. Gifski gets RGB PNGs at Q50, Q75, Q90, Q95, Q98, Q99 and Q100 with explicit dimensions. The shorter default sweep uses five FFmpeg settings, their five gifsicle derivatives and four gifski settings. The two historical Supergif builds appear only in the comparison chart.

The harness checks dimensions, presentation times and duration, decodes the composited GIF with FFmpeg, and samples at the reference cadence. It compares every frame with DSSIM and reports the mean and 95th percentile. Flicker measures the RMS difference between source and reconstruction frame-to-frame RGB changes where every channel in a 3×3 source neighborhood changed by at most three levels. The frame count and all delays must agree with the reference for Supergif.

## Validation

```sh
cargo test
python3 tests/format.py
python3 tests/cli.py
# After the full sweep, with Pillow installed for independent decoding
python3 tests/corpus.py review-r0 review-r0.5 review-r1 review-r2 review-r2.5 review-r4 review-r6 review-r8 review-r10 review-r12 --cross-decode
npm install --prefix work/browser playwright@1.66.1 pngjs@7
work/browser/node_modules/.bin/playwright install firefox webkit
TMPDIR="$PWD/work/browser" NODE_PATH="$PWD/work/browser/node_modules" node tests/browsers.cjs
NODE_PATH="$PWD/work/browser/node_modules" node tests/report.cjs --full
```

The release sweep passed GIF structure, bounds and timing checks for 110 GIFs containing 11,000 images. FFmpeg and Pillow agreed on every displayed RGB pixel. All canvases were opaque and all frame delays were 50 ms. The optional `--rescore` flag recomputes DSSIM and flicker.

The browser test uses installed Chrome plus Playwright Firefox and WebKit. It samples a moving marker and a static color bar. Screenshot timing is approximate. The compositor test sampled 20.20, 20.07 and 20.49 fps in Chrome, Firefox and WebKit respectively. Safari cadence remains unmeasured. Safari 27.2 visibly animated the marker in an earlier manual check. Browser tests cover selected files and builds.

## Publishing a release

1. Update the package version in `Cargo.toml`, run `cargo check` to refresh `Cargo.lock`, and review `release/NOTES.md`. Commit the changes and push to `master`.
2. Run the [Release workflow](https://github.com/jordanful/supergif/actions/workflows/release.yml) manually to test the four native builds without publishing. Each job runs the Rust tests, unpacks its archive, checks the CLI and encodes a small RGB fixture.
3. After all jobs pass, tag that commit with the matching stable version (for example, `git tag -a v0.1.2 -m "Supergif 0.1.2"`) and push the tag with `git push origin v0.1.2`. Pushing the tag rebuilds and publishes the four archives and `SHA256SUMS` on GitHub. The tag must match the version reported by the compiled encoder.
4. In a checkout of the [Homebrew tap](https://github.com/jordanful/homebrew-tap), run `python3 update.py v0.1.2` with the published tag. The script verifies all four downloads and regenerates the formula. Review and push the formula change, then run `brew update`, install or upgrade `jordanful/tap/supergif`, and run `brew test jordanful/tap/supergif`.
