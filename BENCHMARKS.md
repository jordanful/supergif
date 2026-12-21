# GIF89a experiment log

All clips use an identical 20 fps RGB24 reference. Quick runs use up to 40 frames and 320 px width. Full runs use every frame at original resolution. Lower is better in every numeric column. Deltas compare against the same clip's FFmpeg 256-color sierra2_4a output. KB means 1,000 bytes. DSSIM and its 95th percentile are scaled by 1,000. Flicker is RMS error in consecutive RGB changes on a 3×3 near-static source mask, in 8-bit levels. A dash means no static observations. Elapsed seconds measure the encoder process, excluding source preparation, metric calculation and, for lossy80, creation of the FFmpeg input. A star marks an uncommitted change. Logs include rejected trials.

Apple Silicon, FFmpeg 9.1, gifsicle 1.99 (-O3 --lossy=80), gifski 1.34.0, dssim-core 3.5.1.

## Iteration 66

The new default encoded all eleven full-resolution clips in **41.16 s**, down from **52.00 s** for a fresh build of `a988dd3`. That is **20.9% less wall time** and 6.8% less CPU time. Each clip ran once per build at rate 1, alternating the order between clips. The new default finished sooner on every clip and produced byte-identical GIFs.

The separate `experimental-texture` build saved an estimated **3.77% in pooled bytes at matched DSSIM** against the original encoder. Its gain on the three holdouts was **0.39%**, and some clips showed more flicker. It remains opt-in.

### Two-pass prototype comparison

[Individual runs](experiments/timing.csv) · [Four-rate measurements](experiments/texture.csv) · [Try the experiment](GUIDE.md#experimental-dithering-for-detailed-footage)

The baseline was a fresh release build of `a988dd3`. The two candidates were measured as standalone builds before the policies were combined behind a Cargo feature. Optimized uses the new default policy. Texture also changes dithering and bit allocation. All builds used the same Rust 1.100.0 toolchain on this Apple silicon Mac. Each process read the same cached RGB and wrote a GIF. No other clips, video extraction or scoring ran alongside the timed encodes. Two passes per clip reversed the build order, alternating which order came first across clips. Seconds are the per-clip mean at rate 1. The last row sums these means. Compare within this run because machine load and temperature can shift absolute times between sessions.

| Clip | Original s | Optimized s | Time change | Texture s | Texture BD-rate |
|:--|--:|--:|--:|--:|--:|
| aerial | 10.323 | 9.421 | −8.7% | 9.470 | −1.57% |
| edit | 3.947 | 3.344 | −15.3% | 3.329 | 0.00% |
| egret | 3.995 | 2.999 | −24.9% | 3.375 | −6.78% |
| elephant | 8.318 | 6.257 | −24.8% | 7.388 | −6.15% |
| flight | 2.901 | 2.153 | −25.8% | 2.266 | +1.39% |
| orbit | 0.690 | 0.505 | −26.9% | 0.534 | 0.00% |
| sunset | 3.821 | 3.393 | −11.2% | 3.420 | 0.00% |
| surf | 8.714 | 6.420 | −26.3% | 6.328 | 0.00% |
| terminal | 1.201 | 0.656 | −45.3% | 0.614 | — |
| train | 4.038 | 3.576 | −11.4% | 3.669 | −4.23% |
| wiki | 2.613 | 2.325 | −11.0% | 2.347 | 0.00% |
| All clips | 50.560 | 41.049 | −18.8% | 42.740 | −3.77% |

The optimized prototype took 18.8% less wall time with exactly the same 85,077,848 output bytes. This measures the combined effect of four changes.

- Cache up to eleven possible winners for each visited Oklab cube. An anchor palette color bounds the error throughout the cube by its distance to the farthest corner. Discard a color only when even its nearest point in the cube exceeds that bound. Resolve ties, crowded cells and hash misses after eight probes with the original k-d tree. This costs at most 1 MiB per active shot. Exact palettes and shots below 65,536 pixels bypass the grid.
- During lossy phrase refinement, jump straight to an available transparent extension on a held pixel. No legal sibling can improve its distortion, and transparency already wins ties. Reset these links with the dictionary.
- Keep two rows of diffusion errors. At 854×480 that drops the error buffers from 4,929,312 to 20,496 bytes per active shot. Skip the final canvas error sum when there is only one partition.
- Compare adjacent RGB frames before converting to Oklab. A duplicate remains the lookahead for its predecessor and gets its own timed transparent image. Competing partitions still score it.

Summed process CPU time fell 7.0% with the optimized build. The two original terminal runs differed substantially (0.86 s and 1.54 s). Excluding terminal, the optimized build took 18.2% less wall time. A second run after integration slowed sharply mid-test, including a 14.28 s baseline sunset encode versus 3.82 s in the complete trial. A cooldown and retry still produced much slower baseline runs. The table uses only the first complete trial. Treat these as within-run measurements on one machine.

The timing CSV identifies the original complete comparison as `prototypes`, the two incomplete attempts as `interrupted` and `retry`, and the subsequent full check as `integrated`.

### Texture experiment

The existing palette trainer counts neighboring samples with squared Oklab distance below 0.5. If at most 80% qualify and the palette is lossy, the experiment reintroduces diffusion above the undithered transition band, raises the bit penalty as texture increases, and penalizes repainting more strongly at very low motion. Smooth shots keep their original policy. Six clips matched the baseline byte for byte at all four rates.

| Rate | Original MB | Texture MB | Size change | Original DSSIM ×1000 | Texture DSSIM ×1000 | DSSIM change | p95 change | Flicker change |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 0.5 | 88.637 | 89.547 | +1.03% | 0.55065 | 0.51004 | −7.38% | −6.45% | +0.34% |
| 1 | 85.078 | 84.751 | −0.38% | 0.59978 | 0.56280 | −6.17% | −5.32% | +0.39% |
| 2.5 | 76.076 | 74.596 | −1.95% | 0.76123 | 0.72971 | −4.14% | −3.86% | +0.32% |
| 6 | 64.419 | 62.612 | −2.80% | 1.17379 | 1.14365 | −2.57% | −2.41% | −0.24% |

The [BD-rate calculation](bdrate.py) uses just these four settings on each side, including the matching `review-r` rows from the original sweep. Pooled curves use total bytes and mean DSSIM over the common range 0.55065–1.14365. The eight development clips gave −4.78% and the three holdouts gave −0.39%. The arithmetic mean across ten eligible individual clips was −1.73%. Terminal had fewer than four distinct frontier points. Four points are the minimum for this calculation, so treat the interpolation as an estimate.

The largest matched-quality savings were on egret (6.78%), elephant (6.15%) and train (4.23%). Aerial saved 1.57% and flight used 1.39% more. At the same numeric setting there are other tradeoffs. Egret flicker rose 3.76% at rate 1. Elephant at rate 6 saved 7.76% in size with a 9.46% increase in DSSIM. These tests measure spatial error and near-static flicker, leaving motion trails and subjective preference unassessed.

### Other trials

The quick screen used the first 40 frames of the eight development clips, up to 320 pixels wide, at rate 1. Deltas are against the same encoder as the full baseline. The two final rows below initially applied the new policy to all lossy shots.

| Trial | Total bytes | Mean DSSIM | Mean flicker |
|:--|--:|--:|--:|
| Feed phrase residuals into the next horizontal target | −0.16% | +0.36% | +0.62% |
| Favor a hold if nearby pixels held | −0.65% | +2.03% | −2.47% |
| Keep chroma diffusion active at edges | +2.85% | −4.63% | +6.32% |
| Apply a 60% diffusion floor | +2.86% | −5.55% | +9.26% |
| Scale update and phrase costs by activity | −1.33% | −2.39% | +2.36% |
| Resume diffusion in texture and vary bit price | −0.45% | −8.64% | +1.87% |
| Also raise the low-motion penalty | −0.91% | −6.97% | +0.73% |

Applying the new diffusion to every shot hurt matched-quality size on the quick wiki, edit, surf and sunset clips. The final trial restricts the change to detailed shots and uses a steeper low-motion penalty. A full-resolution check on wiki showed a 10.85% size increase with the ungated trial at rate 1.

Keeping only the cheapest fixed mask in the adaptive LZW search added 9,669 bytes across eight quick clips. Searching all masks every eighth start added 2,512 bytes across a five-clip subset (train, elephant, sunset, wiki and orbit). Direct addressing, folded hash tables, extra conversion threads and concurrent fixed-plan pricing produced no consistent timing win in the shared-CPU trials. The default retains the full mask search.

### Reproduction and checks

Use the [local corpus and benchmark setup](GUIDE.md#reproduce-the-benchmarks). Build the three encoders separately so that changing features leaves each executable available.

```sh
mkdir -p work/original
git archive a988dd3 Cargo.toml Cargo.lock src | tar -x -C work/original
cargo build --release --locked --manifest-path work/original/Cargo.toml
cargo build --release --locked
cargo build --release --locked --features experimental-texture --target-dir work/texture
for r in 0.5 1 2.5 6; do
    python3 -c 'import bench; bench.ENC="work/texture/release/supergif"; bench.main()' \
        --samples samples --name "texture-r$r" --args="--rate $r" --jobs 1
done
python3 tests/corpus.py texture-r0.5 texture-r1 texture-r2.5 texture-r6 --cross-decode
```

For timing, use each binary directly with `WIDTH HEIGHT 20 ref.rgb --rate 1 out.gif` on the same full-resolution cached reference. Measure only the process and compare files outside the timed section. Run the Rust tests with both `cargo test --locked` and `cargo test --locked --features experimental-texture`.

Both integrated builds reproduced their respective test outputs on all eleven full clips at rate 1. All 44 experimental GIFs from the four-rate sweep passed structure and timing checks. FFmpeg and Pillow agreed on every displayed pixel of the 4,400 frames. The new BD-rate integrals agreed with SciPy to eight decimal places. Format and CLI fixtures, the Rust tests, Clippy and the existing BD-rate reference tests passed.

## BD-rate analysis after iteration 65

[Interactive comparison](REPORT.html#bd-rate) · [BD-rate data](BD_RATE.csv) · [660 measurements](RESULTS.csv) · [Method and reproduction](GUIDE.md#bd-rate-at-matched-dssim)

Revision `c18c7fd` adds the dense baseline sweep. Encoder sources match the retained iteration 62 build. The 341 additional measurements cover 11 clips at four more Supergif rates (0, 6, 10, 12), 12 more FFmpeg settings, their 12 gifsicle derivatives and three more gifski qualities. The original 319 rows are unchanged. The two historical Supergif encoders are excluded from the BD-rate calculation.

| Baseline | Pairwise mean | Eligible clips | Pooled DSSIM ×1000 interval | Pooled BD-rate | Pooled on common interval |
|:--|--:|--:|--:|--:|--:|
| FFmpeg | −19.12% | 9 / 11 | 0.9471–1.9069 | −30.65% | −27.03% |
| gifsicle -O3 --lossy=80 | −17.05% | 7 / 11 | 1.3310–1.9069 | −32.19% | −32.19% |
| gifski | −31.85% | 11 / 11 | 0.8054–1.9069 | −25.80% | −26.33% |

Negative BD-rate means fewer bytes for Supergif at matched DSSIM. Each mean weights eligible clips equally. Pooled curves use total bytes and mean DSSIM across all 11 clips. Each curve uses at least four distinct frontier points and PCHIP on log bytes versus linear DSSIM. No extrapolation was used. The four-way pooled interval is 1.3310–1.9069. Restricting the per-clip means to the same seven clips and quality ranges gives −19.70%, −17.05% and −27.14% in table order.

Supergif won 26 of 27 eligible pairwise comparisons. Wiki versus gifsicle was +2.87%. Six pairs had no shared range. Overlap covered only 6.2% of Supergif’s range for aerial versus gifsicle and 2.2% for orbit versus gifski. Dropping these narrow pairs changes the respective means to −13.51% and −29.38%. The held-out pooled gifsicle curve has no overlap with Supergif.

All 44 new Supergif files passed format and timing checks. FFmpeg and Pillow decoded identical RGB on all 4,400 frames. All 97 numeric checks against bjontegaard 1.3.0 and SciPy agreed to eight decimal places. Individual runs are appended under revision `c18c7fd`.

## Iteration 65 · post-review release

[Interactive report with GIFs](REPORT.html) · [Current measurements](RESULTS.csv) · [Review follow-up](REVIEW.md) · [Reproduction](GUIDE.md)

The retained build `6024a26` has the same encoder sources as iteration 62 (`87f6ecc`). Pre-review is iteration 44 (`83c3747`). All eleven five-second clips are included. The chart also includes the original i20 build. Sizes are summed and mean errors are unweighted across clips. Each p95 value is the mean of the individual clip percentiles.

| Method | KB | DSSIM ×1000 | Mean p95 ×1000 | Flicker |
|:--|--:|--:|--:|--:|
| Supergif 0.5 | 88,636.58 | 0.55065 | 0.69030 | 0.87210 |
| Supergif 1 | 85,077.85 | 0.59978 | 0.75481 | 0.84388 |
| Supergif 2 | 78,545.48 | 0.70432 | 0.90040 | 0.83060 |
| Supergif 2.5 | 76,075.89 | 0.76123 | 0.98277 | 0.83192 |
| Supergif 4 | 70,042.56 | 0.93596 | 1.21854 | 0.84327 |
| Supergif 8 | 60,288.39 | 1.41488 | 1.84473 | 0.86942 |
| Pre-review 0.5 | 91,966.44 | 0.53557 | 0.68973 | 0.88994 |
| Pre-review 1 | 89,719.42 | 0.56801 | 0.72582 | 0.86015 |
| Pre-review 2 | 84,764.32 | 0.64222 | 0.82299 | 0.83593 |
| Pre-review 2.5 | 82,711.47 | 0.68281 | 0.87668 | 0.83163 |
| Pre-review 4 | 77,515.07 | 0.81432 | 1.04291 | 0.83610 |
| Pre-review 8 | 67,726.64 | 1.23221 | 1.63223 | 0.87678 |
| FFmpeg 256 / sierra2_4a | 107,236.25 | 0.94714 | 1.35742 | 2.45814 |
| gifsicle lossy80 on that GIF | 96,486.09 | 1.33104 | 2.24163 | 2.65998 |
| FFmpeg 256 / no dithering | 83,899.01 | 1.31050 | 1.85030 | 0.93268 |
| gifsicle lossy80 on undithered GIF | 75,812.27 | 1.69197 | 2.76885 | 1.24110 |
| gifski Q100 | 99,273.84 | 0.80542 | 1.12249 | 1.21486 |
| gifski Q90 | 70,472.75 | 2.59110 | 3.51193 | 1.46502 |

**Rate selection.** On this corpus rate 2.5 beats the pre-review rate 4 in total size, DSSIM and flicker. It uses 1.9% fewer bytes and has 6.5% lower mean DSSIM and 0.5% lower flicker. At the same default setting, rate 1 uses 5.2% fewer bytes and flicker falls 1.9%, with 5.6% higher DSSIM. Rate 0.5 gives lower DSSIM than the previous default at 1.2% less total size, with 1.4% more flicker. These are measured points. The same numeric rate has different effects after the change to clip-level pricing.

The default took **5.38 s** on elephant and **6.49 s** on aerial in isolated runs on this Apple silicon Mac. Both are five seconds at 854×480 and 20 fps. Times include the Rust process reading RGB and writing GIF, excluding video extraction and scoring. The pre-review build took 9.45 s and 11.46 s in its original runs.

The release sweep passed GIF structure, bounds and timing checks for 66 GIFs containing 6,600 images. FFmpeg and Pillow agreed on every displayed RGB pixel. All canvases were opaque and all frame delays were 50 ms. The compositor test sampled 20.20, 20.07 and 20.49 fps in Chrome, Firefox and WebKit respectively. Safari cadence remains unmeasured.

## Historical comparison after iteration 45 · expanded release

[Interactive curves](REPORT.html) · [Current measurements](RESULTS.csv) · [Footage and holdouts](CORPUS.md) · [Reproduction](GUIDE.md)

The retained build `83c3747` uses the encoder from i44 after dropping the slower i45 child lists. All eleven five-second clips are included. Sizes are summed and each clip has equal weight for error and flicker. Previous refers to `1f7144f` rebuilt for the same inputs. The 2.5 setting was added after the first expanded sweep. The three held-out clips were excluded from quick tuning runs. See the report for separate results and exceptions on individual clips.

| Method | KB | DSSIM ×1000 | Mean p95 ×1000 | Flicker |
|:--|--:|--:|--:|--:|
| Supergif 0.5 | 91,966.44 | 0.53557 | 0.68973 | 0.88994 |
| Supergif 1 | 89,719.42 | 0.56801 | 0.72582 | 0.86015 |
| Supergif 2 | 84,764.32 | 0.64222 | 0.82299 | 0.83593 |
| Supergif 2.5 | 82,711.47 | 0.68281 | 0.87668 | 0.83163 |
| Supergif 4 | 77,515.07 | 0.81432 | 1.04291 | 0.83610 |
| Supergif 8 | 67,726.64 | 1.23221 | 1.63223 | 0.87678 |
| Previous 1 | 84,802.16 | 0.77589 | 1.06550 | 0.93424 |
| Previous 2 | 78,357.55 | 0.96596 | 1.31151 | 0.92181 |
| Previous 4 | 68,510.71 | 1.40749 | 1.83015 | 0.92967 |
| FFmpeg 256 / sierra2_4a | 107,236.25 | 0.94714 | 1.35742 | 2.45814 |
| gifsicle lossy80 on that GIF | 96,486.09 | 1.33104 | 2.24163 | 2.65998 |
| FFmpeg 256 / no dithering | 83,899.01 | 1.31050 | 1.85030 | 0.93268 |
| gifsicle lossy80 on undithered GIF | 75,812.27 | 1.69197 | 2.76885 | 1.24110 |
| gifski Q100 | 99,273.84 | 0.80542 | 1.12249 | 1.21486 |
| gifski Q90 | 70,472.75 | 2.59110 | 3.51193 | 1.46502 |

The new rates 2.5, 4 and 8 improve all three aggregate measures over the previous rates 1, 2 and 4, respectively. At the same default rate the new encoder spends 5.8% more bytes for 26.8% less DSSIM. No interpolation is used. Relative to i35 the final default saved 188,622 bytes across the 11 clips without a pixel change.

In single-clip runs on this Apple silicon Mac, the default took **9.45 s** on elephant and **11.46 s** on aerial. Both are five seconds at 854×480 and 20 fps. Times include the Rust process reading RGB and writing GIF, excluding video extraction and quality scoring.

The release sweep passed GIF block, bounds and timing checks for 66 GIFs containing 6,600 images. FFmpeg and Pillow agreed on every displayed RGB pixel. All canvases were opaque and all frame delays were 50 ms. Each reconstruction matched iteration 35 across all six rates. The optional `--rescore` flag also recomputes DSSIM and flicker.

The 20 fps moving marker was sampled in Chrome, Firefox and WebKit. On this Mac the test observed 20.01, 20.17 and 20.65 fps respectively. Safari cadence remains unmeasured.

## Historical comparison after iteration 20 · original three clips

[Interactive curves by clip and metric](REPORT.html) · [Method and reproduction](GUIDE.md)

The original corpus consisted of three five-second videos. These are total decimal KB and unweighted means of per-clip errors. Each row was measured directly.

| Method | KB | DSSIM ×1000 | Flicker |
|:--|--:|--:|--:|
| Supergif 0.45 | 43629.51 | 0.84822 | 0.75476 |
| **Supergif 1** | **42436.14** | **0.91677** | **0.69204** |
| Supergif 2 | 39428.56 | 1.09219 | 0.66015 |
| Supergif 3 | 36985.19 | 1.29497 | 0.64417 |
| Supergif 5 | 33921.38 | 1.72377 | 0.63329 |
| Supergif 8 | 30789.55 | 2.51808 | 0.60517 |
| ff-256-sierra2_4a | 52964.88 | 1.09581 | 3.00507 |
| lossy80-256-sierra2_4a | 50507.78 | 1.19295 | 3.03559 |
| ff-256-none | 44281.52 | 1.93436 | 0.74688 |
| lossy80-256-none | 41974.75 | 2.03511 | 0.80266 |
| gifski-100 | 49897.03 | 1.02535 | 1.52999 |
| gifski-90 | 40282.21 | 2.50660 | 1.74258 |

On the 854×480 clip, the default ran in 12.06 seconds on CPU. All release runs used the same encoder source as e2a7b4b. Some run hashes differ because tests and utilities were added during the sweep. The starred release run involved test files only. All 1,800 release images passed layout, frame count, bounds and 5 cs delay checks. The separate hard-cut verification used 20 local tables for 40 images. The generated orbit clip is especially favorable for delta coding. Do not generalize its savings to camera footage.

## Observations

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · f6ae3f1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 1560.15 | +0.00% | 0.71738 | +0.00000 | 0.73149 | 3.0603 | 0.388 |
| lossy80-256-sierra2_4a | 1507.06 | -3.40% | 0.81693 | +0.09955 | 0.83140 | 3.1169 | 1.134 |
| ff-128-sierra2_4a | 1298.78 | -16.75% | 1.29286 | +0.57548 | 1.32016 | 3.7719 | 0.335 |
| lossy80-128-sierra2_4a | 1263.90 | -18.99% | 1.37024 | +0.65286 | 1.39899 | 3.7988 | 0.997 |
| ff-64-sierra2_4a | 1037.41 | -33.51% | 2.43759 | +1.72021 | 2.51817 | 4.7189 | 0.345 |
| lossy80-64-sierra2_4a | 1008.28 | -35.37% | 2.49305 | +1.77567 | 2.57499 | 4.7319 | 0.742 |
| ff-256-bayer | 1297.00 | -16.87% | 1.46572 | +0.74834 | 1.48662 | 1.2791 | 0.202 |
| lossy80-256-bayer | 1250.34 | -19.86% | 1.55908 | +0.84170 | 1.58182 | 1.3425 | 0.925 |
| ff-256-none | 1234.41 | -20.88% | 0.62569 | -0.09169 | 0.64617 | 1.2692 | 0.196 |
| lossy80-256-none | 1185.84 | -23.99% | 0.74577 | +0.02839 | 0.76261 | 1.3329 | 0.924 |
| gifski-90 | 953.12 | -38.91% | 3.79442 | +3.07704 | 4.74490 | 2.4248 | 0.247 |
| gifski-75 | 547.90 | -64.88% | 7.68268 | +6.96530 | 8.90837 | 2.0222 | 0.137 |
| gifski-50 | 174.23 | -88.83% | 17.98929 | +17.27191 | 19.84864 | 1.3865 | 0.059 |
| gifski-100 | 1450.69 | -7.02% | 1.26814 | +0.55076 | 1.86818 | 2.0075 | 0.201 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · f6ae3f1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 1955.24 | +0.00% | 1.00964 | +0.00000 | 1.06513 | 4.3657 | 0.478 |
| lossy80-256-sierra2_4a | 1898.40 | -2.91% | 1.05972 | +0.05008 | 1.12297 | 4.4006 | 0.911 |
| ff-128-sierra2_4a | 1629.13 | -16.68% | 1.79467 | +0.78503 | 1.88035 | 5.3085 | 0.522 |
| lossy80-128-sierra2_4a | 1568.93 | -19.76% | 1.81969 | +0.81005 | 1.90489 | 5.3165 | 0.847 |
| ff-64-sierra2_4a | 1266.69 | -35.22% | 3.49871 | +2.48907 | 3.66750 | 6.7109 | 0.495 |
| lossy80-64-sierra2_4a | 1204.77 | -38.38% | 3.52486 | +2.51522 | 3.69762 | 6.7213 | 0.742 |
| ff-256-bayer | 1854.70 | -5.14% | 1.69461 | +0.68497 | 1.73883 | 1.9178 | 0.397 |
| lossy80-256-bayer | 1804.32 | -7.72% | 1.72926 | +0.71962 | 1.77732 | 1.9667 | 0.836 |
| ff-256-none | 1825.78 | -6.62% | 1.10424 | +0.09460 | 1.14694 | 1.9010 | 0.419 |
| lossy80-256-none | 1770.31 | -9.46% | 1.15583 | +0.14619 | 1.20218 | 1.9480 | 0.864 |
| gifski-90 | 1493.31 | -23.63% | 3.54561 | +2.53597 | 4.64235 | 2.3123 | 0.239 |
| gifski-75 | 1122.08 | -42.61% | 5.74966 | +4.74002 | 7.37269 | 2.3239 | 0.215 |
| gifski-50 | 535.81 | -72.60% | 13.14919 | +12.13955 | 15.64958 | 2.2583 | 0.108 |
| gifski-100 | 1872.20 | -4.25% | 1.89308 | +0.88344 | 2.55997 | 1.9615 | 0.251 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · f6ae3f1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 184.70 | +0.00% | 0.90205 | +0.00000 | 0.91036 | 1.4570 | 0.102 |
| lossy80-256-sierra2_4a | 181.69 | -1.63% | 0.91414 | +0.01209 | 0.92199 | 1.4575 | 0.066 |
| ff-128-sierra2_4a | 208.71 | +13.00% | 1.55064 | +0.64859 | 1.57496 | 2.5995 | 0.104 |
| lossy80-128-sierra2_4a | 201.45 | +9.07% | 1.56172 | +0.65967 | 1.58646 | 2.5995 | 0.081 |
| ff-64-sierra2_4a | 203.04 | +9.93% | 3.63240 | +2.73034 | 3.65939 | 3.9612 | 0.107 |
| lossy80-64-sierra2_4a | 192.71 | +4.34% | 3.63558 | +2.73353 | 3.66290 | 3.9612 | 0.074 |
| ff-256-bayer | 96.59 | -47.70% | 1.59897 | +0.69692 | 1.60908 | 0.0899 | 0.074 |
| lossy80-256-bayer | 92.41 | -49.97% | 1.65855 | +0.75649 | 1.66833 | 0.0900 | 0.026 |
| ff-256-none | 60.00 | -67.51% | 2.67081 | +1.76876 | 2.70675 | 0.0936 | 0.052 |
| lossy80-256-none | 56.40 | -69.46% | 2.67468 | +1.77262 | 2.71064 | 0.0937 | 0.018 |
| gifski-90 | 164.04 | -11.19% | 1.08629 | +0.18424 | 1.11720 | 0.7293 | 0.087 |
| gifski-75 | 105.84 | -42.69% | 1.87574 | +0.97369 | 1.90338 | 0.4023 | 0.057 |
| gifski-50 | 39.02 | -78.87% | 3.81285 | +2.91080 | 5.13838 | 0.1414 | 0.046 |
| gifski-100 | 187.99 | +1.78% | 0.62573 | -0.27632 | 0.63121 | 0.7337 | 0.120 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 8b5fe6d

Global Oklab palette, nearest colors, exact index deltas

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i01 | 1245.38 | -20.18% | 0.59312 | -0.12426 | 0.60739 | 1.2517 | 0.486 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 8b5fe6d

Global Oklab palette, nearest colors, exact index deltas

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i01 | 1890.04 | -3.33% | 0.84263 | -0.16701 | 0.86990 | 1.7749 | 0.389 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 8b5fe6d

Global Oklab palette, nearest colors, exact index deltas

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i01 | 58.69 | -68.22% | 2.44752 | +1.54547 | 2.50819 | 0.0900 | 0.245 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 35fa5db

Bound temporal reuse by excess Oklab squared error

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i02 | 1058.37 | -32.16% | 0.67085 | -0.04653 | 0.69875 | 0.9196 | 0.445 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 35fa5db

Bound temporal reuse by excess Oklab squared error

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i02 | 1791.77 | -8.36% | 0.87528 | -0.13436 | 0.90484 | 1.3541 | 0.375 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 35fa5db

Bound temporal reuse by excess Oklab squared error

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i02 | 57.19 | -69.04% | 2.41624 | +1.51418 | 2.44697 | 0.0404 | 0.240 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 9ff34c3

Diffuse Oklab errors in locally smooth regions with locked static pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i03 | 1081.43 | -30.68% | 0.62346 | -0.09392 | 0.64766 | 0.9507 | 0.448 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 9ff34c3

Diffuse Oklab errors in locally smooth regions with locked static pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i03 | 1814.53 | -7.20% | 0.86179 | -0.14785 | 0.89431 | 1.8039 | 0.384 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 9ff34c3

Diffuse Oklab errors in locally smooth regions with locked static pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i03 | 78.48 | -57.51% | 0.63923 | -0.26282 | 0.65259 | 0.1013 | 0.315 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 82eaac8

Choose the smallest exact LZW stream across four CLEAR schedules per rectangle

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i04 | 1080.92 | -30.72% | 0.62346 | -0.09392 | 0.64766 | 0.9507 | 0.705 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 82eaac8

Choose the smallest exact LZW stream across four CLEAR schedules per rectangle

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i04 | 1814.53 | -7.20% | 0.86179 | -0.14785 | 0.89431 | 1.8039 | 0.409 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 82eaac8

Choose the smallest exact LZW stream across four CLEAR schedules per rectangle

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i04 | 77.34 | -58.12% | 0.63923 | -0.26282 | 0.65259 | 0.1013 | 0.312 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 9ace58b

Try compact local tables on sparse crops including the full palette overhead

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i05 | 1080.92 | -30.72% | 0.62346 | -0.09392 | 0.64766 | 0.9507 | 0.533 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 9ace58b

Try compact local tables on sparse crops including the full palette overhead

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i05 | 1814.53 | -7.20% | 0.86179 | -0.14785 | 0.89431 | 1.8039 | 0.481 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 9ace58b

Try compact local tables on sparse crops including the full palette overhead

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i05 | 77.34 | -58.12% | 0.63923 | -0.26282 | 0.65259 | 0.1013 | 0.367 |

### Decision after iteration 5

On the quick set i04 uses 2,972.79 KB in total with mean DSSIM ×1000 of 0.70816 and mean flicker 0.952. FFmpeg default used 3,700.09 KB / 0.87636, its lossy80 derivative 3,587.15 KB / 0.93026, gifski Q100 3,510.87 KB / 1.26232 and Q90 2,610.47 KB / 2.80877. i02 exposed a lower-rate tradeoff but still showed gradient bands. i03 removed the visible contouring. i04 saved bytes without changing decoded pixels. Rejected i05 because its local remapping paid no dividends after palette overhead on these samples.

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · f6ae3f1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 13155.35 | +0.00% | 1.05673 | +0.00000 | 1.09444 | 3.2897 | 2.384 |
| lossy80-256-sierra2_4a | 12559.22 | -4.53% | 1.24465 | +0.18793 | 1.30445 | 3.3515 | 10.961 |
| ff-128-sierra2_4a | 11100.17 | -15.62% | 1.93224 | +0.87551 | 2.01903 | 3.9886 | 2.039 |
| lossy80-128-sierra2_4a | 10735.08 | -18.40% | 2.09917 | +1.04245 | 2.20296 | 4.0137 | 9.611 |
| ff-64-sierra2_4a | 8993.25 | -31.64% | 3.67079 | +2.61406 | 3.79929 | 5.0068 | 2.034 |
| lossy80-64-sierra2_4a | 8710.33 | -33.79% | 3.81197 | +2.75524 | 3.94131 | 5.0196 | 7.072 |
| ff-256-bayer | 9613.49 | -26.92% | 1.76018 | +0.70345 | 1.80939 | 1.0492 | 0.671 |
| lossy80-256-bayer | 9130.51 | -30.59% | 1.90880 | +0.85207 | 1.97231 | 1.1221 | 7.848 |
| ff-256-none | 8564.44 | -34.90% | 0.91519 | -0.14154 | 0.95834 | 1.0384 | 0.512 |
| lossy80-256-none | 8060.56 | -38.73% | 1.11335 | +0.05663 | 1.17303 | 1.1194 | 7.354 |
| gifski-90 | 7644.62 | -41.89% | 3.76214 | +2.70541 | 4.55247 | 2.2344 | 1.079 |
| gifski-75 | 4176.93 | -68.25% | 8.68093 | +7.62420 | 9.84449 | 1.8669 | 0.682 |
| gifski-50 | 1276.34 | -90.30% | 23.18179 | +22.12507 | 25.04534 | 1.3074 | 0.306 |
| gifski-100 | 11947.33 | -9.18% | 1.11370 | +0.05698 | 1.56618 | 1.8094 | 1.203 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · f6ae3f1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 37856.26 | +0.00% | 1.33371 | +0.00000 | 1.60078 | 3.6505 | 3.847 |
| lossy80-256-sierra2_4a | 36023.44 | -4.84% | 1.42502 | +0.09130 | 1.70277 | 3.6806 | 11.556 |
| ff-128-sierra2_4a | 31948.31 | -15.61% | 2.11957 | +0.78586 | 2.49435 | 4.4908 | 4.109 |
| lossy80-128-sierra2_4a | 30104.57 | -20.48% | 2.17195 | +0.83823 | 2.54098 | 4.5007 | 13.585 |
| ff-64-sierra2_4a | 26094.09 | -31.07% | 4.14990 | +2.81618 | 5.19960 | 5.7230 | 4.938 |
| lossy80-64-sierra2_4a | 24229.47 | -36.00% | 4.18560 | +2.85189 | 5.23679 | 5.7357 | 12.421 |
| ff-256-bayer | 36291.23 | -4.13% | 1.88330 | +0.54958 | 2.08257 | 1.2508 | 1.463 |
| lossy80-256-bayer | 34665.43 | -8.43% | 1.96091 | +0.62719 | 2.20615 | 1.2969 | 11.466 |
| ff-256-none | 35554.11 | -6.08% | 1.37644 | +0.04273 | 1.57631 | 1.2023 | 1.150 |
| lossy80-256-none | 33783.32 | -10.76% | 1.48148 | +0.14776 | 1.74447 | 1.2886 | 10.852 |
| gifski-90 | 32224.25 | -14.88% | 2.56132 | +1.22760 | 3.10399 | 2.3734 | 2.136 |
| gifski-75 | 27550.25 | -27.22% | 4.73688 | +3.40317 | 5.46045 | 2.4808 | 2.104 |
| gifski-50 | 16427.74 | -56.60% | 12.30918 | +10.97546 | 13.91357 | 2.3253 | 1.355 |
| gifski-100 | 37447.23 | -1.08% | 1.32860 | -0.00511 | 1.65861 | 2.1631 | 1.998 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · f6ae3f1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 1953.27 | +0.00% | 0.89699 | +0.00000 | 0.90675 | 2.0750 | 0.575 |
| lossy80-256-sierra2_4a | 1925.12 | -1.44% | 0.90917 | +0.01218 | 0.91898 | 2.0746 | 1.720 |
| ff-128-sierra2_4a | 2435.36 | +24.68% | 1.52781 | +0.63082 | 1.55229 | 3.7838 | 0.657 |
| lossy80-128-sierra2_4a | 2340.95 | +19.85% | 1.52900 | +0.63200 | 1.55368 | 3.7838 | 1.699 |
| ff-64-sierra2_4a | 2560.78 | +31.10% | 3.15572 | +2.25873 | 3.19875 | 5.8294 | 0.653 |
| lossy80-64-sierra2_4a | 2380.71 | +21.88% | 3.18595 | +2.28896 | 3.22980 | 5.8292 | 1.493 |
| ff-256-bayer | 279.65 | -85.68% | 1.49505 | +0.59806 | 1.51510 | 0.0000 | 0.360 |
| lossy80-256-bayer | 253.83 | -87.00% | 1.50965 | +0.61266 | 1.53190 | 0.0544 | 0.094 |
| ff-256-none | 162.98 | -91.66% | 3.51146 | +2.61447 | 3.59861 | 0.0000 | 0.149 |
| lossy80-256-none | 130.88 | -93.30% | 3.51051 | +2.61352 | 3.59750 | 0.0000 | 0.056 |
| gifski-90 | 413.35 | -78.84% | 1.19633 | +0.29934 | 1.29438 | 0.6200 | 0.306 |
| gifski-75 | 220.25 | -88.72% | 2.33599 | +1.43900 | 2.77923 | 0.2674 | 0.169 |
| gifski-50 | 140.11 | -92.83% | 8.60883 | +7.71184 | 12.84848 | 0.0414 | 0.159 |
| gifski-100 | 502.46 | -74.28% | 0.63375 | -0.26325 | 0.69874 | 0.6175 | 0.466 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 85f52ee

Compare transparent and opaque rectangle encodings losslessly

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i06 | 1080.92 | -30.72% | 0.62346 | -0.09392 | 0.64766 | 0.9507 | 0.471 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 85f52ee

Compare transparent and opaque rectangle encodings losslessly

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i06 | 1812.49 | -7.30% | 0.86179 | -0.14785 | 0.89431 | 1.8039 | 0.431 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 85f52ee

Compare transparent and opaque rectangle encodings losslessly

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i06 | 76.73 | -58.46% | 0.63923 | -0.26282 | 0.65259 | 0.1013 | 0.306 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · ee36b86

Penalize changes to the displayed canvas in low motion areas and stop error at row edges

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i07 | 983.56 | -36.96% | 0.72781 | +0.01043 | 0.79154 | 0.8043 | 0.484 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · ee36b86

Penalize changes to the displayed canvas in low motion areas and stop error at row edges

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i07 | 1757.17 | -10.13% | 0.90331 | -0.10633 | 0.94977 | 1.5087 | 0.427 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · ee36b86

Penalize changes to the displayed canvas in low motion areas and stop error at row edges

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i07 | 74.91 | -59.44% | 0.64244 | -0.25962 | 0.66244 | 0.0460 | 0.302 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 62308ff

Greedy Oklab RDO on live dictionary edges with exact emitted code cost and byte check

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i08 | 980.94 | -37.12% | 0.73511 | +0.01773 | 0.79932 | 0.8143 | 0.572 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 62308ff

Greedy Oklab RDO on live dictionary edges with exact emitted code cost and byte check

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i08 | 1743.36 | -10.84% | 0.90906 | -0.10058 | 0.95470 | 1.5064 | 0.516 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 62308ff

Greedy Oklab RDO on live dictionary edges with exact emitted code cost and byte check

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i08 | 73.77 | -60.06% | 0.64411 | -0.25794 | 0.66823 | 0.0454 | 0.307 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · b4c0c06

Weight Oklab lightness 1.45 times more to preserve fine luminance detail

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i09 | 1130.71 | -27.53% | 0.71307 | -0.00431 | 0.74495 | 0.8491 | 0.556 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · b4c0c06

Weight Oklab lightness 1.45 times more to preserve fine luminance detail

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i09 | 1861.92 | -4.77% | 0.94323 | -0.06641 | 0.97470 | 1.4760 | 0.493 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · b4c0c06

Weight Oklab lightness 1.45 times more to preserve fine luminance detail

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i09 | 76.17 | -58.76% | 0.49290 | -0.40915 | 0.50604 | 0.0728 | 0.289 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · ddfd3f5

Expose a rate control and tune temporal and LZW costs together for balanced rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i10 | 789.77 | -49.38% | 1.12791 | +0.41053 | 1.26061 | 0.8605 | 0.568 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · ddfd3f5

Expose a rate control and tune temporal and LZW costs together for balanced rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i10 | 1545.72 | -20.95% | 1.12910 | +0.11946 | 1.26398 | 1.4258 | 0.512 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · ddfd3f5

Expose a rate control and tune temporal and LZW costs together for balanced rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i10 | 72.37 | -60.82% | 0.65548 | -0.24657 | 0.68473 | 0.0433 | 0.302 |

### Decision after iteration 10

i06 saves bytes at unchanged output. i07 and i08 extend the lower-rate frontier. i09 improved the smooth gradient but increased size and distortion on the elephant, so the global lightness weight was reverted. i10 (rate 2) reaches 2,407.86 KB / 0.97083 DSSIM ×1000 / 0.77653 flicker. Rate 1 corresponds to i08 at 2,798.07 KB / 0.76276 / 0.78870. These compare with 3,700.09 KB / 0.87636 for FFmpeg, 3,587.15 KB / 0.93026 for lossy80 and 2,610.47 KB / 2.80877 for gifski Q90. These are totals and unweighted clip means on the quick set only.

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 25bde90

Full resolution operating point --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r1 | 7627.90 | -42.02% | 0.95726 | -0.09946 | 1.08414 | 0.7710 | 4.264 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 25bde90

Full resolution operating point --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r1 | 35115.53 | -7.24% | 1.12502 | -0.20870 | 1.21195 | 1.8444 | 7.797 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 25bde90

Full resolution operating point --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r1 | 225.88 | -88.44% | 0.63773 | -0.25926 | 0.67263 | 0.0000 | 2.629 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 25bde90

Full resolution operating point --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r2 | 6704.34 | -49.04% | 1.26693 | +0.21020 | 1.41305 | 0.7830 | 4.237 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 25bde90

Full resolution operating point --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r2 | 33050.52 | -12.69% | 1.24681 | -0.08691 | 1.32864 | 1.6110 | 7.824 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 25bde90

Full resolution operating point --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r2 | 224.96 | -88.48% | 0.65140 | -0.24559 | 0.69799 | 0.0000 | 2.635 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 25bde90

Full resolution operating point --rate 0.45

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r0.45 | 8329.10 | -36.69% | 0.82026 | -0.23646 | 0.87513 | 0.8527 | 4.390 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 25bde90

Full resolution operating point --rate 0.45

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r0.45 | 35704.36 | -5.68% | 1.09448 | -0.23924 | 1.18457 | 2.1275 | 8.473 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 25bde90

Full resolution operating point --rate 0.45

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r0.45 | 226.39 | -88.41% | 0.63063 | -0.26636 | 0.65992 | 0.0000 | 3.496 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 25bde90*

Full resolution operating point --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r4 | 5389.90 | -59.03% | 2.00404 | +0.94732 | 2.20937 | 0.8180 | 5.203 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 25bde90*

Full resolution operating point --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r4 | 30078.57 | -20.55% | 1.58878 | +0.25506 | 1.74896 | 1.4714 | 7.952 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 25bde90*

Full resolution operating point --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| v10-r4 | 223.40 | -88.56% | 0.69554 | -0.20146 | 0.77151 | 0.0000 | 2.655 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 7e525fa

Reduce dither shimmer by testing near-static reuse against the undiffused target

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i11 | 978.38 | -37.29% | 0.74449 | +0.02711 | 0.81505 | 0.8022 | 0.750 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 7e525fa

Reduce dither shimmer by testing near-static reuse against the undiffused target

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i11 | 1735.29 | -11.25% | 0.94405 | -0.06559 | 1.00947 | 1.3102 | 0.711 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 7e525fa

Reduce dither shimmer by testing near-static reuse against the undiffused target

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i11 | 73.30 | -60.32% | 0.64591 | -0.25614 | 0.67216 | 0.0326 | 0.430 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · c0d2bfd

Optimize CLEAR placement by dynamic programming over actual bit counts on a 1024 pixel grid

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i12 | 970.37 | -37.80% | 0.74449 | +0.02711 | 0.81505 | 0.8022 | 0.661 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · c0d2bfd

Optimize CLEAR placement by dynamic programming over actual bit counts on a 1024 pixel grid

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i12 | 1735.29 | -11.25% | 0.94405 | -0.06559 | 1.00947 | 1.3102 | 0.587 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · c0d2bfd

Optimize CLEAR placement by dynamic programming over actual bit counts on a 1024 pixel grid

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i12 | 73.06 | -60.44% | 0.64591 | -0.25614 | 0.67216 | 0.0326 | 0.315 |

### quick · cut.mkv (cf26fd8f54a5) · 320×180, 40 frames · 0c8fc46

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 908.37 | +0.00% | 1.88483 | +0.00000 | 2.38062 | 3.1467 | 0.359 |
| lossy80-256-sierra2_4a | 884.88 | -2.59% | 1.92097 | +0.03614 | 2.40855 | 3.1528 | 0.436 |
| ff-128-sierra2_4a | 759.78 | -16.36% | 4.99140 | +3.10656 | 7.40951 | 4.1081 | 0.330 |
| lossy80-128-sierra2_4a | 734.85 | -19.10% | 5.04961 | +3.16478 | 7.48773 | 4.1127 | 0.411 |
| ff-64-sierra2_4a | 615.21 | -32.27% | 6.50720 | +4.62237 | 7.60963 | 6.2088 | 0.290 |
| lossy80-64-sierra2_4a | 586.30 | -35.46% | 6.51127 | +4.62644 | 7.60963 | 6.2082 | 0.332 |
| ff-256-bayer | 797.99 | -12.15% | 2.57043 | +0.68560 | 2.95664 | 0.9226 | 0.307 |
| lossy80-256-bayer | 779.33 | -14.21% | 2.60585 | +0.72102 | 2.97974 | 0.9333 | 0.457 |
| ff-256-none | 764.99 | -15.78% | 5.23159 | +3.34676 | 8.74519 | 0.9184 | 0.280 |
| lossy80-256-none | 742.95 | -18.21% | 5.25885 | +3.37402 | 8.74367 | 0.9306 | 0.418 |
| gifski-90 | 824.91 | -9.19% | 2.31641 | +0.43158 | 4.14302 | 1.3571 | 0.160 |
| gifski-75 | 582.74 | -35.85% | 3.70028 | +1.81545 | 6.80258 | 1.0983 | 0.123 |
| gifski-50 | 252.37 | -72.22% | 8.30528 | +6.42045 | 15.44312 | 0.8912 | 0.068 |
| gifski-100 | 1012.84 | +11.50% | 1.25500 | -0.62983 | 2.32846 | 1.2181 | 0.198 |

### quick · cut.mkv (cf26fd8f54a5) · 320×180, 40 frames · 0c8fc46

Single global table before scene partitioning

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i12 | 745.81 | -17.90% | 1.40103 | -0.48380 | 1.47490 | 0.6046 | 0.460 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 92460f9

Train shot palettes across hard cuts and accept local tables only after charging their full serialized cost

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i13 | 970.37 | -37.80% | 0.74449 | +0.02711 | 0.81505 | 0.8022 | 0.642 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 92460f9

Train shot palettes across hard cuts and accept local tables only after charging their full serialized cost

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i13 | 1735.29 | -11.25% | 0.94405 | -0.06559 | 1.00947 | 1.3102 | 0.610 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 92460f9

Train shot palettes across hard cuts and accept local tables only after charging their full serialized cost

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i13 | 73.06 | -60.44% | 0.64591 | -0.25614 | 0.67216 | 0.0326 | 0.307 |

### quick · cut.mkv (cf26fd8f54a5) · 320×180, 40 frames · 92460f9

Shot partition and local tables

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i13 | 876.15 | -3.55% | 0.76814 | -1.11669 | 0.95591 | 0.5142 | 0.940 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 5505daa

Sweep palette capacity independently from temporal and dictionary penalties --colors 128

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i14 | 829.68 | -46.82% | 1.07367 | +0.35630 | 1.13467 | 0.8888 | 2.475 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 5505daa

Sweep palette capacity independently from temporal and dictionary penalties --colors 128

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i14 | 1459.41 | -25.36% | 1.70348 | +0.69384 | 1.78230 | 1.5453 | 0.523 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 5505daa

Sweep palette capacity independently from temporal and dictionary penalties --colors 128

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i14 | 64.82 | -64.91% | 1.22825 | +0.32619 | 1.27474 | 0.0557 | 0.252 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 5505daa

Compare a 256-entry palette at a similar total size --rate 2.4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i14b | 733.93 | -52.96% | 1.33742 | +0.62004 | 1.49517 | 0.8449 | 0.909 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 5505daa

Compare a 256-entry palette at a similar total size --rate 2.4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i14b | 1464.68 | -25.09% | 1.30548 | +0.29584 | 1.45685 | 1.2249 | 0.597 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 5505daa

Compare a 256-entry palette at a similar total size --rate 2.4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i14b | 71.33 | -61.38% | 0.66458 | -0.23747 | 0.69920 | 0.0294 | 0.314 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · f372959

Repaint isolated transparent gaps only when the final LZW stream shrinks

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i15 | 970.37 | -37.80% | 0.74449 | +0.02711 | 0.81505 | 0.8022 | 0.685 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · f372959

Repaint isolated transparent gaps only when the final LZW stream shrinks

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i15 | 1733.67 | -11.33% | 0.94405 | -0.06559 | 1.00947 | 1.3102 | 0.643 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · f372959

Repaint isolated transparent gaps only when the final LZW stream shrinks

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i15 | 72.85 | -60.56% | 0.64591 | -0.25614 | 0.67216 | 0.0326 | 0.308 |

### Decision after iteration 15

i11 trades a little DSSIM for lower static-region flicker and rate. i12 saves bytes at identical decoded quality. i13 makes no change to single shots. On the separate hard-cut sample, the new local-palette path trades 17.5% more bytes for 45.2% less DSSIM and less flicker. Rejected i14 since i14b improved all three aggregate measurements. i15 saves another 1.83 KB without a quality change. On the three quick clips it totals 2,776.89 KB with mean DSSIM ×1000 of 0.77815 and flicker 0.71502. FFmpeg default, its lossy80 derivative and gifski Q100 respectively measured 3,700.09 / 0.87636, 3,587.15 / 0.93026 and 3,510.87 / 1.26232.

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 83ba188

Full validation after mask and shot changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i15 | 7571.40 | -42.45% | 0.98287 | -0.07386 | 1.12260 | 0.7405 | 5.588 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 83ba188

Full validation after mask and shot changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i15 | 34853.95 | -7.93% | 1.18220 | -0.15151 | 1.29189 | 1.4091 | 9.458 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 83ba188

Full validation after mask and shot changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i15 | 224.91 | -88.49% | 0.63773 | -0.25926 | 0.67263 | 0.0000 | 2.950 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · d724c12

Test motion limited three frame Oklab filtering for sensor noise

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i16 | 928.06 | -40.51% | 0.81007 | +0.09269 | 0.88054 | 0.7889 | 0.794 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · d724c12

Test motion limited three frame Oklab filtering for sensor noise

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i16 | 1718.05 | -12.13% | 0.96475 | -0.04489 | 1.02866 | 1.2973 | 0.639 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · d724c12

Test motion limited three frame Oklab filtering for sensor noise

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i16 | 72.68 | -60.65% | 0.65030 | -0.25175 | 0.67909 | 0.0328 | 0.319 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · d34a245

Use higher lightness resolution for palettes on smooth shots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i17 | 970.37 | -37.80% | 0.74449 | +0.02711 | 0.81505 | 0.8022 | 0.705 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · d34a245

Use higher lightness resolution for palettes on smooth shots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i17 | 1733.67 | -11.33% | 0.94405 | -0.06559 | 1.00947 | 1.3102 | 0.619 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · d34a245

Use higher lightness resolution for palettes on smooth shots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i17 | 74.37 | -59.73% | 0.61010 | -0.29196 | 0.63148 | 0.0388 | 0.308 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · d34a245

Contrast stronger reuse with sensor filtering --rate 1.16

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i17b | 941.19 | -39.67% | 0.79596 | +0.07859 | 0.86780 | 0.8091 | 0.667 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · d34a245

Contrast stronger reuse with sensor filtering --rate 1.16

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i17b | 1720.25 | -12.02% | 0.96376 | -0.04588 | 1.02288 | 1.2815 | 0.618 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · d34a245

Contrast stronger reuse with sensor filtering --rate 1.16

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i17b | 74.40 | -59.72% | 0.61144 | -0.29062 | 0.63410 | 0.0350 | 0.310 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 3a5ddcd

Double CLEAR search resolution and preserve all previous segment choices

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i18 | 968.50 | -37.92% | 0.74449 | +0.02711 | 0.81505 | 0.8022 | 0.793 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 3a5ddcd

Double CLEAR search resolution and preserve all previous segment choices

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i18 | 1733.39 | -11.35% | 0.94405 | -0.06559 | 1.00947 | 1.3102 | 0.694 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 3a5ddcd

Double CLEAR search resolution and preserve all previous segment choices

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i18 | 74.22 | -59.82% | 0.61010 | -0.29196 | 0.63148 | 0.0388 | 0.310 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 83be179

Allow the CLEAR optimizer to consider the smallest repaint alternative

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i19 | 968.50 | -37.92% | 0.74449 | +0.02711 | 0.81505 | 0.8022 | 0.789 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 83be179

Allow the CLEAR optimizer to consider the smallest repaint alternative

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i19 | 1733.38 | -11.35% | 0.94405 | -0.06559 | 1.00947 | 1.3102 | 0.731 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 83be179

Allow the CLEAR optimizer to consider the smallest repaint alternative

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i19 | 74.13 | -59.87% | 0.61010 | -0.29196 | 0.63148 | 0.0388 | 0.316 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · e2a7b4b

Limit diffusion near moving texture and protect low activity gradients

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20 | 961.43 | -38.38% | 0.76554 | +0.04816 | 0.84115 | 0.7951 | 0.786 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · e2a7b4b

Limit diffusion near moving texture and protect low activity gradients

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20 | 1733.59 | -11.34% | 0.93458 | -0.07506 | 0.98748 | 1.2495 | 0.733 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · e2a7b4b

Limit diffusion near moving texture and protect low activity gradients

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20 | 73.71 | -60.09% | 0.61107 | -0.29099 | 0.63535 | 0.0367 | 0.313 |

### Decision after iteration 20

Rejected temporal filtering (i16) to avoid attenuating motion detail for a marginal return relative to changing the rate parameter (i17b). Kept the lightness bias only on smooth material (i17). i18 and i19 preserve all three quality measurements while lowering total size. i20 trades 0.00418 mean DSSIM ×1000 for lower flicker and another 7.29 KB saved. The quick set now totals 2,768.72 KB at 0.77039 and flicker 0.69378, versus FFmpeg at 3,700.09 / 0.87636, lossy80 at 3,587.15 / 0.93026, gifski Q100 at 3,510.87 / 1.26232 and Q90 at 2,610.47 / 2.80877.

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · ae295ce

Release sweep --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r1 | 7466.32 | -43.24% | 1.01480 | -0.04192 | 1.16103 | 0.7221 | 6.392 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · ae295ce

Release sweep --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r1 | 34745.74 | -8.22% | 1.18056 | -0.15315 | 1.28518 | 1.3540 | 12.058 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · ae295ce

Release sweep --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r1 | 224.08 | -88.53% | 0.55494 | -0.34206 | 0.58518 | 0.0000 | 2.656 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · ae295ce

Release sweep --rate 0.45

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r0.45 | 8145.44 | -38.08% | 0.85741 | -0.19931 | 0.92630 | 0.8017 | 6.549 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · ae295ce

Release sweep --rate 0.45

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r0.45 | 35259.34 | -6.86% | 1.13964 | -0.19407 | 1.24560 | 1.4626 | 12.633 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · ae295ce

Release sweep --rate 0.45

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r0.45 | 224.74 | -88.49% | 0.54762 | -0.34938 | 0.57228 | 0.0000 | 2.898 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · ae295ce*

Release sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r2 | 6454.46 | -50.94% | 1.37499 | +0.31826 | 1.53308 | 0.7378 | 7.008 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · ae295ce*

Release sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r2 | 32750.99 | -13.49% | 1.32761 | -0.00610 | 1.43437 | 1.2427 | 12.447 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · ae295ce*

Release sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r2 | 223.11 | -88.58% | 0.57398 | -0.32301 | 0.62147 | 0.0000 | 2.833 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 9d21820

Release sweep --rate 3

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r3 | 5699.46 | -56.68% | 1.78683 | +0.73011 | 1.95760 | 0.7557 | 6.455 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 9d21820

Release sweep --rate 3

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r3 | 31063.20 | -17.94% | 1.50467 | +0.17095 | 1.67940 | 1.1768 | 11.157 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 9d21820

Release sweep --rate 3

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r3 | 222.52 | -88.61% | 0.59340 | -0.30359 | 0.65398 | 0.0000 | 2.769 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 36c8212

Release sweep --rate 5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r5 | 4771.35 | -63.73% | 2.67874 | +1.62201 | 3.03401 | 0.7789 | 6.340 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 36c8212

Release sweep --rate 5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r5 | 28929.30 | -23.58% | 1.85074 | +0.51702 | 2.04158 | 1.1209 | 11.140 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 36c8212

Release sweep --rate 5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r5 | 220.73 | -88.70% | 0.64182 | -0.25517 | 0.74008 | 0.0000 | 2.734 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 36c8212

Release sweep --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r8 | 3757.08 | -71.44% | 4.46932 | +3.41260 | 4.93328 | 0.7479 | 6.264 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 36c8212

Release sweep --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r8 | 26813.31 | -29.17% | 2.37706 | +1.04334 | 2.66425 | 1.0676 | 11.387 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 36c8212

Release sweep --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| release-r8 | 219.16 | -88.78% | 0.70787 | -0.18912 | 0.85673 | 0.0000 | 2.753 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 0f2d0cb

Verify unchanged scores after metric iteration cleanup

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| verify | 961.43 | -38.38% | 0.76554 | +0.04816 | 0.84115 | 0.7951 | 0.742 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 0f2d0cb

Verify unchanged scores after metric iteration cleanup

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| verify | 1733.59 | -11.34% | 0.93458 | -0.07506 | 0.98748 | 1.2495 | 0.737 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 0f2d0cb

Verify unchanged scores after metric iteration cleanup

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| verify | 73.71 | -60.09% | 0.61107 | -0.29099 | 0.63535 | 0.0367 | 0.320 |

### quick · cut.mkv (cf26fd8f54a5) · 320×180, 40 frames · 0f2d0cb

Confirm local palette path on release build

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| verify | 874.05 | -3.78% | 0.73722 | -1.14761 | 0.94140 | 0.5007 | 1.153 |

### quick · aerial.mkv (144ff4960e0b) · 320×180, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 1043.93 | +0.00% | 1.06271 | +0.00000 | 1.59099 | 2.7370 | 0.377 |
| lossy80-256-sierra2_4a | 866.90 | -16.96% | 2.90775 | +1.84504 | 8.28573 | 3.2100 | 0.641 |
| ff-128-sierra2_4a | 874.78 | -16.20% | 2.09625 | +1.03354 | 3.14515 | 3.3674 | 0.340 |
| lossy80-128-sierra2_4a | 734.75 | -29.62% | 4.03335 | +2.97064 | 9.69596 | 3.6820 | 0.597 |
| ff-64-sierra2_4a | 719.25 | -31.10% | 3.52667 | +2.46396 | 5.17251 | 3.6869 | 0.322 |
| lossy80-64-sierra2_4a | 600.81 | -42.45% | 5.43185 | +4.36914 | 10.99404 | 4.0565 | 0.520 |
| ff-256-bayer | 971.18 | -6.97% | 1.71329 | +0.65058 | 2.61271 | 1.3736 | 0.217 |
| lossy80-256-bayer | 797.52 | -23.60% | 3.22144 | +2.15874 | 8.40368 | 2.0637 | 1.073 |
| ff-256-none | 834.36 | -20.08% | 0.98022 | -0.08249 | 1.56172 | 1.3563 | 0.307 |
| lossy80-256-none | 704.73 | -32.49% | 2.73834 | +1.67563 | 8.41091 | 1.9183 | 0.728 |
| gifski-90 | 665.13 | -36.29% | 2.27402 | +1.21131 | 3.25737 | 1.7377 | 0.462 |
| gifski-75 | 433.70 | -58.46% | 5.45198 | +4.38927 | 10.38379 | 1.7080 | 0.316 |
| gifski-50 | 156.49 | -85.01% | 21.68362 | +20.62091 | 66.14770 | 1.9352 | 0.156 |
| gifski-100 | 1011.83 | -3.08% | 0.74621 | -0.31650 | 1.25977 | 1.4985 | 0.424 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 1016.49 | +0.00% | 0.66948 | +0.00000 | 1.49652 | 1.8298 | 0.233 |
| lossy80-256-sierra2_4a | 829.88 | -18.36% | 1.01033 | +0.34086 | 1.49580 | 2.1086 | 0.745 |
| ff-128-sierra2_4a | 898.23 | -11.63% | 1.56217 | +0.89269 | 2.85938 | 2.5597 | 0.203 |
| lossy80-128-sierra2_4a | 740.61 | -27.14% | 1.84293 | +1.17346 | 2.85437 | 2.7109 | 0.644 |
| ff-64-sierra2_4a | 799.00 | -21.40% | 3.22704 | +2.55757 | 7.19107 | 3.4002 | 0.241 |
| lossy80-64-sierra2_4a | 650.05 | -36.05% | 3.43428 | +2.76480 | 7.19065 | 3.5156 | 0.531 |
| ff-256-bayer | 1090.53 | +7.28% | 1.41600 | +0.74652 | 1.53264 | 1.1745 | 0.113 |
| lossy80-256-bayer | 967.48 | -4.82% | 1.72332 | +1.05384 | 2.09673 | 1.4009 | 1.299 |
| ff-256-none | 795.71 | -21.72% | 0.75385 | +0.08437 | 1.44697 | 1.0894 | 0.132 |
| lossy80-256-none | 642.19 | -36.82% | 1.08993 | +0.42046 | 1.44916 | 1.4955 | 0.761 |
| gifski-90 | 533.97 | -47.47% | 3.58897 | +2.91949 | 5.02624 | 1.7098 | 0.425 |
| gifski-75 | 372.38 | -63.37% | 9.91510 | +9.24562 | 15.14580 | 1.8025 | 0.283 |
| gifski-50 | 112.82 | -88.90% | 25.60500 | +24.93553 | 42.12477 | 1.7205 | 0.142 |
| gifski-100 | 1012.25 | -0.42% | 0.66001 | -0.00947 | 0.93421 | 1.1465 | 0.374 |

### quick · flight.mkv (9245ce00569b) · 270×480, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 2737.59 | +0.00% | 0.51961 | +0.00000 | 0.54313 | 1.6839 | 0.325 |
| lossy80-256-sierra2_4a | 2119.94 | -22.56% | 1.83749 | +1.31789 | 2.02573 | 2.7628 | 2.008 |
| ff-128-sierra2_4a | 2170.48 | -20.72% | 0.98606 | +0.46645 | 1.01668 | 2.3358 | 0.340 |
| lossy80-128-sierra2_4a | 1760.51 | -35.69% | 2.27883 | +1.75922 | 2.53004 | 3.2566 | 2.229 |
| ff-64-sierra2_4a | 1774.98 | -35.16% | 2.34175 | +1.82214 | 2.60770 | 3.9934 | 0.630 |
| lossy80-64-sierra2_4a | 1470.86 | -46.27% | 3.37242 | +2.85281 | 3.51941 | 4.6244 | 1.856 |
| ff-256-bayer | 2949.17 | +7.73% | 1.31480 | +0.79520 | 1.32866 | 1.0725 | 0.145 |
| lossy80-256-bayer | 2514.92 | -8.13% | 2.65285 | +2.13324 | 2.85669 | 2.3918 | 2.641 |
| ff-256-none | 2499.11 | -8.71% | 0.39693 | -0.12267 | 0.41156 | 1.0408 | 0.112 |
| lossy80-256-none | 1937.78 | -29.22% | 1.69131 | +1.17170 | 1.86172 | 2.3603 | 2.163 |
| gifski-90 | 1207.33 | -55.90% | 3.87417 | +3.35456 | 4.72114 | 1.6820 | 0.464 |
| gifski-75 | 728.91 | -73.37% | 8.83784 | +8.31824 | 11.09387 | 1.6209 | 0.317 |
| gifski-50 | 259.36 | -90.53% | 22.66887 | +22.14926 | 28.52052 | 1.5503 | 0.201 |
| gifski-100 | 2259.13 | -17.48% | 1.12100 | +0.60139 | 1.43903 | 1.3119 | 0.457 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 993.07 | +0.00% | 0.38056 | +0.00000 | 0.48668 | 1.7621 | 0.194 |
| lossy80-256-sierra2_4a | 931.44 | -6.21% | 0.42761 | +0.04705 | 0.53242 | 1.7818 | 0.843 |
| ff-128-sierra2_4a | 860.50 | -13.35% | 0.83624 | +0.45568 | 1.21796 | 2.6667 | 0.206 |
| lossy80-128-sierra2_4a | 816.21 | -17.81% | 0.84540 | +0.46484 | 1.22640 | 2.6640 | 0.687 |
| ff-64-sierra2_4a | 749.84 | -24.49% | 1.77329 | +1.39273 | 2.31851 | 3.9735 | 0.255 |
| lossy80-64-sierra2_4a | 712.51 | -28.25% | 1.77329 | +1.39273 | 2.31851 | 3.9735 | 0.469 |
| ff-256-bayer | 950.26 | -4.31% | 1.24431 | +0.86375 | 1.30492 | 1.0518 | 0.121 |
| lossy80-256-bayer | 925.14 | -6.84% | 1.27940 | +0.89884 | 1.35164 | 1.0769 | 1.378 |
| ff-256-none | 791.67 | -20.28% | 0.43312 | +0.05256 | 0.52199 | 0.9789 | 0.159 |
| lossy80-256-none | 728.51 | -26.64% | 0.48749 | +0.10692 | 0.58309 | 1.0226 | 0.997 |
| gifski-90 | 504.19 | -49.23% | 2.66981 | +2.28925 | 3.00179 | 1.5684 | 0.362 |
| gifski-75 | 285.66 | -71.23% | 6.88586 | +6.50530 | 7.99282 | 1.4859 | 0.216 |
| gifski-50 | 81.77 | -91.77% | 16.34125 | +15.96069 | 19.86331 | 1.3654 | 0.119 |
| gifski-100 | 840.59 | -15.35% | 0.56971 | +0.18915 | 0.65699 | 1.0601 | 0.371 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 1231.21 | +0.00% | 0.32743 | +0.00000 | 0.47678 | 1.7049 | 0.167 |
| lossy80-256-sierra2_4a | 1100.09 | -10.65% | 0.33730 | +0.00987 | 0.48782 | 1.7125 | 0.944 |
| ff-128-sierra2_4a | 1054.94 | -14.32% | 0.63625 | +0.30881 | 1.00354 | 2.4524 | 0.244 |
| lossy80-128-sierra2_4a | 952.36 | -22.65% | 0.64089 | +0.31346 | 1.00924 | 2.4539 | 0.931 |
| ff-64-sierra2_4a | 860.06 | -30.15% | 1.18635 | +0.85892 | 1.75485 | 3.3927 | 0.217 |
| lossy80-64-sierra2_4a | 759.67 | -38.30% | 1.18882 | +0.86139 | 1.75800 | 3.3927 | 0.611 |
| ff-256-bayer | 1353.15 | +9.90% | 1.00571 | +0.67828 | 1.04563 | 1.3193 | 0.092 |
| lossy80-256-bayer | 1294.43 | +5.13% | 1.01531 | +0.68788 | 1.05387 | 1.3281 | 1.120 |
| ff-256-none | 1057.08 | -14.14% | 0.35174 | +0.02431 | 0.45244 | 1.2406 | 0.088 |
| lossy80-256-none | 929.46 | -24.51% | 0.36251 | +0.03508 | 0.46391 | 1.2541 | 0.902 |
| gifski-90 | 432.33 | -64.89% | 4.12009 | +3.79266 | 5.00060 | 1.6352 | 0.263 |
| gifski-75 | 245.09 | -80.09% | 8.90159 | +8.57416 | 12.08920 | 1.5907 | 0.173 |
| gifski-50 | 63.60 | -94.83% | 20.04691 | +19.71948 | 29.38514 | 1.5310 | 0.134 |
| gifski-100 | 913.40 | -25.81% | 1.24073 | +0.91329 | 1.73092 | 1.2849 | 0.289 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 4154.85 | +0.00% | 1.81479 | +0.00000 | 3.17932 | 5.8963 | 0.954 |
| lossy80-256-sierra2_4a | 3743.27 | -9.91% | 2.32317 | +0.50838 | 3.51562 | 6.3341 | 2.251 |
| ff-128-sierra2_4a | 3637.59 | -12.45% | 3.51609 | +1.70129 | 5.17681 | 6.8507 | 0.989 |
| lossy80-128-sierra2_4a | 3239.92 | -22.02% | 3.94010 | +2.12530 | 5.43170 | 7.2258 | 2.160 |
| ff-64-sierra2_4a | 3063.64 | -26.26% | 6.37243 | +4.55763 | 9.82044 | 7.1069 | 0.876 |
| lossy80-64-sierra2_4a | 2689.08 | -35.28% | 6.65212 | +4.83733 | 9.83748 | 7.4410 | 1.735 |
| ff-256-bayer | 3950.36 | -4.92% | 2.75411 | +0.93931 | 3.77132 | 1.8939 | 0.443 |
| lossy80-256-bayer | 3556.22 | -14.41% | 3.19981 | +1.38501 | 3.83685 | 3.1391 | 1.942 |
| ff-256-none | 3646.29 | -12.24% | 2.44455 | +0.62976 | 3.50629 | 1.8659 | 0.374 |
| lossy80-256-none | 3276.09 | -21.15% | 2.98616 | +1.17136 | 3.70880 | 2.8804 | 1.689 |
| gifski-90 | 3374.87 | -18.77% | 2.61285 | +0.79806 | 3.49285 | 2.0744 | 0.891 |
| gifski-75 | 2860.15 | -31.16% | 5.95405 | +4.13926 | 8.41610 | 2.1372 | 0.949 |
| gifski-50 | 1750.62 | -57.87% | 16.20161 | +14.38682 | 22.32954 | 2.6745 | 0.480 |
| gifski-100 | 4075.01 | -1.92% | 1.12086 | -0.69394 | 1.45993 | 1.8971 | 0.801 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 68.01 | +0.00% | 0.05744 | +0.00000 | 0.09385 | 0.2303 | 0.085 |
| lossy80-256-sierra2_4a | 64.80 | -4.73% | 0.05808 | +0.00064 | 0.09523 | 0.2306 | 0.089 |
| ff-128-sierra2_4a | 72.27 | +6.26% | 0.14129 | +0.08385 | 0.21585 | 0.4156 | 0.082 |
| lossy80-128-sierra2_4a | 65.33 | -3.94% | 0.14189 | +0.08444 | 0.21664 | 0.4159 | 0.076 |
| ff-64-sierra2_4a | 66.55 | -2.15% | 0.29227 | +0.23482 | 0.47887 | 0.5124 | 0.080 |
| lossy80-64-sierra2_4a | 57.12 | -16.02% | 0.29224 | +0.23480 | 0.47887 | 0.5125 | 0.068 |
| ff-256-bayer | 70.53 | +3.71% | 0.83240 | +0.77495 | 0.91193 | 0.1652 | 0.083 |
| lossy80-256-bayer | 67.33 | -1.00% | 0.83808 | +0.78063 | 0.91734 | 0.1660 | 0.101 |
| ff-256-none | 48.56 | -28.60% | 0.05554 | -0.00191 | 0.08258 | 0.1350 | 0.058 |
| lossy80-256-none | 46.81 | -31.18% | 0.05630 | -0.00114 | 0.08290 | 0.1353 | 0.065 |
| gifski-90 | 57.57 | -15.35% | 0.21364 | +0.15620 | 0.25156 | 0.1859 | 0.090 |
| gifski-75 | 45.05 | -33.76% | 0.35476 | +0.29731 | 0.47706 | 0.2303 | 0.061 |
| gifski-50 | 13.69 | -79.88% | 0.90744 | +0.84999 | 1.54605 | 0.1209 | 0.076 |
| gifski-100 | 94.15 | +38.43% | 0.02605 | -0.03140 | 0.04253 | 0.1501 | 0.080 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

Unmodified encoder, extended development set

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20ref | 860.30 | -15.37% | 0.62485 | -0.04463 | 0.89564 | 1.1529 | 2.139 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

Unmodified encoder, extended development set

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20ref | 961.43 | -38.38% | 0.76554 | +0.04816 | 0.84115 | 0.7951 | 0.960 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

Unmodified encoder, extended development set

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20ref | 1733.59 | -11.34% | 0.93458 | -0.07506 | 0.98748 | 1.2495 | 0.967 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

Unmodified encoder, extended development set

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20ref | 73.71 | -60.09% | 0.61107 | -0.29099 | 0.63535 | 0.0367 | 0.484 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

Unmodified encoder, extended development set

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20ref | 548.30 | -44.79% | 0.80777 | +0.42721 | 0.98556 | 0.8979 | 0.905 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

Unmodified encoder, extended development set

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20ref | 678.99 | -44.85% | 0.89129 | +0.56385 | 1.18987 | 1.3908 | 0.960 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

Unmodified encoder, extended development set

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20ref | 3637.81 | -12.44% | 1.27222 | -0.54258 | 1.69788 | 1.7627 | 2.407 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 939e594

Concurrent run, up to 4 clips at once.

Unmodified encoder, extended development set

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i20ref | 32.66 | -51.98% | 0.05511 | -0.00234 | 0.14592 | 0.1214 | 0.259 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 9987f70

Concurrent run, up to 4 clips at once.

Skip nearest search when nonnegative error guarantees canvas reuse

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i21 | 860.30 | -15.37% | 0.62485 | -0.04463 | 0.89564 | 1.1529 | 1.972 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 9987f70

Concurrent run, up to 4 clips at once.

Skip nearest search when nonnegative error guarantees canvas reuse

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i21 | 961.43 | -38.38% | 0.76554 | +0.04816 | 0.84115 | 0.7951 | 0.784 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 9987f70

Concurrent run, up to 4 clips at once.

Skip nearest search when nonnegative error guarantees canvas reuse

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i21 | 1733.59 | -11.34% | 0.93458 | -0.07506 | 0.98748 | 1.2495 | 0.922 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 9987f70

Concurrent run, up to 4 clips at once.

Skip nearest search when nonnegative error guarantees canvas reuse

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i21 | 73.71 | -60.09% | 0.61107 | -0.29099 | 0.63535 | 0.0367 | 0.260 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 9987f70

Concurrent run, up to 4 clips at once.

Skip nearest search when nonnegative error guarantees canvas reuse

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i21 | 548.30 | -44.79% | 0.80777 | +0.42721 | 0.98556 | 0.8979 | 0.715 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 9987f70

Concurrent run, up to 4 clips at once.

Skip nearest search when nonnegative error guarantees canvas reuse

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i21 | 678.99 | -44.85% | 0.89129 | +0.56385 | 1.18987 | 1.3908 | 0.854 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 9987f70

Concurrent run, up to 4 clips at once.

Skip nearest search when nonnegative error guarantees canvas reuse

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i21 | 3637.81 | -12.44% | 1.27222 | -0.54258 | 1.69788 | 1.7627 | 2.537 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 9987f70

Concurrent run, up to 4 clips at once.

Skip nearest search when nonnegative error guarantees canvas reuse

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i21 | 32.66 | -51.98% | 0.05511 | -0.00234 | 0.14592 | 0.1214 | 0.166 |

### quick · terminal.mkv (be9b7b602eef) · 320×180, 40 frames · 02a8042

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 94.50 | +0.00% | 0.01578 | +0.00000 | 0.01696 | 0.0414 | 0.071 |
| lossy80-256-sierra2_4a | 44.04 | -53.40% | 0.57675 | +0.56097 | 0.76065 | 0.3386 | 0.032 |
| ff-128-sierra2_4a | 83.16 | -12.00% | 0.01992 | +0.00414 | 0.02194 | 0.0439 | 0.069 |
| lossy80-128-sierra2_4a | 36.02 | -61.88% | 0.60014 | +0.58436 | 0.75029 | 0.2974 | 0.033 |
| ff-64-sierra2_4a | 66.81 | -29.30% | 0.03325 | +0.01747 | 0.03669 | 0.0513 | 0.068 |
| lossy80-64-sierra2_4a | 29.81 | -68.46% | 0.69828 | +0.68250 | 0.84169 | 0.3125 | 0.031 |
| ff-256-bayer | 100.18 | +6.01% | 0.62566 | +0.60988 | 0.67160 | 0.0416 | 0.042 |
| lossy80-256-bayer | 50.76 | -46.28% | 1.20388 | +1.18810 | 1.35117 | 0.2358 | 0.035 |
| ff-256-none | 94.27 | -0.24% | 0.01580 | +0.00002 | 0.01717 | 0.0397 | 0.040 |
| lossy80-256-none | 43.84 | -53.61% | 0.58045 | +0.56467 | 0.69656 | 0.3408 | 0.033 |
| gifski-90 | 65.92 | -30.24% | 0.40638 | +0.39060 | 0.48419 | 0.3191 | 0.046 |
| gifski-75 | 49.24 | -47.89% | 0.97726 | +0.96148 | 1.16896 | 0.3892 | 0.048 |
| gifski-50 | 22.17 | -76.54% | 3.05737 | +3.04159 | 3.83544 | 0.3946 | 0.044 |
| gifski-100 | 101.04 | +6.93% | 0.01835 | +0.00257 | 0.02690 | 0.0863 | 0.047 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 02a8042

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 495.65 | +0.00% | 0.01441 | +0.00000 | 0.02002 | 0.0220 | 0.412 |
| lossy80-256-sierra2_4a | 247.50 | -50.07% | 0.23621 | +0.22181 | 0.37499 | 0.2661 | 0.151 |
| ff-128-sierra2_4a | 451.27 | -8.95% | 0.01998 | +0.00558 | 0.02778 | 0.0239 | 0.411 |
| lossy80-128-sierra2_4a | 214.52 | -56.72% | 0.26891 | +0.25451 | 0.39779 | 0.2640 | 0.169 |
| ff-64-sierra2_4a | 363.55 | -26.65% | 0.03021 | +0.01581 | 0.04346 | 0.0266 | 0.417 |
| lossy80-64-sierra2_4a | 178.69 | -63.95% | 0.28146 | +0.26705 | 0.45123 | 0.2849 | 0.246 |
| ff-256-bayer | 510.27 | +2.95% | 0.54402 | +0.52961 | 0.69231 | 0.0222 | 0.202 |
| lossy80-256-bayer | 273.81 | -44.76% | 0.96611 | +0.95170 | 1.03131 | 0.3471 | 0.196 |
| ff-256-none | 493.70 | -0.39% | 0.01466 | +0.00025 | 0.02068 | 0.0206 | 0.176 |
| lossy80-256-none | 246.22 | -50.32% | 0.25742 | +0.24301 | 0.39184 | 0.2594 | 0.188 |
| gifski-90 | 433.77 | -12.49% | 0.21267 | +0.19826 | 0.23661 | 0.2779 | 0.236 |
| gifski-75 | 347.81 | -29.83% | 0.58405 | +0.56965 | 0.67442 | 0.3812 | 0.269 |
| gifski-50 | 134.15 | -72.93% | 1.30526 | +1.29086 | 2.04308 | 0.2689 | 0.278 |
| gifski-100 | 734.30 | +48.15% | 0.01697 | +0.00257 | 0.02009 | 0.1085 | 0.241 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · afcfcf1

Concurrent run, up to 4 clips at once.

Directly index literal pairs and reuse an epoch tagged dictionary across CLEAR searches

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i22 | 860.30 | -15.37% | 0.62485 | -0.04463 | 0.89564 | 1.1529 | 1.970 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · afcfcf1

Concurrent run, up to 4 clips at once.

Directly index literal pairs and reuse an epoch tagged dictionary across CLEAR searches

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i22 | 961.43 | -38.38% | 0.76554 | +0.04816 | 0.84115 | 0.7951 | 0.755 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · afcfcf1

Concurrent run, up to 4 clips at once.

Directly index literal pairs and reuse an epoch tagged dictionary across CLEAR searches

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i22 | 1733.59 | -11.34% | 0.93458 | -0.07506 | 0.98748 | 1.2495 | 0.967 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · afcfcf1

Concurrent run, up to 4 clips at once.

Directly index literal pairs and reuse an epoch tagged dictionary across CLEAR searches

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i22 | 73.71 | -60.09% | 0.61107 | -0.29099 | 0.63535 | 0.0367 | 0.217 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · afcfcf1

Concurrent run, up to 4 clips at once.

Directly index literal pairs and reuse an epoch tagged dictionary across CLEAR searches

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i22 | 548.30 | -44.79% | 0.80777 | +0.42721 | 0.98556 | 0.8979 | 0.678 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · afcfcf1

Concurrent run, up to 4 clips at once.

Directly index literal pairs and reuse an epoch tagged dictionary across CLEAR searches

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i22 | 678.99 | -44.85% | 0.89129 | +0.56385 | 1.18987 | 1.3908 | 0.783 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · afcfcf1

Concurrent run, up to 4 clips at once.

Directly index literal pairs and reuse an epoch tagged dictionary across CLEAR searches

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i22 | 3637.81 | -12.44% | 1.27222 | -0.54258 | 1.69788 | 1.7627 | 2.177 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · afcfcf1

Concurrent run, up to 4 clips at once.

Directly index literal pairs and reuse an epoch tagged dictionary across CLEAR searches

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i22 | 32.66 | -51.98% | 0.05511 | -0.00234 | 0.14592 | 0.1214 | 0.121 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 17754.96 | +0.00% | 1.69006 | +0.00000 | 2.74328 | 3.7106 | 4.967 |
| lossy80-256-sierra2_4a | 14922.74 | -15.95% | 3.07286 | +1.38280 | 8.37515 | 3.9657 | 14.127 |
| ff-128-sierra2_4a | 15178.69 | -14.51% | 2.80122 | +1.11116 | 4.36149 | 4.3233 | 4.245 |
| lossy80-128-sierra2_4a | 12830.73 | -27.73% | 4.21648 | +2.52641 | 9.90738 | 4.5659 | 14.470 |
| ff-64-sierra2_4a | 12484.17 | -29.69% | 4.53572 | +2.84566 | 6.51352 | 5.1779 | 4.008 |
| lossy80-64-sierra2_4a | 10590.53 | -40.35% | 5.80137 | +4.11131 | 11.26542 | 5.3663 | 10.474 |
| ff-256-bayer | 15766.83 | -11.20% | 2.08592 | +0.39586 | 2.78095 | 1.4286 | 0.961 |
| lossy80-256-bayer | 13387.66 | -24.60% | 3.37213 | +1.68206 | 8.28683 | 2.0470 | 13.795 |
| ff-256-none | 12438.52 | -29.94% | 1.85265 | +0.16259 | 2.92062 | 1.4147 | 0.745 |
| lossy80-256-none | 10812.77 | -39.10% | 3.16749 | +1.47743 | 9.71169 | 1.9474 | 11.392 |
| gifski-90 | 9892.31 | -44.28% | 3.35445 | +1.66439 | 5.32529 | 1.9996 | 2.518 |
| gifski-75 | 6428.10 | -63.80% | 8.05997 | +6.36991 | 12.95345 | 2.1578 | 1.666 |
| gifski-50 | 2569.00 | -85.53% | 27.86964 | +26.17958 | 59.13169 | 2.3231 | 0.615 |
| gifski-100 | 15924.69 | -10.31% | 1.08774 | -0.60233 | 1.85899 | 1.7764 | 2.467 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 3806.89 | +0.00% | 1.29146 | +0.00000 | 2.02405 | 1.9575 | 1.138 |
| lossy80-256-sierra2_4a | 2907.64 | -23.62% | 1.62930 | +0.33784 | 2.98007 | 2.2008 | 3.885 |
| ff-128-sierra2_4a | 3579.51 | -5.97% | 2.88610 | +1.59464 | 5.31172 | 2.7329 | 1.106 |
| lossy80-128-sierra2_4a | 2729.85 | -28.29% | 3.15799 | +1.86653 | 6.23055 | 2.8974 | 3.116 |
| ff-64-sierra2_4a | 3281.41 | -13.80% | 5.15349 | +3.86203 | 8.80969 | 4.3128 | 1.276 |
| lossy80-64-sierra2_4a | 2487.45 | -34.66% | 5.31742 | +4.02596 | 9.37401 | 4.3732 | 2.232 |
| ff-256-bayer | 3930.38 | +3.24% | 1.53763 | +0.24617 | 2.07011 | 1.0335 | 0.231 |
| lossy80-256-bayer | 3257.13 | -14.44% | 1.88812 | +0.59667 | 3.39294 | 1.2364 | 3.632 |
| ff-256-none | 2218.54 | -41.72% | 1.38100 | +0.08954 | 2.64950 | 0.9589 | 0.237 |
| lossy80-256-none | 1719.29 | -54.84% | 1.68342 | +0.39196 | 2.65411 | 1.2596 | 2.448 |
| gifski-90 | 1801.29 | -52.68% | 3.22067 | +1.92921 | 5.64550 | 1.3335 | 0.726 |
| gifski-75 | 1181.44 | -68.97% | 8.29513 | +7.00367 | 16.51097 | 1.7676 | 0.581 |
| gifski-50 | 358.04 | -90.59% | 23.29495 | +22.00349 | 42.05697 | 2.4190 | 0.217 |
| gifski-100 | 3725.32 | -2.14% | 0.60090 | -0.69056 | 1.01366 | 0.9110 | 0.644 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 6860.41 | +0.00% | 0.50812 | +0.00000 | 0.55140 | 1.6988 | 0.954 |
| lossy80-256-sierra2_4a | 5360.62 | -21.86% | 1.95379 | +1.44567 | 2.16474 | 2.7659 | 6.195 |
| ff-128-sierra2_4a | 5479.07 | -20.13% | 1.01889 | +0.51077 | 1.11261 | 2.6330 | 0.983 |
| lossy80-128-sierra2_4a | 4468.00 | -34.87% | 2.51669 | +2.00857 | 2.77017 | 3.5378 | 4.821 |
| ff-64-sierra2_4a | 4364.65 | -36.38% | 1.97959 | +1.47147 | 2.30945 | 3.2376 | 1.358 |
| lossy80-64-sierra2_4a | 3669.88 | -46.51% | 3.18458 | +2.67646 | 3.32819 | 4.0219 | 3.662 |
| ff-256-bayer | 7222.37 | +5.28% | 1.29799 | +0.78987 | 1.32432 | 1.0298 | 0.265 |
| lossy80-256-bayer | 6111.78 | -10.91% | 2.81834 | +2.31022 | 3.06213 | 2.1992 | 6.095 |
| ff-256-none | 6201.22 | -9.61% | 0.38798 | -0.12014 | 0.41714 | 0.9925 | 0.222 |
| lossy80-256-none | 4820.60 | -29.73% | 1.85711 | +1.34899 | 2.10066 | 2.3588 | 5.232 |
| gifski-90 | 2873.33 | -58.12% | 3.95906 | +3.45094 | 4.60928 | 1.5115 | 1.058 |
| gifski-75 | 1736.49 | -74.69% | 9.56001 | +9.05189 | 11.52089 | 1.4422 | 0.940 |
| gifski-50 | 627.71 | -90.85% | 25.70613 | +25.19801 | 31.06806 | 1.3736 | 0.397 |
| gifski-100 | 5547.61 | -19.14% | 1.14465 | +0.63653 | 1.43903 | 1.2236 | 1.098 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 5294.47 | +0.00% | 0.62575 | +0.00000 | 0.89425 | 2.1508 | 1.266 |
| lossy80-256-sierra2_4a | 4735.14 | -10.56% | 0.70919 | +0.08343 | 1.09262 | 2.1710 | 5.847 |
| ff-128-sierra2_4a | 4858.38 | -8.24% | 1.14270 | +0.51695 | 1.65002 | 3.1196 | 1.311 |
| lossy80-128-sierra2_4a | 4442.03 | -16.10% | 1.17877 | +0.55302 | 1.74208 | 3.1242 | 4.471 |
| ff-64-sierra2_4a | 4447.24 | -16.00% | 2.37069 | +1.74493 | 3.12242 | 4.7569 | 1.398 |
| lossy80-64-sierra2_4a | 4002.80 | -24.40% | 2.38163 | +1.75587 | 3.14445 | 4.7580 | 3.096 |
| ff-256-bayer | 4939.22 | -6.71% | 1.28421 | +0.65846 | 1.45932 | 0.9536 | 0.329 |
| lossy80-256-bayer | 4698.52 | -11.26% | 1.34333 | +0.71758 | 1.60274 | 0.9917 | 6.021 |
| ff-256-none | 3603.87 | -31.93% | 0.70900 | +0.08325 | 0.87656 | 0.8985 | 0.242 |
| lossy80-256-none | 3153.61 | -40.44% | 0.79651 | +0.17076 | 1.07171 | 0.9571 | 4.556 |
| gifski-90 | 2497.26 | -52.83% | 3.03283 | +2.40707 | 3.41352 | 1.6414 | 1.130 |
| gifski-75 | 1390.10 | -73.74% | 7.85298 | +7.22723 | 9.26415 | 1.7007 | 0.842 |
| gifski-50 | 430.04 | -91.88% | 22.40747 | +21.78171 | 27.99788 | 1.7786 | 0.366 |
| gifski-100 | 4535.36 | -14.34% | 0.66784 | +0.04209 | 0.77713 | 1.0809 | 1.342 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 8688.85 | +0.00% | 1.28571 | +0.00000 | 2.50040 | 3.2418 | 1.624 |
| lossy80-256-sierra2_4a | 7430.26 | -14.49% | 1.31299 | +0.02728 | 2.50000 | 3.2567 | 9.738 |
| ff-128-sierra2_4a | 7779.18 | -10.47% | 2.46944 | +1.18373 | 5.85516 | 4.5000 | 2.202 |
| lossy80-128-sierra2_4a | 6434.35 | -25.95% | 2.48188 | +1.19617 | 5.85508 | 4.5035 | 6.426 |
| ff-64-sierra2_4a | 7037.24 | -19.01% | 4.48496 | +3.19926 | 13.87166 | 6.1330 | 2.228 |
| lossy80-64-sierra2_4a | 5544.99 | -36.18% | 4.48836 | +3.20265 | 13.87140 | 6.1330 | 4.712 |
| ff-256-bayer | 8859.19 | +1.96% | 1.53974 | +0.25404 | 2.38647 | 1.7346 | 0.404 |
| lossy80-256-bayer | 7926.25 | -8.78% | 1.58269 | +0.29699 | 2.44648 | 1.7934 | 8.671 |
| ff-256-none | 4865.57 | -44.00% | 2.00619 | +0.72048 | 3.81878 | 1.6600 | 0.283 |
| lossy80-256-none | 4148.95 | -52.25% | 2.01762 | +0.73191 | 3.82624 | 1.6887 | 4.864 |
| gifski-90 | 3712.29 | -57.28% | 4.19997 | +2.91427 | 6.62915 | 1.8254 | 1.127 |
| gifski-75 | 2579.91 | -70.31% | 10.77906 | +9.49336 | 15.09587 | 2.1239 | 0.990 |
| gifski-50 | 916.44 | -89.45% | 28.72674 | +27.44103 | 44.88468 | 2.7472 | 0.455 |
| gifski-100 | 7760.96 | -10.68% | 1.02419 | -0.26151 | 1.72753 | 1.4271 | 1.715 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 10493.79 | +0.00% | 1.61035 | +0.00000 | 2.39696 | 4.8795 | 2.250 |
| lossy80-256-sierra2_4a | 9574.26 | -8.76% | 2.04222 | +0.43186 | 3.04198 | 5.1633 | 5.324 |
| ff-128-sierra2_4a | 9012.23 | -14.12% | 3.12300 | +1.51265 | 4.76742 | 6.5767 | 2.009 |
| lossy80-128-sierra2_4a | 8105.65 | -22.76% | 3.46333 | +1.85298 | 5.04255 | 6.7687 | 5.589 |
| ff-64-sierra2_4a | 7707.06 | -26.56% | 6.17320 | +4.56285 | 8.73840 | 6.8326 | 1.805 |
| lossy80-64-sierra2_4a | 6780.13 | -35.39% | 6.40413 | +4.79378 | 8.96370 | 7.0153 | 4.639 |
| ff-256-bayer | 10049.69 | -4.23% | 2.54359 | +0.93324 | 3.39441 | 1.9761 | 1.101 |
| lossy80-256-bayer | 9197.32 | -12.35% | 2.91840 | +1.30804 | 3.88311 | 2.7114 | 5.356 |
| ff-256-none | 9333.95 | -11.05% | 2.14477 | +0.53442 | 3.29527 | 1.9006 | 0.884 |
| lossy80-256-none | 8488.82 | -19.11% | 2.61025 | +0.99990 | 3.96448 | 2.5997 | 4.668 |
| gifski-90 | 8400.47 | -19.95% | 2.74338 | +1.13303 | 3.35807 | 2.0841 | 2.429 |
| gifski-75 | 7118.15 | -32.17% | 5.99752 | +4.38717 | 8.10207 | 2.1261 | 2.812 |
| gifski-50 | 4294.29 | -59.08% | 15.91245 | +14.30210 | 22.14890 | 2.4174 | 1.124 |
| gifski-100 | 10241.21 | -2.41% | 1.19418 | -0.41617 | 1.50302 | 2.0210 | 1.904 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 939e594

Concurrent run, up to 4 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 876.35 | +0.00% | 0.10525 | +0.00000 | 0.19928 | 0.3633 | 0.782 |
| lossy80-256-sierra2_4a | 800.14 | -8.70% | 0.10605 | +0.00080 | 0.20214 | 0.3636 | 1.929 |
| ff-128-sierra2_4a | 859.38 | -1.94% | 0.31189 | +0.20664 | 0.68210 | 0.5442 | 0.789 |
| lossy80-128-sierra2_4a | 747.28 | -14.73% | 0.31267 | +0.20741 | 0.68225 | 0.5444 | 1.776 |
| ff-64-sierra2_4a | 803.61 | -8.30% | 0.65061 | +0.54535 | 1.71994 | 0.7737 | 0.781 |
| lossy80-64-sierra2_4a | 683.70 | -21.98% | 0.65064 | +0.54539 | 1.71998 | 0.7737 | 1.559 |
| ff-256-bayer | 855.09 | -2.43% | 0.67912 | +0.57387 | 0.76688 | 0.2220 | 0.375 |
| lossy80-256-bayer | 794.70 | -9.32% | 0.67961 | +0.57436 | 0.76458 | 0.2230 | 1.930 |
| ff-256-none | 462.11 | -47.27% | 0.11616 | +0.01090 | 0.22147 | 0.1731 | 0.289 |
| lossy80-256-none | 447.27 | -48.96% | 0.11652 | +0.01126 | 0.22156 | 0.1734 | 1.330 |
| gifski-90 | 579.82 | -33.84% | 0.25928 | +0.15402 | 0.46292 | 0.2142 | 0.503 |
| gifski-75 | 412.87 | -52.89% | 0.38448 | +0.27923 | 0.70657 | 0.2683 | 0.422 |
| gifski-50 | 132.17 | -84.92% | 1.21511 | +1.10986 | 2.13522 | 0.3185 | 0.502 |
| gifski-100 | 907.36 | +3.54% | 0.04713 | -0.05813 | 0.08438 | 0.2249 | 0.618 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 13067.77 | -26.40% | 1.01887 | -0.67119 | 1.45784 | 1.2438 | 29.859 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 3765.23 | -1.09% | 0.52466 | -0.76680 | 1.03147 | 0.9149 | 10.964 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 7466.32 | -43.24% | 1.01480 | -0.04192 | 1.16103 | 0.7221 | 8.126 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 34745.74 | -8.22% | 1.18056 | -0.15315 | 1.28518 | 1.3540 | 15.102 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 4367.49 | -36.34% | 0.86910 | +0.36098 | 1.10533 | 1.2103 | 4.184 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 224.08 | -88.53% | 0.55494 | -0.34206 | 0.58518 | 0.0000 | 3.258 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 3083.70 | -41.76% | 1.05481 | +0.42906 | 1.41135 | 0.9957 | 4.835 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 8000.02 | -7.93% | 0.86763 | -0.41807 | 1.43794 | 1.6847 | 19.846 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 398.39 | -19.62% | 0.02903 | +0.01463 | 0.04134 | 0.0219 | 2.604 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 9127.73 | -13.02% | 1.23008 | -0.38027 | 1.88492 | 1.9457 | 6.078 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 02a8042

Concurrent run, up to 2 clips at once.

Pre-optimization binary from 1f7144f at rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r1 | 555.71 | -36.59% | 0.19030 | +0.08505 | 0.31894 | 0.1836 | 5.877 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 389b332

Concurrent run, up to 4 clips at once.

Memoize exact undiffused palette queries in a tagged RGB cache

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i23 | 860.30 | -15.37% | 0.62485 | -0.04463 | 0.89564 | 1.1529 | 1.500 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 389b332

Concurrent run, up to 4 clips at once.

Memoize exact undiffused palette queries in a tagged RGB cache

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i23 | 961.43 | -38.38% | 0.76554 | +0.04816 | 0.84115 | 0.7951 | 0.610 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 389b332

Concurrent run, up to 4 clips at once.

Memoize exact undiffused palette queries in a tagged RGB cache

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i23 | 1733.59 | -11.34% | 0.93458 | -0.07506 | 0.98748 | 1.2495 | 0.708 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 389b332

Concurrent run, up to 4 clips at once.

Memoize exact undiffused palette queries in a tagged RGB cache

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i23 | 73.71 | -60.09% | 0.61107 | -0.29099 | 0.63535 | 0.0367 | 0.193 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 389b332

Concurrent run, up to 4 clips at once.

Memoize exact undiffused palette queries in a tagged RGB cache

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i23 | 548.30 | -44.79% | 0.80777 | +0.42721 | 0.98556 | 0.8979 | 0.536 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 389b332

Concurrent run, up to 4 clips at once.

Memoize exact undiffused palette queries in a tagged RGB cache

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i23 | 678.99 | -44.85% | 0.89129 | +0.56385 | 1.18987 | 1.3908 | 0.613 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 389b332

Concurrent run, up to 4 clips at once.

Memoize exact undiffused palette queries in a tagged RGB cache

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i23 | 3637.81 | -12.44% | 1.27222 | -0.54258 | 1.69788 | 1.7627 | 1.488 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 389b332

Concurrent run, up to 4 clips at once.

Memoize exact undiffused palette queries in a tagged RGB cache

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i23 | 32.66 | -51.98% | 0.05511 | -0.00234 | 0.14592 | 0.1214 | 0.092 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 9fec2ed

Concurrent run, up to 4 clips at once.

Set the price of a bit from shot quantization error instead of a fixed absolute threshold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i24 | 999.86 | -1.64% | 0.35115 | -0.31833 | 0.61259 | 1.0787 | 1.744 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 9fec2ed

Concurrent run, up to 4 clips at once.

Set the price of a bit from shot quantization error instead of a fixed absolute threshold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i24 | 1069.99 | -31.42% | 0.63388 | -0.08350 | 0.66343 | 0.8790 | 0.640 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 9fec2ed

Concurrent run, up to 4 clips at once.

Set the price of a bit from shot quantization error instead of a fixed absolute threshold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i24 | 1768.97 | -9.53% | 0.89778 | -0.11186 | 0.94127 | 1.3131 | 0.734 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 9fec2ed

Concurrent run, up to 4 clips at once.

Set the price of a bit from shot quantization error instead of a fixed absolute threshold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i24 | 75.02 | -59.38% | 0.60376 | -0.29829 | 0.62123 | 0.0621 | 0.204 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 9fec2ed

Concurrent run, up to 4 clips at once.

Set the price of a bit from shot quantization error instead of a fixed absolute threshold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i24 | 706.06 | -28.90% | 0.41299 | +0.03243 | 0.47844 | 0.9168 | 0.810 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 9fec2ed

Concurrent run, up to 4 clips at once.

Set the price of a bit from shot quantization error instead of a fixed absolute threshold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i24 | 957.74 | -22.21% | 0.42416 | +0.09673 | 0.59528 | 1.3281 | 0.770 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 9fec2ed

Concurrent run, up to 4 clips at once.

Set the price of a bit from shot quantization error instead of a fixed absolute threshold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i24 | 3637.81 | -12.44% | 1.27222 | -0.54258 | 1.69788 | 1.7627 | 1.541 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 9fec2ed

Concurrent run, up to 4 clips at once.

Set the price of a bit from shot quantization error instead of a fixed absolute threshold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i24 | 43.30 | -36.33% | 0.03414 | -0.02330 | 0.04923 | 0.1195 | 0.186 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · cd4fcd4

Concurrent run, up to 4 clips at once.

Scale reuse and phrase thresholds with a bounded perceptual noise budget for textured motion

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25 | 998.60 | -1.76% | 0.35651 | -0.31297 | 0.62102 | 1.0745 | 1.700 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · cd4fcd4

Concurrent run, up to 4 clips at once.

Scale reuse and phrase thresholds with a bounded perceptual noise budget for textured motion

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25 | 1040.50 | -33.31% | 0.65997 | -0.05741 | 0.69760 | 0.8433 | 0.639 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · cd4fcd4

Concurrent run, up to 4 clips at once.

Scale reuse and phrase thresholds with a bounded perceptual noise budget for textured motion

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25 | 1743.25 | -10.84% | 0.92377 | -0.08587 | 0.97326 | 1.2646 | 0.732 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · cd4fcd4

Concurrent run, up to 4 clips at once.

Scale reuse and phrase thresholds with a bounded perceptual noise budget for textured motion

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25 | 74.68 | -59.57% | 0.60222 | -0.29984 | 0.61942 | 0.0542 | 0.205 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · cd4fcd4

Concurrent run, up to 4 clips at once.

Scale reuse and phrase thresholds with a bounded perceptual noise budget for textured motion

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25 | 689.80 | -30.54% | 0.44222 | +0.06166 | 0.53271 | 0.9056 | 0.751 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · cd4fcd4

Concurrent run, up to 4 clips at once.

Scale reuse and phrase thresholds with a bounded perceptual noise budget for textured motion

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25 | 951.12 | -22.75% | 0.43127 | +0.10384 | 0.59522 | 1.3266 | 0.760 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · cd4fcd4

Concurrent run, up to 4 clips at once.

Scale reuse and phrase thresholds with a bounded perceptual noise budget for textured motion

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25 | 3569.93 | -14.08% | 1.31011 | -0.50469 | 1.71489 | 1.6430 | 1.500 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · cd4fcd4

Concurrent run, up to 4 clips at once.

Scale reuse and phrase thresholds with a bounded perceptual noise budget for textured motion

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25 | 43.30 | -36.33% | 0.03414 | -0.02330 | 0.04923 | 0.1195 | 0.182 |

### Extended set · decision after iteration 25

The common quick set for this block contains edit, egret, elephant, orbit, sunset, surf, train and wiki. Aerial, flight and terminal remain outside the optimization loop. Baseline settings for the original three clips reuse their existing measurements. The expanded full and quick runs preserve their own reference timelines. Timings marked concurrent are for throughput and can be noisy.

A four-second macOS sample of the original 480p encode found 1,287 leaf samples in nearest-color traversal, 998 in adaptive CLEAR search and 740 in LZW segment writing, out of about 3,400. The encoder has no external Rust dependencies. i21 skips provably redundant lookups. i22 replaces hashing for the first two symbols with an epoch-tagged direct table. i23 memoizes exact RGB queries when no diffusion offset is present. All three matched the previous eight quick GIFs byte for byte. For two alternating runs per build (old, new, new, old), the sum of per-clip means for train, elephant, orbit, wiki and sunset fell from 4.011 s to 2.725 s (1f7144f vs i23, with the machine otherwise in use).

i24 and i25 tie reuse and LZW costs to the measured palette residual for each shot. Compared with the previous default at 8,526.79 KB / 0.74530 / 0.92587 flicker, i25 uses 9,111.17 KB / 0.59503 / 0.90391. The quality gain costs bytes. i24 remains a higher quality point at 9,258.77 / 0.57876. FFmpeg default gave 11,163.72 / 0.73485, lossy80 on that stream 10,256.62 / 0.86841, gifski Q100 10,446.26 / 0.92554 and Q90 7,513.39 / 2.70396.

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 98d249f

Concurrent run, up to 4 clips at once.

i25 at higher rate penalty for comparison with the prior default --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25r2 | 960.96 | -5.46% | 0.41219 | -0.25729 | 0.67613 | 1.0851 | 1.632 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 98d249f

Concurrent run, up to 4 clips at once.

i25 at higher rate penalty for comparison with the prior default --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25r2 | 930.98 | -40.33% | 0.81230 | +0.09492 | 0.88908 | 0.7924 | 0.586 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 98d249f

Concurrent run, up to 4 clips at once.

i25 at higher rate penalty for comparison with the prior default --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25r2 | 1569.86 | -19.71% | 1.13426 | +0.12462 | 1.24809 | 1.2376 | 0.653 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 98d249f

Concurrent run, up to 4 clips at once.

i25 at higher rate penalty for comparison with the prior default --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25r2 | 73.77 | -60.06% | 0.60814 | -0.29392 | 0.63175 | 0.0370 | 0.175 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 98d249f

Concurrent run, up to 4 clips at once.

i25 at higher rate penalty for comparison with the prior default --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25r2 | 639.26 | -35.63% | 0.52869 | +0.14813 | 0.63699 | 0.8898 | 0.638 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 98d249f

Concurrent run, up to 4 clips at once.

i25 at higher rate penalty for comparison with the prior default --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25r2 | 886.13 | -28.03% | 0.51088 | +0.18345 | 0.70944 | 1.3381 | 0.687 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 98d249f

Concurrent run, up to 4 clips at once.

i25 at higher rate penalty for comparison with the prior default --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25r2 | 3345.28 | -19.48% | 1.49370 | -0.32110 | 1.78456 | 1.4818 | 1.259 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 98d249f

Concurrent run, up to 4 clips at once.

i25 at higher rate penalty for comparison with the prior default --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i25r2 | 38.28 | -43.71% | 0.04101 | -0.01643 | 0.07719 | 0.1209 | 0.122 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 90b2b75

Concurrent run, up to 4 clips at once.

Try a frozen full dictionary before resetting, with a lossless size veto

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i26 | 998.60 | -1.76% | 0.35651 | -0.31297 | 0.62102 | 1.0745 | 1.724 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 90b2b75

Concurrent run, up to 4 clips at once.

Try a frozen full dictionary before resetting, with a lossless size veto

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i26 | 1040.50 | -33.31% | 0.65997 | -0.05741 | 0.69760 | 0.8433 | 0.646 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 90b2b75

Concurrent run, up to 4 clips at once.

Try a frozen full dictionary before resetting, with a lossless size veto

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i26 | 1743.25 | -10.84% | 0.92377 | -0.08587 | 0.97326 | 1.2646 | 0.734 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 90b2b75

Concurrent run, up to 4 clips at once.

Try a frozen full dictionary before resetting, with a lossless size veto

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i26 | 74.68 | -59.57% | 0.60222 | -0.29984 | 0.61942 | 0.0542 | 0.204 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 90b2b75

Concurrent run, up to 4 clips at once.

Try a frozen full dictionary before resetting, with a lossless size veto

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i26 | 689.80 | -30.54% | 0.44222 | +0.06166 | 0.53271 | 0.9056 | 0.765 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 90b2b75

Concurrent run, up to 4 clips at once.

Try a frozen full dictionary before resetting, with a lossless size veto

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i26 | 951.12 | -22.75% | 0.43127 | +0.10384 | 0.59522 | 1.3266 | 0.763 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 90b2b75

Concurrent run, up to 4 clips at once.

Try a frozen full dictionary before resetting, with a lossless size veto

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i26 | 3569.93 | -14.08% | 1.31011 | -0.50469 | 1.71489 | 1.6430 | 1.510 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 90b2b75

Concurrent run, up to 4 clips at once.

Try a frozen full dictionary before resetting, with a lossless size veto

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i26 | 43.30 | -36.33% | 0.03414 | -0.02330 | 0.04923 | 0.1195 | 0.181 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 2dfa703

Concurrent run, up to 4 clips at once.

Evaluate the standard four-pass GIF interlace order as an alternative lossless LZW parsing order

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i27 | 998.60 | -1.76% | 0.35651 | -0.31297 | 0.62102 | 1.0745 | 1.794 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 2dfa703

Concurrent run, up to 4 clips at once.

Evaluate the standard four-pass GIF interlace order as an alternative lossless LZW parsing order

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i27 | 1040.50 | -33.31% | 0.65997 | -0.05741 | 0.69760 | 0.8433 | 0.676 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 2dfa703

Concurrent run, up to 4 clips at once.

Evaluate the standard four-pass GIF interlace order as an alternative lossless LZW parsing order

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i27 | 1743.25 | -10.84% | 0.92377 | -0.08587 | 0.97326 | 1.2646 | 0.779 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 2dfa703

Concurrent run, up to 4 clips at once.

Evaluate the standard four-pass GIF interlace order as an alternative lossless LZW parsing order

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i27 | 74.68 | -59.57% | 0.60222 | -0.29984 | 0.61942 | 0.0542 | 0.202 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 2dfa703

Concurrent run, up to 4 clips at once.

Evaluate the standard four-pass GIF interlace order as an alternative lossless LZW parsing order

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i27 | 689.80 | -30.54% | 0.44222 | +0.06166 | 0.53271 | 0.9056 | 0.795 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 2dfa703

Concurrent run, up to 4 clips at once.

Evaluate the standard four-pass GIF interlace order as an alternative lossless LZW parsing order

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i27 | 951.12 | -22.75% | 0.43127 | +0.10384 | 0.59522 | 1.3266 | 0.805 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 2dfa703

Concurrent run, up to 4 clips at once.

Evaluate the standard four-pass GIF interlace order as an alternative lossless LZW parsing order

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i27 | 3569.93 | -14.08% | 1.31011 | -0.50469 | 1.71489 | 1.6430 | 1.593 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 2dfa703

Concurrent run, up to 4 clips at once.

Evaluate the standard four-pass GIF interlace order as an alternative lossless LZW parsing order

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i27 | 43.30 | -36.33% | 0.03414 | -0.02330 | 0.04923 | 0.1195 | 0.186 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 8b08952

Concurrent run, up to 4 clips at once.

Detect single-frame excursions with Oklab lookahead and bound the cost of a second canvas update

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i28 | 1013.06 | -0.34% | 0.32714 | -0.34234 | 0.60077 | 1.0562 | 1.707 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 8b08952

Concurrent run, up to 4 clips at once.

Detect single-frame excursions with Oklab lookahead and bound the cost of a second canvas update

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i28 | 1064.66 | -31.76% | 0.63494 | -0.08244 | 0.66908 | 0.8941 | 0.631 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 8b08952

Concurrent run, up to 4 clips at once.

Detect single-frame excursions with Oklab lookahead and bound the cost of a second canvas update

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i28 | 1746.23 | -10.69% | 0.89688 | -0.11276 | 0.93551 | 1.2758 | 0.728 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 8b08952

Concurrent run, up to 4 clips at once.

Detect single-frame excursions with Oklab lookahead and bound the cost of a second canvas update

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i28 | 74.90 | -59.45% | 0.60276 | -0.29929 | 0.62013 | 0.0596 | 0.192 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 8b08952

Concurrent run, up to 4 clips at once.

Detect single-frame excursions with Oklab lookahead and bound the cost of a second canvas update

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i28 | 705.95 | -28.91% | 0.39960 | +0.01904 | 0.47147 | 0.9152 | 0.786 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 8b08952

Concurrent run, up to 4 clips at once.

Detect single-frame excursions with Oklab lookahead and bound the cost of a second canvas update

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i28 | 961.81 | -21.88% | 0.39484 | +0.06741 | 0.54278 | 1.3237 | 0.761 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 8b08952

Concurrent run, up to 4 clips at once.

Detect single-frame excursions with Oklab lookahead and bound the cost of a second canvas update

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i28 | 3562.11 | -14.27% | 1.30939 | -0.50540 | 1.71613 | 1.6851 | 1.462 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 8b08952

Concurrent run, up to 4 clips at once.

Detect single-frame excursions with Oklab lookahead and bound the cost of a second canvas update

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i28 | 45.64 | -32.89% | 0.03366 | -0.02378 | 0.04879 | 0.1245 | 0.226 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · d438386

Concurrent run, up to 4 clips at once.

Optimize transparent, short-gap and full repaint masks jointly with CLEAR boundaries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i29 | 1012.50 | -0.39% | 0.32714 | -0.34234 | 0.60077 | 1.0562 | 2.243 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · d438386

Concurrent run, up to 4 clips at once.

Optimize transparent, short-gap and full repaint masks jointly with CLEAR boundaries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i29 | 1062.83 | -31.88% | 0.63494 | -0.08244 | 0.66908 | 0.8941 | 0.919 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · d438386

Concurrent run, up to 4 clips at once.

Optimize transparent, short-gap and full repaint masks jointly with CLEAR boundaries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i29 | 1745.78 | -10.71% | 0.89688 | -0.11276 | 0.93551 | 1.2758 | 0.881 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · d438386

Concurrent run, up to 4 clips at once.

Optimize transparent, short-gap and full repaint masks jointly with CLEAR boundaries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i29 | 74.82 | -59.49% | 0.60276 | -0.29929 | 0.62013 | 0.0596 | 0.204 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · d438386

Concurrent run, up to 4 clips at once.

Optimize transparent, short-gap and full repaint masks jointly with CLEAR boundaries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i29 | 701.74 | -29.34% | 0.39960 | +0.01904 | 0.47147 | 0.9152 | 1.031 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · d438386

Concurrent run, up to 4 clips at once.

Optimize transparent, short-gap and full repaint masks jointly with CLEAR boundaries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i29 | 957.70 | -22.21% | 0.39484 | +0.06741 | 0.54278 | 1.3237 | 1.058 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · d438386

Concurrent run, up to 4 clips at once.

Optimize transparent, short-gap and full repaint masks jointly with CLEAR boundaries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i29 | 3560.84 | -14.30% | 1.30939 | -0.50540 | 1.71613 | 1.6851 | 1.781 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · d438386

Concurrent run, up to 4 clips at once.

Optimize transparent, short-gap and full repaint masks jointly with CLEAR boundaries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i29 | 45.58 | -32.99% | 0.03366 | -0.02378 | 0.04879 | 0.1245 | 0.304 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · c52c1f6

Concurrent run, up to 4 clips at once.

Compute exact segment bit cost from dictionary occupancy and skip identical mask regions

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i30 | 1012.50 | -0.39% | 0.32714 | -0.34234 | 0.60077 | 1.0562 | 2.221 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · c52c1f6

Concurrent run, up to 4 clips at once.

Compute exact segment bit cost from dictionary occupancy and skip identical mask regions

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i30 | 1062.83 | -31.88% | 0.63494 | -0.08244 | 0.66908 | 0.8941 | 0.892 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · c52c1f6

Concurrent run, up to 4 clips at once.

Compute exact segment bit cost from dictionary occupancy and skip identical mask regions

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i30 | 1745.78 | -10.71% | 0.89688 | -0.11276 | 0.93551 | 1.2758 | 0.870 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · c52c1f6

Concurrent run, up to 4 clips at once.

Compute exact segment bit cost from dictionary occupancy and skip identical mask regions

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i30 | 74.82 | -59.49% | 0.60276 | -0.29929 | 0.62013 | 0.0596 | 0.198 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · c52c1f6

Concurrent run, up to 4 clips at once.

Compute exact segment bit cost from dictionary occupancy and skip identical mask regions

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i30 | 701.74 | -29.34% | 0.39960 | +0.01904 | 0.47147 | 0.9152 | 1.013 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · c52c1f6

Concurrent run, up to 4 clips at once.

Compute exact segment bit cost from dictionary occupancy and skip identical mask regions

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i30 | 957.70 | -22.21% | 0.39484 | +0.06741 | 0.54278 | 1.3237 | 1.042 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · c52c1f6

Concurrent run, up to 4 clips at once.

Compute exact segment bit cost from dictionary occupancy and skip identical mask regions

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i30 | 3560.84 | -14.30% | 1.30939 | -0.50540 | 1.71613 | 1.6851 | 1.730 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · c52c1f6

Concurrent run, up to 4 clips at once.

Compute exact segment bit cost from dictionary occupancy and skip identical mask regions

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i30 | 45.58 | -32.99% | 0.03366 | -0.02378 | 0.04879 | 0.1245 | 0.264 |

### Extended set · decision after iteration 30

At twice the penalty, i25r2 beats the prior default on aggregate size, mean DSSIM and flicker (8,444.53 KB / 0.69265 / 0.87285). Dropped the frozen dictionary (i26, zero savings) and interlace (i27, three bytes saved for 0.36 s more total quick CPU process wall time). i28 lowered mean DSSIM to 0.57490, slightly increasing bytes and flicker relative to i25. i29 jointly picks CLEAR boundaries and equivalent transparent, opaque or partial repaint representations. It saved 12.60 KB without changing reconstructed pixels. i30 uses a closed form for edge cost and skips duplicate mask spans. Its eight results matched i29 byte for byte. i30 total is 9,161.77 KB / 0.57490 / 0.91676. FFmpeg default gave 11,163.72 / 0.73485, its lossy80 derivative 10,256.62 / 0.86841, and gifski Q100 10,446.26 / 0.92554.

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 9e76025

Concurrent run, up to 4 clips at once.

Decouple independent LZW segment simulations from the shortest path and parallelize them

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i31 | 1012.50 | -0.39% | 0.32714 | -0.34234 | 0.60077 | 1.0562 | 1.592 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 9e76025

Concurrent run, up to 4 clips at once.

Decouple independent LZW segment simulations from the shortest path and parallelize them

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i31 | 1062.83 | -31.88% | 0.63494 | -0.08244 | 0.66908 | 0.8941 | 0.654 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 9e76025

Concurrent run, up to 4 clips at once.

Decouple independent LZW segment simulations from the shortest path and parallelize them

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i31 | 1745.78 | -10.71% | 0.89688 | -0.11276 | 0.93551 | 1.2758 | 0.719 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 9e76025

Concurrent run, up to 4 clips at once.

Decouple independent LZW segment simulations from the shortest path and parallelize them

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i31 | 74.82 | -59.49% | 0.60276 | -0.29929 | 0.62013 | 0.0596 | 0.203 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 9e76025

Concurrent run, up to 4 clips at once.

Decouple independent LZW segment simulations from the shortest path and parallelize them

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i31 | 701.74 | -29.34% | 0.39960 | +0.01904 | 0.47147 | 0.9152 | 0.673 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 9e76025

Concurrent run, up to 4 clips at once.

Decouple independent LZW segment simulations from the shortest path and parallelize them

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i31 | 957.70 | -22.21% | 0.39484 | +0.06741 | 0.54278 | 1.3237 | 0.759 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 9e76025

Concurrent run, up to 4 clips at once.

Decouple independent LZW segment simulations from the shortest path and parallelize them

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i31 | 3560.84 | -14.30% | 1.30939 | -0.50540 | 1.71613 | 1.6851 | 1.274 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 9e76025

Concurrent run, up to 4 clips at once.

Decouple independent LZW segment simulations from the shortest path and parallelize them

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i31 | 45.58 | -32.99% | 0.03366 | -0.02378 | 0.04879 | 0.1245 | 0.199 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 120fbb1

Concurrent run, up to 4 clips at once.

Price rejected LZW trials without packing bits and materialize only the winner

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i32 | 1012.50 | -0.39% | 0.32714 | -0.34234 | 0.60077 | 1.0562 | 1.471 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 120fbb1

Concurrent run, up to 4 clips at once.

Price rejected LZW trials without packing bits and materialize only the winner

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i32 | 1062.83 | -31.88% | 0.63494 | -0.08244 | 0.66908 | 0.8941 | 0.585 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 120fbb1

Concurrent run, up to 4 clips at once.

Price rejected LZW trials without packing bits and materialize only the winner

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i32 | 1745.78 | -10.71% | 0.89688 | -0.11276 | 0.93551 | 1.2758 | 0.652 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 120fbb1

Concurrent run, up to 4 clips at once.

Price rejected LZW trials without packing bits and materialize only the winner

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i32 | 74.82 | -59.49% | 0.60276 | -0.29929 | 0.62013 | 0.0596 | 0.191 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 120fbb1

Concurrent run, up to 4 clips at once.

Price rejected LZW trials without packing bits and materialize only the winner

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i32 | 701.74 | -29.34% | 0.39960 | +0.01904 | 0.47147 | 0.9152 | 0.621 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 120fbb1

Concurrent run, up to 4 clips at once.

Price rejected LZW trials without packing bits and materialize only the winner

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i32 | 957.70 | -22.21% | 0.39484 | +0.06741 | 0.54278 | 1.3237 | 0.708 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 120fbb1

Concurrent run, up to 4 clips at once.

Price rejected LZW trials without packing bits and materialize only the winner

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i32 | 3560.84 | -14.30% | 1.30939 | -0.50540 | 1.71613 | 1.6851 | 1.163 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 120fbb1

Concurrent run, up to 4 clips at once.

Price rejected LZW trials without packing bits and materialize only the winner

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i32 | 45.58 | -32.99% | 0.03366 | -0.02378 | 0.04879 | 0.1245 | 0.188 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 736afcb

Concurrent run, up to 4 clips at once.

Price temporal error changes explicitly when choosing between a repaint and a hold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i33 | 1005.47 | -1.08% | 0.34178 | -0.32770 | 0.60491 | 1.0338 | 1.575 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 736afcb

Concurrent run, up to 4 clips at once.

Price temporal error changes explicitly when choosing between a repaint and a hold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i33 | 1048.90 | -32.77% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.634 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 736afcb

Concurrent run, up to 4 clips at once.

Price temporal error changes explicitly when choosing between a repaint and a hold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i33 | 1740.98 | -10.96% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.693 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 736afcb

Concurrent run, up to 4 clips at once.

Price temporal error changes explicitly when choosing between a repaint and a hold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i33 | 74.32 | -59.76% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.205 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 736afcb

Concurrent run, up to 4 clips at once.

Price temporal error changes explicitly when choosing between a repaint and a hold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i33 | 686.62 | -30.86% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.670 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 736afcb

Concurrent run, up to 4 clips at once.

Price temporal error changes explicitly when choosing between a repaint and a hold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i33 | 945.13 | -23.24% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.733 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 736afcb

Concurrent run, up to 4 clips at once.

Price temporal error changes explicitly when choosing between a repaint and a hold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i33 | 3565.93 | -14.17% | 1.31020 | -0.50460 | 1.71629 | 1.5497 | 1.222 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 736afcb

Concurrent run, up to 4 clips at once.

Price temporal error changes explicitly when choosing between a repaint and a hold

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i33 | 43.99 | -35.32% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.186 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · b6ae334

Concurrent run, up to 4 clips at once.

Detect cumulative palette drift across a pan and give the longest shot the global table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i34 | 1005.47 | -1.08% | 0.34178 | -0.32770 | 0.60491 | 1.0338 | 1.502 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · b6ae334

Concurrent run, up to 4 clips at once.

Detect cumulative palette drift across a pan and give the longest shot the global table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i34 | 1048.90 | -32.77% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.585 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · b6ae334

Concurrent run, up to 4 clips at once.

Detect cumulative palette drift across a pan and give the longest shot the global table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i34 | 1740.98 | -10.96% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.664 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · b6ae334

Concurrent run, up to 4 clips at once.

Detect cumulative palette drift across a pan and give the longest shot the global table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i34 | 74.32 | -59.76% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.196 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · b6ae334

Concurrent run, up to 4 clips at once.

Detect cumulative palette drift across a pan and give the longest shot the global table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i34 | 686.62 | -30.86% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.616 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · b6ae334

Concurrent run, up to 4 clips at once.

Detect cumulative palette drift across a pan and give the longest shot the global table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i34 | 945.13 | -23.24% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.712 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · b6ae334

Concurrent run, up to 4 clips at once.

Detect cumulative palette drift across a pan and give the longest shot the global table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i34 | 3565.93 | -14.17% | 1.31020 | -0.50460 | 1.71629 | 1.5497 | 1.165 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · b6ae334

Concurrent run, up to 4 clips at once.

Detect cumulative palette drift across a pan and give the longest shot the global table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i34 | 43.99 | -35.32% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.180 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 661f038

Concurrent run, up to 4 clips at once.

Try gradual shot shifts at 25 percent total variation while preserving first-shot priority on ties

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i35 | 1030.93 | +1.42% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 1.536 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 661f038

Concurrent run, up to 4 clips at once.

Try gradual shot shifts at 25 percent total variation while preserving first-shot priority on ties

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i35 | 1048.90 | -32.77% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.593 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 661f038

Concurrent run, up to 4 clips at once.

Try gradual shot shifts at 25 percent total variation while preserving first-shot priority on ties

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i35 | 1740.98 | -10.96% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.663 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 661f038

Concurrent run, up to 4 clips at once.

Try gradual shot shifts at 25 percent total variation while preserving first-shot priority on ties

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i35 | 74.32 | -59.76% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.198 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 661f038

Concurrent run, up to 4 clips at once.

Try gradual shot shifts at 25 percent total variation while preserving first-shot priority on ties

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i35 | 686.62 | -30.86% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.620 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 661f038

Concurrent run, up to 4 clips at once.

Try gradual shot shifts at 25 percent total variation while preserving first-shot priority on ties

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i35 | 945.13 | -23.24% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.703 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 661f038

Concurrent run, up to 4 clips at once.

Try gradual shot shifts at 25 percent total variation while preserving first-shot priority on ties

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i35 | 3643.58 | -12.31% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 2.242 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 661f038

Concurrent run, up to 4 clips at once.

Try gradual shot shifts at 25 percent total variation while preserving first-shot priority on ties

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i35 | 43.99 | -35.32% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.175 |

### Extended set · decision after iteration 35

i31 and i32 reproduce i29 exactly on all eight quick clips. Parallel segment pricing and postponing packing until the winning encode reduced the sum of five paired single-clip mean times from 3.641 s to 2.500 s (i30 vs i32, train, elephant, orbit, wiki and sunset, two runs each in ABBA order). i33 trades some spatial fidelity for lower flicker. i34 did not change the quick results. i35 detects color drift earlier and gives the longest shot the global table. On the train its DSSIM ×1000 fell from 1.31020 to 1.10226 for 2.18% more bytes. i35 gave 9,214.46 KB / 0.55616 / 0.85835 across development, versus 11,163.72 / 0.73485 for FFmpeg, 10,256.62 / 0.86841 for lossy80, 10,446.26 / 0.92554 for gifski Q100, and 7,513.39 / 2.70396 for Q90.

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 556826f

Concurrent run, up to 4 clips at once.

Short-circuit exact repeated input frames while retaining their timed image descriptors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i36 | 1030.93 | +1.42% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 1.515 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 556826f

Concurrent run, up to 4 clips at once.

Short-circuit exact repeated input frames while retaining their timed image descriptors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i36 | 1048.90 | -32.77% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.592 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 556826f

Concurrent run, up to 4 clips at once.

Short-circuit exact repeated input frames while retaining their timed image descriptors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i36 | 1740.98 | -10.96% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.655 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 556826f

Concurrent run, up to 4 clips at once.

Short-circuit exact repeated input frames while retaining their timed image descriptors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i36 | 74.32 | -59.76% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.197 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 556826f

Concurrent run, up to 4 clips at once.

Short-circuit exact repeated input frames while retaining their timed image descriptors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i36 | 686.62 | -30.86% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.619 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 556826f

Concurrent run, up to 4 clips at once.

Short-circuit exact repeated input frames while retaining their timed image descriptors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i36 | 945.13 | -23.24% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.710 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 556826f

Concurrent run, up to 4 clips at once.

Short-circuit exact repeated input frames while retaining their timed image descriptors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i36 | 3643.58 | -12.31% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 2.285 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 556826f

Concurrent run, up to 4 clips at once.

Short-circuit exact repeated input frames while retaining their timed image descriptors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i36 | 43.99 | -35.32% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.171 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 11980.78 | -32.52% | 1.26790 | -0.42216 | 1.91282 | 1.1992 | 25.821 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 3479.44 | -8.60% | 0.70085 | -0.59061 | 1.34243 | 0.9844 | 9.102 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 6454.46 | -50.94% | 1.37499 | +0.31826 | 1.53308 | 0.7378 | 7.466 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 32750.99 | -13.49% | 1.32761 | -0.00610 | 1.43437 | 1.2427 | 13.046 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 3698.48 | -46.09% | 1.31183 | +0.80371 | 1.61941 | 1.2563 | 3.997 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 223.11 | -88.58% | 0.57398 | -0.32301 | 0.62147 | 0.0000 | 3.100 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 2685.60 | -49.28% | 1.39877 | +0.77301 | 1.77156 | 1.0322 | 4.510 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 7347.47 | -15.44% | 1.09436 | -0.19135 | 1.82141 | 1.7685 | 16.438 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 363.63 | -26.64% | 0.04865 | +0.03424 | 0.06578 | 0.0224 | 2.217 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 8854.25 | -15.62% | 1.30707 | -0.30328 | 1.93163 | 1.7180 | 4.649 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · b46c23e

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r2 | 519.35 | -40.74% | 0.21952 | +0.11427 | 0.37273 | 0.1785 | 4.717 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 10400.40 | -41.42% | 1.83425 | +0.14419 | 2.88486 | 1.2121 | 24.354 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 2777.46 | -27.04% | 1.11664 | -0.17482 | 1.88035 | 1.0810 | 8.343 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 5167.49 | -60.72% | 2.24436 | +1.18763 | 2.49211 | 0.7686 | 7.271 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 29894.17 | -21.03% | 1.67560 | +0.34189 | 1.85614 | 1.1432 | 13.987 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 2655.35 | -61.29% | 2.48723 | +1.97911 | 2.97079 | 1.3101 | 4.454 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 221.60 | -88.65% | 0.61794 | -0.27905 | 0.69910 | 0.0000 | 4.153 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 2248.55 | -57.53% | 1.98333 | +1.35758 | 2.36357 | 1.0895 | 5.442 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 6160.72 | -29.10% | 1.59238 | +0.30667 | 2.39761 | 1.8789 | 18.461 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 331.70 | -33.08% | 0.09513 | +0.08072 | 0.13345 | 0.0230 | 2.446 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 8159.35 | -22.25% | 1.60476 | -0.00559 | 2.07699 | 1.5408 | 4.744 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · c0f78c9

Concurrent run, up to 2 clips at once.

Previous encoder binary built at 1f7144f, matched rate sweep --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| prev-r4 | 493.94 | -43.64% | 0.23083 | +0.12557 | 0.37673 | 0.1791 | 5.123 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 14078.52 | -20.71% | 0.86639 | -0.82368 | 1.24936 | 1.2364 | 16.450 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 4183.53 | +9.89% | 0.28984 | -1.00162 | 0.52656 | 0.7723 | 6.599 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 7952.45 | -39.55% | 0.87747 | -0.17925 | 0.95834 | 0.7439 | 4.421 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 34565.36 | -8.69% | 1.18204 | -0.15167 | 1.29432 | 1.3075 | 7.413 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 5578.14 | -18.69% | 0.37260 | -0.13552 | 0.44000 | 1.0901 | 2.894 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 223.89 | -88.54% | 0.54721 | -0.34979 | 0.57121 | 0.0000 | 0.850 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 3945.93 | -25.47% | 0.51250 | -0.11326 | 0.73644 | 0.9564 | 6.868 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 8909.30 | +2.54% | 0.55618 | -0.72953 | 0.82008 | 1.4642 | 13.563 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 464.83 | -6.22% | 0.01384 | -0.00057 | 0.01874 | 0.0181 | 0.751 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 9380.86 | -10.61% | 0.93752 | -0.67283 | 1.20955 | 1.6883 | 6.270 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · b46c23e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r1 | 625.22 | -28.66% | 0.09256 | -0.01269 | 0.15939 | 0.1845 | 3.403 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 13223.16 | -25.52% | 0.96784 | -0.72222 | 1.41080 | 1.1755 | 17.177 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 4087.93 | +7.38% | 0.33990 | -0.95156 | 0.56719 | 0.8007 | 7.004 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 7398.20 | -43.76% | 1.01037 | -0.04635 | 1.15743 | 0.6930 | 4.603 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 32277.15 | -14.74% | 1.33445 | +0.00074 | 1.44891 | 1.1887 | 7.921 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 5250.38 | -23.47% | 0.45542 | -0.05270 | 0.56265 | 1.1034 | 3.042 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 223.35 | -88.57% | 0.55343 | -0.34356 | 0.58239 | 0.0000 | 0.884 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 3738.84 | -29.38% | 0.60568 | -0.02007 | 0.87898 | 0.9564 | 7.382 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 8764.78 | +0.87% | 0.60927 | -0.67644 | 0.91884 | 1.4765 | 16.357 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 464.00 | -6.39% | 0.01412 | -0.00029 | 0.01887 | 0.0182 | 0.824 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 8820.88 | -15.94% | 1.07494 | -0.53541 | 1.33887 | 1.5987 | 8.180 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 446e100

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2 | 619.80 | -29.28% | 0.09902 | -0.00623 | 0.16802 | 0.1842 | 4.423 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 12032.21 | -32.23% | 1.20321 | -0.48686 | 1.85941 | 1.1489 | 17.219 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 3989.62 | +4.80% | 0.39099 | -0.90047 | 0.68913 | 0.8296 | 7.017 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 6173.08 | -53.08% | 1.41702 | +0.36029 | 1.56565 | 0.7299 | 4.510 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 29384.00 | -22.38% | 1.70330 | +0.36958 | 1.87858 | 1.1031 | 8.240 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 4798.39 | -30.06% | 0.61621 | +0.10809 | 0.79768 | 1.1393 | 2.875 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 222.46 | -88.61% | 0.56553 | -0.33146 | 0.60503 | 0.0000 | 1.126 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 3457.71 | -34.69% | 0.72782 | +0.10206 | 1.02023 | 0.9709 | 7.583 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 8556.02 | -1.53% | 0.67834 | -0.60736 | 1.04221 | 1.4997 | 14.597 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 455.80 | -8.04% | 0.01572 | +0.00132 | 0.01971 | 0.0195 | 0.893 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 7923.33 | -24.50% | 1.51976 | -0.09059 | 1.79613 | 1.5724 | 6.931 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 1fddf2e

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r4 | 604.80 | -30.99% | 0.11959 | +0.01433 | 0.19827 | 0.1838 | 3.454 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 10081.60 | -43.22% | 1.95878 | +0.26871 | 3.62132 | 1.1805 | 16.594 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 3012.15 | -20.88% | 0.86843 | -0.42303 | 1.38361 | 1.1118 | 7.371 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 4897.42 | -62.77% | 2.37517 | +1.31845 | 2.76136 | 0.7547 | 4.521 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 26249.95 | -30.66% | 2.45748 | +1.12377 | 2.70114 | 1.0319 | 8.062 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 4227.05 | -38.38% | 0.88253 | +0.37441 | 1.15122 | 1.1846 | 2.926 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 221.34 | -88.67% | 0.59888 | -0.29812 | 0.66392 | 0.0000 | 0.969 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 3092.61 | -41.59% | 0.93802 | +0.31227 | 1.30244 | 1.0141 | 6.841 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 7961.59 | -8.37% | 0.82697 | -0.45873 | 1.23608 | 1.5589 | 13.295 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 425.00 | -14.25% | 0.01999 | +0.00559 | 0.03006 | 0.0212 | 0.836 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 7054.86 | -32.77% | 2.47748 | +0.86713 | 2.85588 | 1.6037 | 6.086 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r8 | 571.71 | -34.76% | 0.15059 | +0.04534 | 0.24746 | 0.1831 | 2.834 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 14652.57 | -17.47% | 0.82388 | -0.86618 | 1.19935 | 1.3107 | 16.724 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 4259.09 | +11.88% | 0.25503 | -1.03643 | 0.50103 | 0.7456 | 6.731 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 8324.33 | -36.72% | 0.81873 | -0.23800 | 0.86363 | 0.8225 | 4.482 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 35159.97 | -7.12% | 1.14361 | -0.19010 | 1.25610 | 1.4085 | 7.579 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 5803.38 | -15.41% | 0.32760 | -0.18052 | 0.38290 | 1.0875 | 2.919 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 224.02 | -88.53% | 0.54532 | -0.35168 | 0.56817 | 0.0000 | 0.857 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 4090.05 | -22.75% | 0.46903 | -0.15673 | 0.70695 | 0.9661 | 7.057 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 9021.36 | +3.83% | 0.51326 | -0.77245 | 0.76708 | 1.4488 | 13.205 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 463.28 | -6.53% | 0.01367 | -0.00074 | 0.01863 | 0.0182 | 0.774 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 9597.89 | -8.54% | 0.89997 | -0.71039 | 1.17675 | 1.8025 | 5.917 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · d04d0f9

Concurrent run, up to 3 clips at once.

Extended release, all 11 clips --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r0.5 | 619.12 | -29.35% | 0.08122 | -0.02403 | 0.14639 | 0.1789 | 3.258 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 12948.76 | -27.07% | 1.01802 | -0.67205 | 1.50637 | 1.1621 | 18.017 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 4057.05 | +6.57% | 0.35597 | -0.93548 | 0.59177 | 0.8088 | 7.992 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 7155.38 | -45.61% | 1.08490 | +0.02818 | 1.25247 | 0.6893 | 4.706 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 31307.49 | -17.30% | 1.43054 | +0.09683 | 1.58571 | 1.1559 | 7.947 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 5120.24 | -25.37% | 0.49917 | -0.00895 | 0.63444 | 1.1124 | 2.970 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 223.12 | -88.58% | 0.55695 | -0.34004 | 0.58847 | 0.0000 | 0.985 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 3657.00 | -30.93% | 0.64074 | +0.01498 | 0.90981 | 0.9588 | 7.647 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 8724.14 | +0.41% | 0.62751 | -0.65820 | 0.94240 | 1.4808 | 14.948 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 463.28 | -6.53% | 0.01446 | +0.00006 | 0.01914 | 0.0185 | 0.889 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 8536.25 | -18.65% | 1.17750 | -0.43285 | 1.43643 | 1.5767 | 6.791 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 1fddf2e

Concurrent run, up to 2 clips at once.

Additional operating point targeting fewer bytes than the previous default --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| extended-r2.5 | 617.54 | -29.53% | 0.10509 | -0.00017 | 0.17643 | 0.1846 | 3.309 |

### Full-set sweep notes

The extended rows use the encoder at 661f038, with six operating points over all 11 sources. Commits made while the sweep ran affected tools, tests and documentation. The previous three operating points used a saved copy of the 1f7144f encoder. In the initial rate 2 run for the new encoder, a concurrent run reused the same temporary RGB filename and caused a missing-file error. The interrupted run is excluded. Each output now has its own decode buffer. All 11 rate 2 cases were rerun, and all scores from the overlapping previous rate 2 sweep and the new rate 1 sweep were independently reproduced by decoding 2,200 frames. A separate 2.5 point was added after rate 2 nearly matched the previous default size.

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 3c1bac0

Concurrent run, up to 4 clips at once.

Run global and shot-local candidates concurrently on clips with scene changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i37 | 1030.93 | +1.42% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 0.917 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 3c1bac0

Concurrent run, up to 4 clips at once.

Run global and shot-local candidates concurrently on clips with scene changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i37 | 1048.90 | -32.77% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.656 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 3c1bac0

Concurrent run, up to 4 clips at once.

Run global and shot-local candidates concurrently on clips with scene changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i37 | 1740.98 | -10.96% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.731 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 3c1bac0

Concurrent run, up to 4 clips at once.

Run global and shot-local candidates concurrently on clips with scene changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i37 | 74.32 | -59.76% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.224 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 3c1bac0

Concurrent run, up to 4 clips at once.

Run global and shot-local candidates concurrently on clips with scene changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i37 | 686.62 | -30.86% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.654 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 3c1bac0

Concurrent run, up to 4 clips at once.

Run global and shot-local candidates concurrently on clips with scene changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i37 | 945.13 | -23.24% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.753 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 3c1bac0

Concurrent run, up to 4 clips at once.

Run global and shot-local candidates concurrently on clips with scene changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i37 | 3643.58 | -12.31% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 1.283 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 3c1bac0

Concurrent run, up to 4 clips at once.

Run global and shot-local candidates concurrently on clips with scene changes

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i37 | 43.99 | -35.32% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.210 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · ad1fa86

Concurrent run, up to 4 clips at once.

Share exact Oklab nearest searches across repeated Lloyd samples

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i38 | 1030.93 | +1.42% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 0.888 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · ad1fa86

Concurrent run, up to 4 clips at once.

Share exact Oklab nearest searches across repeated Lloyd samples

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i38 | 1048.90 | -32.77% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.719 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · ad1fa86

Concurrent run, up to 4 clips at once.

Share exact Oklab nearest searches across repeated Lloyd samples

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i38 | 1740.98 | -10.96% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.769 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · ad1fa86

Concurrent run, up to 4 clips at once.

Share exact Oklab nearest searches across repeated Lloyd samples

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i38 | 74.32 | -59.76% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.272 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · ad1fa86

Concurrent run, up to 4 clips at once.

Share exact Oklab nearest searches across repeated Lloyd samples

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i38 | 686.62 | -30.86% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.624 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · ad1fa86

Concurrent run, up to 4 clips at once.

Share exact Oklab nearest searches across repeated Lloyd samples

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i38 | 945.13 | -23.24% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.686 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · ad1fa86

Concurrent run, up to 4 clips at once.

Share exact Oklab nearest searches across repeated Lloyd samples

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i38 | 3643.58 | -12.31% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 1.198 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · ad1fa86

Concurrent run, up to 4 clips at once.

Share exact Oklab nearest searches across repeated Lloyd samples

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i38 | 43.99 | -35.32% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.159 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 9200cef

Concurrent run, up to 4 clips at once.

Reuse one LZW dictionary for all CLEAR segments on the winning path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i39 | 1030.93 | +1.42% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 0.805 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 9200cef

Concurrent run, up to 4 clips at once.

Reuse one LZW dictionary for all CLEAR segments on the winning path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i39 | 1048.90 | -32.77% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.621 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 9200cef

Concurrent run, up to 4 clips at once.

Reuse one LZW dictionary for all CLEAR segments on the winning path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i39 | 1740.98 | -10.96% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.708 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 9200cef

Concurrent run, up to 4 clips at once.

Reuse one LZW dictionary for all CLEAR segments on the winning path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i39 | 74.32 | -59.76% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.182 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 9200cef

Concurrent run, up to 4 clips at once.

Reuse one LZW dictionary for all CLEAR segments on the winning path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i39 | 686.62 | -30.86% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.630 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 9200cef

Concurrent run, up to 4 clips at once.

Reuse one LZW dictionary for all CLEAR segments on the winning path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i39 | 945.13 | -23.24% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.676 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 9200cef

Concurrent run, up to 4 clips at once.

Reuse one LZW dictionary for all CLEAR segments on the winning path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i39 | 3643.58 | -12.31% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 1.178 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 9200cef

Concurrent run, up to 4 clips at once.

Reuse one LZW dictionary for all CLEAR segments on the winning path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i39 | 43.99 | -35.32% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.163 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 3b327bf

Concurrent run, up to 4 clips at once.

Let opaque runs extend across matching held pixels in the lossless CLEAR search

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i40 | 1030.63 | +1.39% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 0.918 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 3b327bf

Concurrent run, up to 4 clips at once.

Let opaque runs extend across matching held pixels in the lossless CLEAR search

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i40 | 1048.79 | -32.78% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.729 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 3b327bf

Concurrent run, up to 4 clips at once.

Let opaque runs extend across matching held pixels in the lossless CLEAR search

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i40 | 1740.97 | -10.96% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.797 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 3b327bf

Concurrent run, up to 4 clips at once.

Let opaque runs extend across matching held pixels in the lossless CLEAR search

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i40 | 74.31 | -59.77% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.194 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 3b327bf

Concurrent run, up to 4 clips at once.

Let opaque runs extend across matching held pixels in the lossless CLEAR search

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i40 | 686.62 | -30.86% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.743 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 3b327bf

Concurrent run, up to 4 clips at once.

Let opaque runs extend across matching held pixels in the lossless CLEAR search

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i40 | 945.01 | -23.25% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.791 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 3b327bf

Concurrent run, up to 4 clips at once.

Let opaque runs extend across matching held pixels in the lossless CLEAR search

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i40 | 3643.54 | -12.31% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 1.350 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 3b327bf

Concurrent run, up to 4 clips at once.

Let opaque runs extend across matching held pixels in the lossless CLEAR search

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i40 | 43.86 | -35.51% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.179 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 14078.23 | -20.71% | 0.86639 | -0.82368 | 1.24936 | 1.2364 | 10.584 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 4181.70 | +9.85% | 0.28984 | -1.00162 | 0.52656 | 0.7723 | 4.393 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 7951.51 | -39.56% | 0.87747 | -0.17925 | 0.95834 | 0.7439 | 6.005 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 34565.25 | -8.69% | 1.18204 | -0.15167 | 1.29432 | 1.3075 | 9.097 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 5577.79 | -18.70% | 0.37260 | -0.13552 | 0.44000 | 1.0901 | 3.635 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 223.75 | -88.54% | 0.54721 | -0.34979 | 0.57121 | 0.0000 | 0.890 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 3945.59 | -25.48% | 0.51250 | -0.11326 | 0.73644 | 0.9564 | 4.616 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 8904.78 | +2.49% | 0.55618 | -0.72953 | 0.82008 | 1.4642 | 8.459 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 463.83 | -6.42% | 0.01384 | -0.00057 | 0.01874 | 0.0181 | 0.635 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 9380.79 | -10.61% | 0.93752 | -0.67283 | 1.20955 | 1.6883 | 3.818 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · c00bb70

Concurrent run, up to 3 clips at once.

Full verification of i40 lossless run extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| run-extension | 621.31 | -29.10% | 0.09256 | -0.01269 | 0.15939 | 0.1845 | 4.096 |

### Extended set · decision after iteration 40

i36 through i39 preserved all eight development GIFs byte for byte. i36 avoids work on duplicate frames and retains their exact delay. Comparing i36 to i37 in alternating order (two runs each), parallel global and local encodes reduced train from 2.3012 to 1.2028 s and edit from 1.3225 to 0.7354 s. Sharing exact Lloyd assignments (i38) reduced five paired mean times summed across train, elephant, orbit, wiki and sunset from 2.516 to 2.398 s, including a 15% speedup on wiki. Rejected i39 because reusing the winning dictionary allocation gave no reliable wall-time win (2.389 vs 2.429 s in the same five-clip test). i40 extended a run through matching, unchanged pixels as another mask option. It saved 733 bytes on the short clips and 13,503 bytes on the full set. Every full output decoded to the same RGB as i35.

i40 gave 9,213.73 KB / 0.55616 DSSIM ×1000 / 0.85835 flicker on the development set. FFmpeg gave 11,163.72 KB / 0.73485, lossy80 gave 10,256.62 / 0.86841 and gifski Q100 gave 10,446.26 / 0.92554.

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · dec289c

Concurrent run, up to 4 clips at once.

Double the resolution of adaptive CLEAR placement while preserving its 12288 pixel horizon

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i41 | 1029.31 | +1.26% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 1.231 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · dec289c

Concurrent run, up to 4 clips at once.

Double the resolution of adaptive CLEAR placement while preserving its 12288 pixel horizon

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i41 | 1046.80 | -32.90% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.956 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · dec289c

Concurrent run, up to 4 clips at once.

Double the resolution of adaptive CLEAR placement while preserving its 12288 pixel horizon

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i41 | 1739.25 | -11.05% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 1.010 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · dec289c

Concurrent run, up to 4 clips at once.

Double the resolution of adaptive CLEAR placement while preserving its 12288 pixel horizon

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i41 | 73.91 | -59.98% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.194 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · dec289c

Concurrent run, up to 4 clips at once.

Double the resolution of adaptive CLEAR placement while preserving its 12288 pixel horizon

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i41 | 686.12 | -30.91% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 1.055 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · dec289c

Concurrent run, up to 4 clips at once.

Double the resolution of adaptive CLEAR placement while preserving its 12288 pixel horizon

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i41 | 943.76 | -23.35% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 1.054 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · dec289c

Concurrent run, up to 4 clips at once.

Double the resolution of adaptive CLEAR placement while preserving its 12288 pixel horizon

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i41 | 3638.83 | -12.42% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 1.735 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · dec289c

Concurrent run, up to 4 clips at once.

Double the resolution of adaptive CLEAR placement while preserving its 12288 pixel horizon

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i41 | 43.82 | -35.57% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.254 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 8f57369

Concurrent run, up to 4 clips at once.

Bridge long uniform screen regions with sparse LZW segments up to 196608 pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i42 | 1029.31 | +1.26% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 1.208 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 8f57369

Concurrent run, up to 4 clips at once.

Bridge long uniform screen regions with sparse LZW segments up to 196608 pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i42 | 1046.35 | -32.93% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.952 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 8f57369

Concurrent run, up to 4 clips at once.

Bridge long uniform screen regions with sparse LZW segments up to 196608 pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i42 | 1739.25 | -11.05% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.971 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 8f57369

Concurrent run, up to 4 clips at once.

Bridge long uniform screen regions with sparse LZW segments up to 196608 pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i42 | 73.91 | -59.98% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.196 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 8f57369

Concurrent run, up to 4 clips at once.

Bridge long uniform screen regions with sparse LZW segments up to 196608 pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i42 | 686.10 | -30.91% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 1.031 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 8f57369

Concurrent run, up to 4 clips at once.

Bridge long uniform screen regions with sparse LZW segments up to 196608 pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i42 | 943.76 | -23.35% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 1.042 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 8f57369

Concurrent run, up to 4 clips at once.

Bridge long uniform screen regions with sparse LZW segments up to 196608 pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i42 | 3638.83 | -12.42% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 1.725 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 8f57369

Concurrent run, up to 4 clips at once.

Bridge long uniform screen regions with sparse LZW segments up to 196608 pixels

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i42 | 43.81 | -35.59% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.261 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 8a87cb7

Concurrent run, up to 4 clips at once.

Bypass long-prefix hashing for transparent transitions with a dedicated successor table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i43 | 1029.31 | +1.26% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 1.123 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 8a87cb7

Concurrent run, up to 4 clips at once.

Bypass long-prefix hashing for transparent transitions with a dedicated successor table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i43 | 1046.35 | -32.93% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.847 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 8a87cb7

Concurrent run, up to 4 clips at once.

Bypass long-prefix hashing for transparent transitions with a dedicated successor table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i43 | 1739.25 | -11.05% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.940 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 8a87cb7

Concurrent run, up to 4 clips at once.

Bypass long-prefix hashing for transparent transitions with a dedicated successor table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i43 | 73.91 | -59.98% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.223 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 8a87cb7

Concurrent run, up to 4 clips at once.

Bypass long-prefix hashing for transparent transitions with a dedicated successor table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i43 | 686.10 | -30.91% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.917 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 8a87cb7

Concurrent run, up to 4 clips at once.

Bypass long-prefix hashing for transparent transitions with a dedicated successor table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i43 | 943.76 | -23.35% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.942 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 8a87cb7

Concurrent run, up to 4 clips at once.

Bypass long-prefix hashing for transparent transitions with a dedicated successor table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i43 | 3638.83 | -12.42% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 1.721 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 8a87cb7

Concurrent run, up to 4 clips at once.

Bypass long-prefix hashing for transparent transitions with a dedicated successor table

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i43 | 43.81 | -35.59% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.209 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · e356567

Concurrent run, up to 4 clips at once.

Halve literal pair cache size by using four epoch bits and a 12-bit code

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i44 | 1029.31 | +1.26% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 1.096 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · e356567

Concurrent run, up to 4 clips at once.

Halve literal pair cache size by using four epoch bits and a 12-bit code

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i44 | 1046.35 | -32.93% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 0.816 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · e356567

Concurrent run, up to 4 clips at once.

Halve literal pair cache size by using four epoch bits and a 12-bit code

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i44 | 1739.25 | -11.05% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 0.905 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · e356567

Concurrent run, up to 4 clips at once.

Halve literal pair cache size by using four epoch bits and a 12-bit code

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i44 | 73.91 | -59.98% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.187 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · e356567

Concurrent run, up to 4 clips at once.

Halve literal pair cache size by using four epoch bits and a 12-bit code

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i44 | 686.10 | -30.91% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 0.882 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · e356567

Concurrent run, up to 4 clips at once.

Halve literal pair cache size by using four epoch bits and a 12-bit code

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i44 | 943.76 | -23.35% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 0.940 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · e356567

Concurrent run, up to 4 clips at once.

Halve literal pair cache size by using four epoch bits and a 12-bit code

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i44 | 3638.83 | -12.42% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 1.715 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · e356567

Concurrent run, up to 4 clips at once.

Halve literal pair cache size by using four epoch bits and a 12-bit code

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i44 | 43.81 | -35.59% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.224 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · c4bdbe4

Concurrent run, up to 4 clips at once.

Replace hashed long phrases with sparse per-prefix child lists and a dense transparency path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i45 | 1029.31 | +1.26% | 0.31623 | -0.35325 | 0.48629 | 1.0075 | 1.464 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · c4bdbe4

Concurrent run, up to 4 clips at once.

Replace hashed long phrases with sparse per-prefix child lists and a dense transparency path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i45 | 1046.35 | -32.93% | 0.64378 | -0.07360 | 0.67947 | 0.8221 | 1.179 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · c4bdbe4

Concurrent run, up to 4 clips at once.

Replace hashed long phrases with sparse per-prefix child lists and a dense transparency path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i45 | 1739.25 | -11.05% | 0.90585 | -0.10379 | 0.95586 | 1.1975 | 1.181 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · c4bdbe4

Concurrent run, up to 4 clips at once.

Replace hashed long phrases with sparse per-prefix child lists and a dense transparency path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i45 | 73.91 | -59.98% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.225 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · c4bdbe4

Concurrent run, up to 4 clips at once.

Replace hashed long phrases with sparse per-prefix child lists and a dense transparency path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i45 | 686.10 | -30.91% | 0.42085 | +0.04029 | 0.50345 | 0.8720 | 1.269 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · c4bdbe4

Concurrent run, up to 4 clips at once.

Replace hashed long phrases with sparse per-prefix child lists and a dense transparency path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i45 | 943.76 | -23.35% | 0.42318 | +0.09574 | 0.57872 | 1.2963 | 1.261 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · c4bdbe4

Concurrent run, up to 4 clips at once.

Replace hashed long phrases with sparse per-prefix child lists and a dense transparency path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i45 | 3638.83 | -12.42% | 1.10226 | -0.71253 | 1.43505 | 1.5148 | 2.266 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · c4bdbe4

Concurrent run, up to 4 clips at once.

Replace hashed long phrases with sparse per-prefix child lists and a dense transparency path

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i45 | 43.81 | -35.59% | 0.03319 | -0.02425 | 0.04650 | 0.1137 | 0.197 |

### Extended set · decision after iteration 45

i41 halves the spacing of reset candidates, saving 11,917 bytes across eight clips. i42 adds sparse long edges for compressible regions and saves another 480 bytes. All eight reconstructed frame sequences matched i40 exactly. i43 uses a dedicated direct table for transparency after a long prefix. i44 halves the pair table to 128 KiB with four generation bits. i45 tried linked lists for long phrases. All three gave the same eight files byte for byte as i42.

In separate alternating two-run comparisons on train, elephant, orbit, wiki and sunset, sums of mean elapsed seconds changed from 3.470 to 3.307 for i43, 3.342 to 3.241 for i44, and 3.256 to 3.924 for i45. Rejected i45 and restored i44. The denser search costs time relative to i38 and remains comfortably below the single-clip target.

The retained quick result is 9,201.33 KB at 0.55616 DSSIM ×1000 and 0.85835 flicker, versus FFmpeg 11,163.72 / 0.73485 / 2.53830, lossy80 10,256.62 / 0.86841 / 2.64283 and gifski Q100 10,446.26 / 0.92554 / 1.28018. Gifski Q90 is smaller at 7,513.39 / 2.70396 / 1.58002.

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 14063.05 | -20.79% | 0.86639 | -0.82368 | 1.24936 | 1.2364 | 15.368 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 4177.34 | +9.73% | 0.28984 | -1.00162 | 0.52656 | 0.7723 | 6.361 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 7926.09 | -39.75% | 0.87747 | -0.17925 | 0.95834 | 0.7439 | 8.298 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 34494.78 | -8.88% | 1.18204 | -0.15167 | 1.29432 | 1.3075 | 13.558 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 5570.64 | -18.80% | 0.37260 | -0.13552 | 0.44000 | 1.0901 | 5.034 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 222.81 | -88.59% | 0.54721 | -0.34979 | 0.57121 | 0.0000 | 1.183 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 3936.99 | -25.64% | 0.51250 | -0.11326 | 0.73644 | 0.9564 | 6.957 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 8892.88 | +2.35% | 0.55618 | -0.72953 | 0.82008 | 1.4642 | 11.837 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 460.76 | -7.04% | 0.01384 | -0.00057 | 0.01874 | 0.0181 | 0.745 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 9373.33 | -10.68% | 0.93752 | -0.67283 | 1.20955 | 1.6883 | 5.327 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r1 | 600.75 | -31.45% | 0.09256 | -0.01269 | 0.15939 | 0.1845 | 5.645 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 12941.61 | -27.11% | 1.01802 | -0.67205 | 1.50637 | 1.1621 | 15.760 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 4049.71 | +6.38% | 0.35597 | -0.93548 | 0.59177 | 0.8088 | 6.865 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 7144.93 | -45.69% | 1.08490 | +0.02818 | 1.25247 | 0.6893 | 8.190 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 31307.49 | -17.30% | 1.43054 | +0.09683 | 1.58571 | 1.1559 | 15.020 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 5112.83 | -25.47% | 0.49917 | -0.00895 | 0.63444 | 1.1124 | 5.053 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 222.07 | -88.63% | 0.55695 | -0.34004 | 0.58847 | 0.0000 | 1.280 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 3644.96 | -31.16% | 0.64074 | +0.01498 | 0.90981 | 0.9588 | 7.189 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 8701.96 | +0.15% | 0.62751 | -0.65820 | 0.94240 | 1.4808 | 12.486 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 457.87 | -7.62% | 0.01446 | +0.00006 | 0.01914 | 0.0185 | 0.961 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 8535.22 | -18.66% | 1.17750 | -0.43285 | 1.43643 | 1.5767 | 5.458 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2.5 | 592.82 | -32.35% | 0.10509 | -0.00017 | 0.17643 | 0.1846 | 5.416 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 12030.40 | -32.24% | 1.20321 | -0.48686 | 1.85941 | 1.1489 | 15.238 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 3980.17 | +4.55% | 0.39099 | -0.90047 | 0.68913 | 0.8296 | 6.636 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 6170.69 | -53.09% | 1.41702 | +0.36029 | 1.56565 | 0.7299 | 7.758 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 29384.00 | -22.38% | 1.70330 | +0.36958 | 1.87858 | 1.1031 | 15.086 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 4791.83 | -30.15% | 0.61621 | +0.10809 | 0.79768 | 1.1393 | 5.060 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 221.54 | -88.66% | 0.56553 | -0.33146 | 0.60503 | 0.0000 | 1.183 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 3446.48 | -34.90% | 0.72782 | +0.10206 | 1.02023 | 0.9709 | 6.189 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 8534.07 | -1.78% | 0.67834 | -0.60736 | 1.04221 | 1.4997 | 11.413 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 451.26 | -8.96% | 0.01572 | +0.00132 | 0.01971 | 0.0195 | 0.787 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 7923.33 | -24.50% | 1.51976 | -0.09059 | 1.79613 | 1.5724 | 5.306 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r4 | 581.31 | -33.67% | 0.11959 | +0.01433 | 0.19827 | 0.1838 | 5.130 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 10081.59 | -43.22% | 1.95878 | +0.26871 | 3.62132 | 1.1805 | 14.615 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 3000.02 | -21.20% | 0.86843 | -0.42303 | 1.38361 | 1.1118 | 6.503 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 4896.72 | -62.78% | 2.37517 | +1.31845 | 2.76136 | 0.7547 | 7.540 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 26249.95 | -30.66% | 2.45748 | +1.12377 | 2.70114 | 1.0319 | 16.044 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 4221.38 | -38.47% | 0.88253 | +0.37441 | 1.15122 | 1.1846 | 4.539 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 220.26 | -88.72% | 0.59888 | -0.29812 | 0.66392 | 0.0000 | 1.306 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 3082.48 | -41.78% | 0.93802 | +0.31227 | 1.30244 | 1.0141 | 5.854 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 7949.40 | -8.51% | 0.82697 | -0.45873 | 1.23608 | 1.5589 | 11.763 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 421.24 | -15.01% | 0.01999 | +0.00559 | 0.03006 | 0.0212 | 0.806 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 7054.86 | -32.77% | 2.47748 | +0.86713 | 2.85588 | 1.6037 | 5.234 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r8 | 548.74 | -37.38% | 0.15059 | +0.04534 | 0.24746 | 0.1831 | 4.397 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 13214.23 | -25.57% | 0.96784 | -0.72222 | 1.41080 | 1.1755 | 16.424 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 4081.08 | +7.20% | 0.33990 | -0.95156 | 0.56719 | 0.8007 | 6.819 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 7383.62 | -43.87% | 1.01037 | -0.04635 | 1.15743 | 0.6930 | 8.481 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 32274.72 | -14.74% | 1.33445 | +0.00074 | 1.44891 | 1.1887 | 16.040 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 5242.95 | -23.58% | 0.45542 | -0.05270 | 0.56265 | 1.1034 | 5.485 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 222.33 | -88.62% | 0.55343 | -0.34356 | 0.58239 | 0.0000 | 1.410 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 3726.92 | -29.61% | 0.60568 | -0.02007 | 0.87898 | 0.9564 | 6.613 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 8745.12 | +0.65% | 0.60927 | -0.67644 | 0.91884 | 1.4765 | 11.994 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 458.96 | -7.40% | 0.01412 | -0.00029 | 0.01887 | 0.0182 | 0.867 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 8818.90 | -15.96% | 1.07494 | -0.53541 | 1.33887 | 1.5987 | 5.353 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r2 | 595.48 | -32.05% | 0.09902 | -0.00623 | 0.16802 | 0.1842 | 5.293 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 14635.23 | -17.57% | 0.82388 | -0.86618 | 1.19935 | 1.3107 | 17.343 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 4254.06 | +11.75% | 0.25503 | -1.03643 | 0.50103 | 0.7456 | 7.180 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 8288.38 | -37.00% | 0.81873 | -0.23800 | 0.86363 | 0.8225 | 9.098 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 35043.24 | -7.43% | 1.14361 | -0.19010 | 1.25610 | 1.4085 | 15.237 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 5794.43 | -15.54% | 0.32760 | -0.18052 | 0.38290 | 1.0875 | 5.649 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 222.97 | -88.58% | 0.54532 | -0.35168 | 0.56817 | 0.0000 | 1.298 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 4082.63 | -22.89% | 0.46903 | -0.15673 | 0.70695 | 0.9661 | 7.428 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 9005.13 | +3.64% | 0.51326 | -0.77245 | 0.76708 | 1.4488 | 13.153 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 459.69 | -7.26% | 0.01367 | -0.00074 | 0.01863 | 0.0182 | 0.949 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 9586.40 | -8.65% | 0.89997 | -0.71039 | 1.17675 | 1.8025 | 5.837 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 83c3747

Concurrent run, up to 4 clips at once.

Retained build after iteration 45 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| final-r0.5 | 594.28 | -32.19% | 0.08122 | -0.02403 | 0.14639 | 0.1789 | 6.343 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 83c3747

Single full 480p default encode with no concurrent benchmarking

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| isolated-r1 | 34494.78 | -8.88% | 1.18204 | -0.15167 | 1.29432 | 1.3075 | 9.453 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 83c3747

Single full 480p default encode with no concurrent benchmarking

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| isolated-r1 | 14063.05 | -20.79% | 0.86639 | -0.82368 | 1.24936 | 1.2364 | 11.458 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · ad32bd5

Concurrent run, up to 4 clips at once.

Bound temporal reuse by the largest possible motion discount and validate video stream metadata

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i46 | 1028.68 | +1.20% | 0.31623 | -0.35325 | 0.48390 | 1.0066 | 1.100 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · ad32bd5

Concurrent run, up to 4 clips at once.

Bound temporal reuse by the largest possible motion discount and validate video stream metadata

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i46 | 1046.39 | -32.93% | 0.64372 | -0.07366 | 0.67950 | 0.8221 | 0.822 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · ad32bd5

Concurrent run, up to 4 clips at once.

Bound temporal reuse by the largest possible motion discount and validate video stream metadata

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i46 | 1739.33 | -11.04% | 0.90585 | -0.10379 | 0.95583 | 1.1975 | 0.908 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · ad32bd5

Concurrent run, up to 4 clips at once.

Bound temporal reuse by the largest possible motion discount and validate video stream metadata

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i46 | 73.91 | -59.98% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.193 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · ad32bd5

Concurrent run, up to 4 clips at once.

Bound temporal reuse by the largest possible motion discount and validate video stream metadata

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i46 | 686.12 | -30.91% | 0.42193 | +0.04137 | 0.50486 | 0.8721 | 0.892 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · ad32bd5

Concurrent run, up to 4 clips at once.

Bound temporal reuse by the largest possible motion discount and validate video stream metadata

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i46 | 943.85 | -23.34% | 0.42557 | +0.09814 | 0.57784 | 1.2983 | 0.947 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · ad32bd5

Concurrent run, up to 4 clips at once.

Bound temporal reuse by the largest possible motion discount and validate video stream metadata

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i46 | 3638.86 | -12.42% | 1.10224 | -0.71255 | 1.43505 | 1.5150 | 1.728 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · ad32bd5

Concurrent run, up to 4 clips at once.

Bound temporal reuse by the largest possible motion discount and validate video stream metadata

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i46 | 43.71 | -35.72% | 0.03298 | -0.02446 | 0.04532 | 0.1126 | 0.211 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 4f85a7e

Concurrent run, up to 4 clips at once.

Price refined bounds before emitting descriptors and encode unchanged local frames with a global transparent pixel

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i47 | 1028.68 | +1.20% | 0.31623 | -0.35325 | 0.48390 | 1.0066 | 1.336 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 4f85a7e

Concurrent run, up to 4 clips at once.

Price refined bounds before emitting descriptors and encode unchanged local frames with a global transparent pixel

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i47 | 1046.39 | -32.93% | 0.64372 | -0.07366 | 0.67950 | 0.8221 | 1.026 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 4f85a7e

Concurrent run, up to 4 clips at once.

Price refined bounds before emitting descriptors and encode unchanged local frames with a global transparent pixel

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i47 | 1739.33 | -11.04% | 0.90585 | -0.10379 | 0.95583 | 1.1975 | 1.166 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 4f85a7e

Concurrent run, up to 4 clips at once.

Price refined bounds before emitting descriptors and encode unchanged local frames with a global transparent pixel

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i47 | 73.91 | -59.98% | 0.60395 | -0.29810 | 0.62301 | 0.0428 | 0.217 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 4f85a7e

Concurrent run, up to 4 clips at once.

Price refined bounds before emitting descriptors and encode unchanged local frames with a global transparent pixel

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i47 | 686.12 | -30.91% | 0.42193 | +0.04137 | 0.50486 | 0.8721 | 1.097 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 4f85a7e

Concurrent run, up to 4 clips at once.

Price refined bounds before emitting descriptors and encode unchanged local frames with a global transparent pixel

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i47 | 943.85 | -23.34% | 0.42557 | +0.09814 | 0.57784 | 1.2983 | 0.962 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 4f85a7e

Concurrent run, up to 4 clips at once.

Price refined bounds before emitting descriptors and encode unchanged local frames with a global transparent pixel

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i47 | 3638.86 | -12.42% | 1.10224 | -0.71255 | 1.43505 | 1.5150 | 1.717 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 4f85a7e

Concurrent run, up to 4 clips at once.

Price refined bounds before emitting descriptors and encode unchanged local frames with a global transparent pixel

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i47 | 43.45 | -36.11% | 0.03298 | -0.02447 | 0.04531 | 0.1127 | 0.223 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 0efb653

Concurrent run, up to 4 clips at once.

Favor transparent continuations on ties and bypass lossy parsing at zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i48 | 1012.40 | -0.40% | 0.31673 | -0.35275 | 0.49445 | 1.0073 | 1.121 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 0efb653

Concurrent run, up to 4 clips at once.

Favor transparent continuations on ties and bypass lossy parsing at zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i48 | 962.92 | -38.28% | 0.70051 | -0.01687 | 0.75991 | 0.7942 | 0.861 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 0efb653

Concurrent run, up to 4 clips at once.

Favor transparent continuations on ties and bypass lossy parsing at zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i48 | 1629.49 | -16.66% | 0.94943 | -0.06021 | 1.00680 | 1.1698 | 0.914 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 0efb653

Concurrent run, up to 4 clips at once.

Favor transparent continuations on ties and bypass lossy parsing at zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i48 | 73.49 | -60.21% | 0.60604 | -0.29601 | 0.62597 | 0.0416 | 0.181 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 0efb653

Concurrent run, up to 4 clips at once.

Favor transparent continuations on ties and bypass lossy parsing at zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i48 | 675.26 | -32.00% | 0.42652 | +0.04596 | 0.50813 | 0.8700 | 0.914 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 0efb653

Concurrent run, up to 4 clips at once.

Favor transparent continuations on ties and bypass lossy parsing at zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i48 | 920.87 | -25.21% | 0.42420 | +0.09677 | 0.57188 | 1.2967 | 0.952 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 0efb653

Concurrent run, up to 4 clips at once.

Favor transparent continuations on ties and bypass lossy parsing at zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i48 | 3583.60 | -13.75% | 1.11412 | -0.70068 | 1.43505 | 1.4952 | 1.701 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 0efb653

Concurrent run, up to 4 clips at once.

Favor transparent continuations on ties and bypass lossy parsing at zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i48 | 40.36 | -40.65% | 0.03306 | -0.02439 | 0.04600 | 0.1127 | 0.183 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 027aecb

Concurrent run, up to 4 clips at once.

Stratify frame and palette samples with multiply-high offsets and give lightness all sixteen bins

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i49 | 985.54 | -3.04% | 0.34194 | -0.32754 | 0.62346 | 1.0186 | 1.129 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 027aecb

Concurrent run, up to 4 clips at once.

Stratify frame and palette samples with multiply-high offsets and give lightness all sixteen bins

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i49 | 967.98 | -37.96% | 0.68918 | -0.02820 | 0.74410 | 0.7900 | 0.923 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 027aecb

Concurrent run, up to 4 clips at once.

Stratify frame and palette samples with multiply-high offsets and give lightness all sixteen bins

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i49 | 1637.24 | -16.26% | 0.93631 | -0.07333 | 0.99901 | 1.2271 | 0.980 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 027aecb

Concurrent run, up to 4 clips at once.

Stratify frame and palette samples with multiply-high offsets and give lightness all sixteen bins

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i49 | 72.24 | -60.89% | 0.57869 | -0.32336 | 0.59957 | 0.0451 | 0.249 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 027aecb

Concurrent run, up to 4 clips at once.

Stratify frame and palette samples with multiply-high offsets and give lightness all sixteen bins

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i49 | 673.71 | -32.16% | 0.42133 | +0.04077 | 0.48805 | 0.8695 | 0.945 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 027aecb

Concurrent run, up to 4 clips at once.

Stratify frame and palette samples with multiply-high offsets and give lightness all sixteen bins

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i49 | 920.37 | -25.25% | 0.42596 | +0.09853 | 0.60032 | 1.2981 | 0.943 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 027aecb

Concurrent run, up to 4 clips at once.

Stratify frame and palette samples with multiply-high offsets and give lightness all sixteen bins

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i49 | 3635.09 | -12.51% | 1.04096 | -0.77384 | 1.22063 | 1.4278 | 1.729 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 027aecb

Concurrent run, up to 4 clips at once.

Stratify frame and palette samples with multiply-high offsets and give lightness all sixteen bins

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i49 | 39.50 | -41.92% | 0.03325 | -0.02420 | 0.04465 | 0.1123 | 0.146 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · ce56eec

Concurrent run, up to 4 clips at once.

Use an identical clip-calibrated price of a bit in every shot and partition including zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i50 | 941.02 | -7.42% | 0.38190 | -0.28758 | 0.62512 | 1.0424 | 1.087 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · ce56eec

Concurrent run, up to 4 clips at once.

Use an identical clip-calibrated price of a bit in every shot and partition including zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i50 | 967.98 | -37.96% | 0.68918 | -0.02820 | 0.74410 | 0.7900 | 0.842 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · ce56eec

Concurrent run, up to 4 clips at once.

Use an identical clip-calibrated price of a bit in every shot and partition including zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i50 | 1637.24 | -16.26% | 0.93631 | -0.07333 | 0.99901 | 1.2271 | 0.907 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · ce56eec

Concurrent run, up to 4 clips at once.

Use an identical clip-calibrated price of a bit in every shot and partition including zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i50 | 72.24 | -60.89% | 0.57869 | -0.32336 | 0.59957 | 0.0451 | 0.192 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · ce56eec

Concurrent run, up to 4 clips at once.

Use an identical clip-calibrated price of a bit in every shot and partition including zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i50 | 673.71 | -32.16% | 0.42133 | +0.04077 | 0.48805 | 0.8695 | 0.888 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · ce56eec

Concurrent run, up to 4 clips at once.

Use an identical clip-calibrated price of a bit in every shot and partition including zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i50 | 920.37 | -25.25% | 0.42596 | +0.09853 | 0.60032 | 1.2981 | 0.920 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · ce56eec

Concurrent run, up to 4 clips at once.

Use an identical clip-calibrated price of a bit in every shot and partition including zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i50 | 3587.29 | -13.66% | 1.06936 | -0.74544 | 1.23594 | 1.3787 | 1.736 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · ce56eec

Concurrent run, up to 4 clips at once.

Use an identical clip-calibrated price of a bit in every shot and partition including zero rate

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i50 | 39.50 | -41.92% | 0.03325 | -0.02420 | 0.04465 | 0.1123 | 0.169 |

### Review · decision after iteration 50

The retained pre-review build was i44. i46 fixes an invalid early exit. The maximum discount is the smaller of half the initial penalty and 0.24 × source motion error / (1 + source motion error), since the candidate motion residual is nonnegative. Its tiny measured difference does not establish visible trails. i47 reprices the cropped candidate and emits a 25-byte timed hold without a local table. i48 favors transparent ties and bypasses the lossy pass at zero rate. The tie changes subsequent phrase choices as well as the original symbol. i49 removes the low-bit periodicity and fixed-column sampling and fills all 16 lightness bins. Short final hard cuts remain eligible because they may carry an entirely new palette. Drift still requires eight trailing frames. i50 calibrates the price of a bit from the whole clip including the partition comparison, with no positive offset at zero.

The eight development clips gave 8,839.36 KB / 0.56700 DSSIM ×1000 / 0.84540 flicker. This compares with i44 at 9,201.33 / 0.55616 / 0.85835, FFmpeg at 11,163.72 / 0.73485, lossy80 at 10,256.62 / 0.86841 and gifski Q100 at 10,446.26 / 0.92554.

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · f47f2b2

Concurrent run, up to 4 clips at once.

Preserve all colors for up to 255 distinct RGB values and refill duplicate or empty palette slots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i51 | 941.02 | -7.42% | 0.38190 | -0.28758 | 0.62512 | 1.0424 | 1.514 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · f47f2b2

Concurrent run, up to 4 clips at once.

Preserve all colors for up to 255 distinct RGB values and refill duplicate or empty palette slots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i51 | 967.98 | -37.96% | 0.68918 | -0.02820 | 0.74410 | 0.7900 | 1.191 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · f47f2b2

Concurrent run, up to 4 clips at once.

Preserve all colors for up to 255 distinct RGB values and refill duplicate or empty palette slots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i51 | 1637.24 | -16.26% | 0.93631 | -0.07333 | 0.99901 | 1.2271 | 1.300 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · f47f2b2

Concurrent run, up to 4 clips at once.

Preserve all colors for up to 255 distinct RGB values and refill duplicate or empty palette slots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i51 | 72.24 | -60.89% | 0.57869 | -0.32336 | 0.59957 | 0.0451 | 0.220 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · f47f2b2

Concurrent run, up to 4 clips at once.

Preserve all colors for up to 255 distinct RGB values and refill duplicate or empty palette slots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i51 | 673.71 | -32.16% | 0.42133 | +0.04077 | 0.48805 | 0.8695 | 1.318 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · f47f2b2

Concurrent run, up to 4 clips at once.

Preserve all colors for up to 255 distinct RGB values and refill duplicate or empty palette slots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i51 | 920.37 | -25.25% | 0.42596 | +0.09853 | 0.60032 | 1.2981 | 1.109 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · f47f2b2

Concurrent run, up to 4 clips at once.

Preserve all colors for up to 255 distinct RGB values and refill duplicate or empty palette slots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i51 | 3587.29 | -13.66% | 1.06936 | -0.74544 | 1.23594 | 1.3787 | 2.044 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · f47f2b2

Concurrent run, up to 4 clips at once.

Preserve all colors for up to 255 distinct RGB values and refill duplicate or empty palette slots

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i51 | 39.50 | -41.92% | 0.03325 | -0.02420 | 0.04465 | 0.1123 | 0.189 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · ce56eec

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r0.5 | 4108.41 | +7.92% | 0.29618 | -0.99528 | 0.50922 | 0.7841 | 5.028 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · ce56eec

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r0.5 | 8713.31 | +0.28% | 0.56085 | -0.72486 | 0.84992 | 1.4589 | 9.818 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · ce56eec

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r1 | 3918.45 | +2.93% | 0.34626 | -0.94519 | 0.56730 | 0.8097 | 4.997 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · ce56eec

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r1 | 8493.78 | -2.25% | 0.61081 | -0.67490 | 0.94231 | 1.4693 | 9.681 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · ce56eec

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r2 | 3700.51 | -2.79% | 0.40228 | -0.88918 | 0.69574 | 0.8393 | 4.875 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · ce56eec

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r2 | 7977.56 | -8.19% | 0.68414 | -0.60156 | 1.11132 | 1.5007 | 9.501 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · ce56eec

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r4 | 3453.56 | -9.28% | 0.50015 | -0.79130 | 0.95119 | 0.8904 | 5.202 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · ce56eec

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r4 | 7343.22 | -15.49% | 0.82930 | -0.45640 | 1.34559 | 1.5765 | 10.254 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · f47f2b2

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r8 | 3038.67 | -20.18% | 0.69480 | -0.59666 | 1.31792 | 0.9636 | 4.594 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · f47f2b2

Concurrent run, up to 2 clips at once.

Edit and surf with common bit cost, encoder ce56eec --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| mix50-r8 | 6390.39 | -26.45% | 1.12505 | -0.16066 | 1.79847 | 1.6880 | 8.893 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 0bc9bdc

Concurrent run, up to 4 clips at once.

Reduce palette training frequency to square-root counts on majority-color backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i52 | 941.02 | -7.42% | 0.38190 | -0.28758 | 0.62512 | 1.0424 | 1.085 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 0bc9bdc

Concurrent run, up to 4 clips at once.

Reduce palette training frequency to square-root counts on majority-color backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i52 | 967.98 | -37.96% | 0.68918 | -0.02820 | 0.74410 | 0.7900 | 0.832 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 0bc9bdc

Concurrent run, up to 4 clips at once.

Reduce palette training frequency to square-root counts on majority-color backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i52 | 1637.24 | -16.26% | 0.93631 | -0.07333 | 0.99901 | 1.2271 | 0.938 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 0bc9bdc

Concurrent run, up to 4 clips at once.

Reduce palette training frequency to square-root counts on majority-color backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i52 | 72.24 | -60.89% | 0.57869 | -0.32336 | 0.59957 | 0.0451 | 0.187 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 0bc9bdc

Concurrent run, up to 4 clips at once.

Reduce palette training frequency to square-root counts on majority-color backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i52 | 673.71 | -32.16% | 0.42133 | +0.04077 | 0.48805 | 0.8695 | 0.919 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 0bc9bdc

Concurrent run, up to 4 clips at once.

Reduce palette training frequency to square-root counts on majority-color backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i52 | 920.37 | -25.25% | 0.42596 | +0.09853 | 0.60032 | 1.2981 | 0.930 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 0bc9bdc

Concurrent run, up to 4 clips at once.

Reduce palette training frequency to square-root counts on majority-color backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i52 | 3587.29 | -13.66% | 1.06936 | -0.74544 | 1.23594 | 1.3787 | 1.780 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 0bc9bdc

Concurrent run, up to 4 clips at once.

Reduce palette training frequency to square-root counts on majority-color backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i52 | 35.27 | -48.14% | 0.05904 | +0.00160 | 0.09086 | 0.1199 | 0.124 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 0bc9bdc

Full screen test using i51

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| wiki51 | 557.41 | -36.39% | 0.09299 | -0.01227 | 0.15956 | 0.1962 | 4.054 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 0bc9bdc

Full screen test using i52

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| wiki52 | 483.07 | -44.88% | 0.16669 | +0.06144 | 0.26132 | 0.1927 | 3.069 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · c9994e6

Concurrent run, up to 4 clips at once.

Lock frequent exact screen colors and increase lightness resolution on flat backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i53 | 941.02 | -7.42% | 0.38190 | -0.28758 | 0.62512 | 1.0424 | 1.113 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · c9994e6

Concurrent run, up to 4 clips at once.

Lock frequent exact screen colors and increase lightness resolution on flat backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i53 | 967.98 | -37.96% | 0.68918 | -0.02820 | 0.74410 | 0.7900 | 0.837 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · c9994e6

Concurrent run, up to 4 clips at once.

Lock frequent exact screen colors and increase lightness resolution on flat backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i53 | 1637.24 | -16.26% | 0.93631 | -0.07333 | 0.99901 | 1.2271 | 0.925 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · c9994e6

Concurrent run, up to 4 clips at once.

Lock frequent exact screen colors and increase lightness resolution on flat backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i53 | 72.24 | -60.89% | 0.57869 | -0.32336 | 0.59957 | 0.0451 | 0.200 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · c9994e6

Concurrent run, up to 4 clips at once.

Lock frequent exact screen colors and increase lightness resolution on flat backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i53 | 673.71 | -32.16% | 0.42133 | +0.04077 | 0.48805 | 0.8695 | 0.950 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · c9994e6

Concurrent run, up to 4 clips at once.

Lock frequent exact screen colors and increase lightness resolution on flat backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i53 | 920.37 | -25.25% | 0.42596 | +0.09853 | 0.60032 | 1.2981 | 0.987 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · c9994e6

Concurrent run, up to 4 clips at once.

Lock frequent exact screen colors and increase lightness resolution on flat backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i53 | 3587.29 | -13.66% | 1.06936 | -0.74544 | 1.23594 | 1.3787 | 1.780 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · c9994e6

Concurrent run, up to 4 clips at once.

Lock frequent exact screen colors and increase lightness resolution on flat backgrounds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i53 | 39.81 | -41.46% | 0.04164 | -0.01581 | 0.06206 | 0.1154 | 0.199 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · c9994e6

Isolate the screen error floor on i51 --rate 0.1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| wiki51-low | 577.53 | -34.10% | 0.07832 | -0.02693 | 0.13257 | 0.1942 | 4.297 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · c9994e6

Full screen test using i53

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| wiki53 | 565.18 | -35.51% | 0.10288 | -0.00238 | 0.16051 | 0.1806 | 4.157 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · fbe5797

Concurrent run, up to 4 clips at once.

Diffuse in alternating scan directions and measure edge activity on four neighbors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i54 | 931.93 | -8.32% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 1.158 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · fbe5797

Concurrent run, up to 4 clips at once.

Diffuse in alternating scan directions and measure edge activity on four neighbors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i54 | 960.76 | -38.42% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.850 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · fbe5797

Concurrent run, up to 4 clips at once.

Diffuse in alternating scan directions and measure edge activity on four neighbors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i54 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.953 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · fbe5797

Concurrent run, up to 4 clips at once.

Diffuse in alternating scan directions and measure edge activity on four neighbors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i54 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.211 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · fbe5797

Concurrent run, up to 4 clips at once.

Diffuse in alternating scan directions and measure edge activity on four neighbors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i54 | 668.12 | -32.72% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.936 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · fbe5797

Concurrent run, up to 4 clips at once.

Diffuse in alternating scan directions and measure edge activity on four neighbors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i54 | 911.96 | -25.93% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.941 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · fbe5797

Concurrent run, up to 4 clips at once.

Diffuse in alternating scan directions and measure edge activity on four neighbors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i54 | 3566.43 | -14.16% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.747 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · fbe5797

Concurrent run, up to 4 clips at once.

Diffuse in alternating scan directions and measure edge activity on four neighbors

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i54 | 37.49 | -44.88% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.167 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · fbe5797

Full screen test using i54

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| wiki54 | 532.95 | -39.18% | 0.09445 | -0.01080 | 0.16489 | 0.1962 | 4.068 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 5b76ce8

Concurrent run, up to 4 clips at once.

Split sampled Oklab clusters along a principal axis estimated with three power iterations

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i55 | 931.93 | -8.32% | 0.38800 | -0.28148 | 0.66510 | 1.0465 | 1.113 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 5b76ce8

Concurrent run, up to 4 clips at once.

Split sampled Oklab clusters along a principal axis estimated with three power iterations

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i55 | 966.70 | -38.04% | 0.71696 | -0.00042 | 0.78078 | 0.7892 | 0.867 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 5b76ce8

Concurrent run, up to 4 clips at once.

Split sampled Oklab clusters along a principal axis estimated with three power iterations

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i55 | 1630.95 | -16.59% | 0.95109 | -0.05855 | 1.01758 | 1.1915 | 0.950 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 5b76ce8

Concurrent run, up to 4 clips at once.

Split sampled Oklab clusters along a principal axis estimated with three power iterations

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i55 | 73.00 | -60.48% | 0.58873 | -0.31332 | 0.60677 | 0.0464 | 0.218 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 5b76ce8

Concurrent run, up to 4 clips at once.

Split sampled Oklab clusters along a principal axis estimated with three power iterations

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i55 | 671.01 | -32.43% | 0.42074 | +0.04018 | 0.47201 | 0.8603 | 0.911 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 5b76ce8

Concurrent run, up to 4 clips at once.

Split sampled Oklab clusters along a principal axis estimated with three power iterations

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i55 | 909.75 | -26.11% | 0.43016 | +0.10273 | 0.59245 | 1.2758 | 0.932 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 5b76ce8

Concurrent run, up to 4 clips at once.

Split sampled Oklab clusters along a principal axis estimated with three power iterations

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i55 | 3572.76 | -14.01% | 1.06833 | -0.74647 | 1.20105 | 1.3603 | 1.762 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 5b76ce8

Concurrent run, up to 4 clips at once.

Split sampled Oklab clusters along a principal axis estimated with three power iterations

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i55 | 37.07 | -45.49% | 0.03428 | -0.02317 | 0.04985 | 0.1119 | 0.169 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 5b76ce8

Full screen test using i55

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| wiki55 | 564.58 | -35.58% | 0.09237 | -0.01288 | 0.17414 | 0.1768 | 4.226 |

### Review · decision after iteration 55

i50 shrank the edit from 4,108 to 3,454 KB between rates 0.5 and 4, compared with 4,254 to 3,980 KB on i44. The derivative and sampling changes were also active. This is a 15.9% reduction versus 6.4%, with mean DSSIM ×1000 at rate 4 rising from 0.391 to 0.500. Separate saved binaries are named in the mix and wiki notes. Section hashes are the harness checkout at test time.

i51 kept the same eight measured scores and made low-color fixtures exact, including a single rare blue pixel. On full wiki, square-root sampling (i52) gave 483 KB / 0.16669 against i51 at 557 KB / 0.09299. Pinning frequent colors with extra lightness weight (i53) yielded 565 KB / 0.10288. Rejected both. Serpentine diffusion with four-neighbor activity (i54) gave 533 KB / 0.09445. Principal axes (i55) increased aggregate bytes and DSSIM for a small flicker benefit. Keep i54 as the comparison point for lossless work.

i54 totaled 8,783.96 KB / 0.56937 DSSIM ×1000 / 0.84221 flicker across the eight development excerpts. FFmpeg had 11,163.72 / 0.73485, lossy80 10,256.62 / 0.86841 and gifski Q100 10,446.26 / 0.92554.

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 5fb4a86

Concurrent run, up to 4 clips at once.

Reuse packing dictionary, tag transparent transitions and skip masks equal through the first failed extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i56 | 931.93 | -8.32% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 1.097 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 5fb4a86

Concurrent run, up to 4 clips at once.

Reuse packing dictionary, tag transparent transitions and skip masks equal through the first failed extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i56 | 960.76 | -38.42% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.826 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 5fb4a86

Concurrent run, up to 4 clips at once.

Reuse packing dictionary, tag transparent transitions and skip masks equal through the first failed extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i56 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.924 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 5fb4a86

Concurrent run, up to 4 clips at once.

Reuse packing dictionary, tag transparent transitions and skip masks equal through the first failed extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i56 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.186 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 5fb4a86

Concurrent run, up to 4 clips at once.

Reuse packing dictionary, tag transparent transitions and skip masks equal through the first failed extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i56 | 668.12 | -32.72% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.932 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 5fb4a86

Concurrent run, up to 4 clips at once.

Reuse packing dictionary, tag transparent transitions and skip masks equal through the first failed extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i56 | 911.96 | -25.93% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.955 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 5fb4a86

Concurrent run, up to 4 clips at once.

Reuse packing dictionary, tag transparent transitions and skip masks equal through the first failed extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i56 | 3566.43 | -14.16% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.738 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 5fb4a86

Concurrent run, up to 4 clips at once.

Reuse packing dictionary, tag transparent transitions and skip masks equal through the first failed extension

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i56 | 37.49 | -44.88% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.191 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · cb76ecd

Concurrent run, up to 4 clips at once.

Compact k-d nodes, seed the search with the canvas bound and omit unused Lloyd moments

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i57 | 931.93 | -8.32% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 1.099 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · cb76ecd

Concurrent run, up to 4 clips at once.

Compact k-d nodes, seed the search with the canvas bound and omit unused Lloyd moments

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i57 | 960.76 | -38.42% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.818 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · cb76ecd

Concurrent run, up to 4 clips at once.

Compact k-d nodes, seed the search with the canvas bound and omit unused Lloyd moments

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i57 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.903 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · cb76ecd

Concurrent run, up to 4 clips at once.

Compact k-d nodes, seed the search with the canvas bound and omit unused Lloyd moments

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i57 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.181 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · cb76ecd

Concurrent run, up to 4 clips at once.

Compact k-d nodes, seed the search with the canvas bound and omit unused Lloyd moments

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i57 | 668.12 | -32.72% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.930 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · cb76ecd

Concurrent run, up to 4 clips at once.

Compact k-d nodes, seed the search with the canvas bound and omit unused Lloyd moments

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i57 | 911.96 | -25.93% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.935 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · cb76ecd

Concurrent run, up to 4 clips at once.

Compact k-d nodes, seed the search with the canvas bound and omit unused Lloyd moments

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i57 | 3566.43 | -14.16% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.727 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · cb76ecd

Concurrent run, up to 4 clips at once.

Compact k-d nodes, seed the search with the canvas bound and omit unused Lloyd moments

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i57 | 37.49 | -44.88% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.167 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 542ae30

Concurrent run, up to 4 clips at once.

Pipeline finalized frames into a bounded persistent lossless compression pool with ordered emission

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i58 | 931.93 | -8.32% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 0.877 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 542ae30

Concurrent run, up to 4 clips at once.

Pipeline finalized frames into a bounded persistent lossless compression pool with ordered emission

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i58 | 960.76 | -38.42% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.669 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 542ae30

Concurrent run, up to 4 clips at once.

Pipeline finalized frames into a bounded persistent lossless compression pool with ordered emission

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i58 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.786 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 542ae30

Concurrent run, up to 4 clips at once.

Pipeline finalized frames into a bounded persistent lossless compression pool with ordered emission

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i58 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.265 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 542ae30

Concurrent run, up to 4 clips at once.

Pipeline finalized frames into a bounded persistent lossless compression pool with ordered emission

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i58 | 668.12 | -32.72% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.479 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 542ae30

Concurrent run, up to 4 clips at once.

Pipeline finalized frames into a bounded persistent lossless compression pool with ordered emission

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i58 | 911.96 | -25.93% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.608 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 542ae30

Concurrent run, up to 4 clips at once.

Pipeline finalized frames into a bounded persistent lossless compression pool with ordered emission

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i58 | 3566.43 | -14.16% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.166 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 542ae30

Concurrent run, up to 4 clips at once.

Pipeline finalized frames into a bounded persistent lossless compression pool with ordered emission

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i58 | 37.49 | -44.88% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.114 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · c95238c

Concurrent run, up to 4 clips at once.

Allow adaptive edges to defer CLEAR and charge each frozen miss twelve bits

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i59 | 930.15 | -8.49% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 1.090 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · c95238c

Concurrent run, up to 4 clips at once.

Allow adaptive edges to defer CLEAR and charge each frozen miss twelve bits

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i59 | 960.22 | -38.45% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.628 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · c95238c

Concurrent run, up to 4 clips at once.

Allow adaptive edges to defer CLEAR and charge each frozen miss twelve bits

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i59 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 1.017 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · c95238c

Concurrent run, up to 4 clips at once.

Allow adaptive edges to defer CLEAR and charge each frozen miss twelve bits

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i59 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.210 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · c95238c

Concurrent run, up to 4 clips at once.

Allow adaptive edges to defer CLEAR and charge each frozen miss twelve bits

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i59 | 668.04 | -32.73% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.640 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · c95238c

Concurrent run, up to 4 clips at once.

Allow adaptive edges to defer CLEAR and charge each frozen miss twelve bits

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i59 | 909.65 | -26.12% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.505 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · c95238c

Concurrent run, up to 4 clips at once.

Allow adaptive edges to defer CLEAR and charge each frozen miss twelve bits

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i59 | 3563.95 | -14.22% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.200 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · c95238c

Concurrent run, up to 4 clips at once.

Allow adaptive edges to defer CLEAR and charge each frozen miss twelve bits

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i59 | 37.45 | -44.94% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.086 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 9e5d051

Concurrent run, up to 4 clips at once.

Follow available LZW continuations through unchanged pixels using an equivalent repaint mask

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i60 | 930.11 | -8.50% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 1.032 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 9e5d051

Concurrent run, up to 4 clips at once.

Follow available LZW continuations through unchanged pixels using an equivalent repaint mask

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i60 | 960.22 | -38.45% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.785 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 9e5d051

Concurrent run, up to 4 clips at once.

Follow available LZW continuations through unchanged pixels using an equivalent repaint mask

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i60 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.972 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 9e5d051

Concurrent run, up to 4 clips at once.

Follow available LZW continuations through unchanged pixels using an equivalent repaint mask

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i60 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.232 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 9e5d051

Concurrent run, up to 4 clips at once.

Follow available LZW continuations through unchanged pixels using an equivalent repaint mask

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i60 | 668.02 | -32.73% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.608 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 9e5d051

Concurrent run, up to 4 clips at once.

Follow available LZW continuations through unchanged pixels using an equivalent repaint mask

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i60 | 909.58 | -26.12% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.692 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 9e5d051

Concurrent run, up to 4 clips at once.

Follow available LZW continuations through unchanged pixels using an equivalent repaint mask

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i60 | 3563.95 | -14.22% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.310 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 9e5d051

Concurrent run, up to 4 clips at once.

Follow available LZW continuations through unchanged pixels using an equivalent repaint mask

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i60 | 37.45 | -44.94% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.110 |

### Review · decision after iteration 60

i56 through i58 preserved all eight i54 GIFs byte for byte. Five paired, alternating timings (two encodes per build on train, elephant, orbit, wiki and sunset) summed to 3.268 s before and after i56. i57 changed 3.246 s to 3.248 s. The smaller nodes and reduced clearing and allocation work remain for their lower memory costs. i58 moves the lossless pass to persistent workers with bounded outstanding rectangles and ordered results. This reduced the paired sum from 3.220 to 1.930 s. i59 charges each emission after dictionary saturation 12 bits and lets the segmented optimizer defer CLEAR. This saved 7,227 bytes without changing a decoded pixel. Rejected the extra dictionary-aware repaint mask i60 because it gained only 124 bytes and increased elapsed time.

i59 totaled 8,776.73 KB / 0.56937 DSSIM ×1000 / 0.84221 flicker on the short clips. FFmpeg had 11,163.72 / 0.73485, lossy80 10,256.62 / 0.86841 and gifski Q100 10,446.26 / 0.92554.

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · a61fbc9

Concurrent run, up to 4 clips at once.

Remap selected LZW phrases into compact local and low-color global palettes without changing parsing

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i61 | 930.15 | -8.49% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 0.994 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · a61fbc9

Concurrent run, up to 4 clips at once.

Remap selected LZW phrases into compact local and low-color global palettes without changing parsing

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i61 | 960.22 | -38.45% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.640 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · a61fbc9

Concurrent run, up to 4 clips at once.

Remap selected LZW phrases into compact local and low-color global palettes without changing parsing

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i61 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.970 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · a61fbc9

Concurrent run, up to 4 clips at once.

Remap selected LZW phrases into compact local and low-color global palettes without changing parsing

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i61 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.202 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · a61fbc9

Concurrent run, up to 4 clips at once.

Remap selected LZW phrases into compact local and low-color global palettes without changing parsing

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i61 | 668.04 | -32.73% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.577 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · a61fbc9

Concurrent run, up to 4 clips at once.

Remap selected LZW phrases into compact local and low-color global palettes without changing parsing

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i61 | 909.65 | -26.12% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.569 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · a61fbc9

Concurrent run, up to 4 clips at once.

Remap selected LZW phrases into compact local and low-color global palettes without changing parsing

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i61 | 3563.95 | -14.22% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.202 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · a61fbc9

Concurrent run, up to 4 clips at once.

Remap selected LZW phrases into compact local and low-color global palettes without changing parsing

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i61 | 37.45 | -44.94% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.093 |

### full · palette-cut.mkv (239ffa5836a0) · 224×120, 28 frames · a61fbc9

Concurrent run, up to 2 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 621.54 | +0.00% | 0.23553 | +0.00000 | 0.30720 | 0.0000 | 0.048 |
| lossy80-256-sierra2_4a | 613.98 | -1.22% | 0.23849 | +0.00296 | 0.30720 | 0.0000 | 0.121 |
| ff-128-sierra2_4a | 566.30 | -8.89% | 0.98322 | +0.74768 | 1.32916 | 0.0000 | 0.079 |
| lossy80-128-sierra2_4a | 548.89 | -11.69% | 0.98369 | +0.74815 | 1.33136 | 0.0000 | 0.192 |
| ff-64-sierra2_4a | 440.64 | -29.10% | 1.99255 | +1.75702 | 2.41979 | 0.0000 | 0.081 |
| lossy80-64-sierra2_4a | 416.49 | -32.99% | 1.99255 | +1.75702 | 2.41979 | 0.0000 | 0.201 |
| ff-256-bayer | 682.02 | +9.73% | 0.51841 | +0.28288 | 0.56154 | 0.0000 | 0.029 |
| lossy80-256-bayer | 659.72 | +6.14% | 0.52148 | +0.28595 | 0.56154 | 0.0000 | 0.141 |
| ff-256-none | 620.87 | -0.11% | 0.16968 | -0.06585 | 0.30720 | 0.0000 | 0.028 |
| lossy80-256-none | 613.50 | -1.29% | 0.17277 | -0.06276 | 0.30720 | 0.0000 | 0.119 |
| gifski-90 | 633.02 | +1.85% | 0.42461 | +0.18908 | 1.75353 | 3.1915 | 0.059 |
| gifski-75 | 605.55 | -2.57% | 1.65977 | +1.42424 | 6.12911 | 5.0441 | 0.055 |
| gifski-50 | 384.59 | -38.12% | 11.06613 | +10.83060 | 28.20315 | 9.3116 | 0.056 |
| gifski-100 | 647.61 | +4.20% | 0.00864 | -0.22690 | 0.01690 | 0.0000 | 0.052 |

### full · tiles.mkv (ef9d7a53715d) · 224×120, 12 frames · a61fbc9

Concurrent run, up to 2 clips at once.

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-256-sierra2_4a | 29.11 | +0.00% | 0.00000 | +0.00000 | 0.00000 | — | 0.026 |
| lossy80-256-sierra2_4a | 27.03 | -7.13% | 0.00000 | +0.00000 | 0.00000 | — | 0.009 |
| ff-128-sierra2_4a | 29.11 | +0.00% | 0.00000 | +0.00000 | 0.00000 | — | 0.025 |
| lossy80-128-sierra2_4a | 27.03 | -7.13% | 0.00000 | +0.00000 | 0.00000 | — | 0.008 |
| ff-64-sierra2_4a | 29.11 | +0.00% | 0.00000 | +0.00000 | 0.00000 | — | 0.026 |
| lossy80-64-sierra2_4a | 27.03 | -7.13% | 0.00000 | +0.00000 | 0.00000 | — | 0.008 |
| ff-256-bayer | 41.60 | +42.90% | 1.39870 | +1.39870 | 1.41586 | — | 0.028 |
| lossy80-256-bayer | 38.75 | +33.12% | 1.39870 | +1.39870 | 1.41586 | — | 0.011 |
| ff-256-none | 29.11 | +0.00% | 0.00000 | +0.00000 | 0.00000 | — | 0.023 |
| lossy80-256-none | 27.03 | -7.13% | 0.00000 | +0.00000 | 0.00000 | — | 0.008 |
| gifski-90 | 29.94 | +2.86% | 0.06100 | +0.06100 | 0.07795 | — | 0.024 |
| gifski-75 | 34.13 | +17.26% | 0.15605 | +0.15605 | 0.27624 | — | 0.022 |
| gifski-50 | 27.61 | -5.14% | 14.18231 | +14.18231 | 20.45464 | — | 0.023 |
| gifski-100 | 27.58 | -5.26% | 0.00000 | +0.00000 | 0.00000 | — | 0.021 |

### full · palette-cut.mkv (239ffa5836a0) · 224×120, 28 frames · a61fbc9

Palette and temporal hold fixtures on i59

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| compact59 | 538.89 | -13.30% | 0.00899 | -0.22654 | 0.01611 | 0.0000 | 0.124 |

### full · tiles.mkv (ef9d7a53715d) · 224×120, 12 frames · a61fbc9

Palette and temporal hold fixtures on i59

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| compact59 | 29.11 | +0.00% | 0.00000 | +0.00000 | 0.00000 | — | 0.015 |

### full · palette-cut.mkv (239ffa5836a0) · 224×120, 28 frames · a61fbc9

Palette and temporal hold fixtures on i61

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| compact61 | 532.09 | -14.39% | 0.00899 | -0.22654 | 0.01611 | 0.0000 | 0.122 |

### full · tiles.mkv (ef9d7a53715d) · 224×120, 12 frames · a61fbc9

Palette and temporal hold fixtures on i61

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| compact61 | 27.03 | -7.13% | 0.00000 | +0.00000 | 0.00000 | — | 0.015 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 87f6ecc

Concurrent run, up to 4 clips at once.

Stream adaptive edge rows into the shortest path and bound compact-table scratch storage

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i62 | 930.15 | -8.49% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 1.020 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 87f6ecc

Concurrent run, up to 4 clips at once.

Stream adaptive edge rows into the shortest path and bound compact-table scratch storage

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i62 | 960.22 | -38.45% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.718 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 87f6ecc

Concurrent run, up to 4 clips at once.

Stream adaptive edge rows into the shortest path and bound compact-table scratch storage

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i62 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.954 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 87f6ecc

Concurrent run, up to 4 clips at once.

Stream adaptive edge rows into the shortest path and bound compact-table scratch storage

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i62 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.195 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 87f6ecc

Concurrent run, up to 4 clips at once.

Stream adaptive edge rows into the shortest path and bound compact-table scratch storage

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i62 | 668.04 | -32.73% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.595 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 87f6ecc

Concurrent run, up to 4 clips at once.

Stream adaptive edge rows into the shortest path and bound compact-table scratch storage

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i62 | 909.65 | -26.12% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.647 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 87f6ecc

Concurrent run, up to 4 clips at once.

Stream adaptive edge rows into the shortest path and bound compact-table scratch storage

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i62 | 3563.95 | -14.22% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.217 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 87f6ecc

Concurrent run, up to 4 clips at once.

Stream adaptive edge rows into the shortest path and bound compact-table scratch storage

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i62 | 37.45 | -44.94% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.134 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · cb980e4

Concurrent run, up to 4 clips at once.

Track sparse hash slots for partial LZW dictionary clearing below 1024 entries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i63 | 930.15 | -8.49% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 0.986 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · cb980e4

Concurrent run, up to 4 clips at once.

Track sparse hash slots for partial LZW dictionary clearing below 1024 entries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i63 | 960.22 | -38.45% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.696 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · cb980e4

Concurrent run, up to 4 clips at once.

Track sparse hash slots for partial LZW dictionary clearing below 1024 entries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i63 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.897 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · cb980e4

Concurrent run, up to 4 clips at once.

Track sparse hash slots for partial LZW dictionary clearing below 1024 entries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i63 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.244 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · cb980e4

Concurrent run, up to 4 clips at once.

Track sparse hash slots for partial LZW dictionary clearing below 1024 entries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i63 | 668.04 | -32.73% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.592 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · cb980e4

Concurrent run, up to 4 clips at once.

Track sparse hash slots for partial LZW dictionary clearing below 1024 entries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i63 | 909.65 | -26.12% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.600 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · cb980e4

Concurrent run, up to 4 clips at once.

Track sparse hash slots for partial LZW dictionary clearing below 1024 entries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i63 | 3563.95 | -14.22% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.279 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · cb980e4

Concurrent run, up to 4 clips at once.

Track sparse hash slots for partial LZW dictionary clearing below 1024 entries

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i63 | 37.45 | -44.94% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.132 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · dfc79fc

Concurrent run, up to 4 clips at once.

Measure whole-program LTO and abort-on-panic in release builds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i64 | 930.15 | -8.49% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 1.082 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · dfc79fc

Concurrent run, up to 4 clips at once.

Measure whole-program LTO and abort-on-panic in release builds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i64 | 960.22 | -38.45% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.679 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · dfc79fc

Concurrent run, up to 4 clips at once.

Measure whole-program LTO and abort-on-panic in release builds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i64 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.945 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · dfc79fc

Concurrent run, up to 4 clips at once.

Measure whole-program LTO and abort-on-panic in release builds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i64 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.246 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · dfc79fc

Concurrent run, up to 4 clips at once.

Measure whole-program LTO and abort-on-panic in release builds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i64 | 668.04 | -32.73% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.593 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · dfc79fc

Concurrent run, up to 4 clips at once.

Measure whole-program LTO and abort-on-panic in release builds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i64 | 909.65 | -26.12% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.562 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · dfc79fc

Concurrent run, up to 4 clips at once.

Measure whole-program LTO and abort-on-panic in release builds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i64 | 3563.95 | -14.22% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.183 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · dfc79fc

Concurrent run, up to 4 clips at once.

Measure whole-program LTO and abort-on-panic in release builds

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i64 | 37.45 | -44.94% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.186 |

### quick · edit.mkv (39f4159b8f9a) · 320×180, 40 frames · 6833c1e

Concurrent run, up to 4 clips at once.

Cache exact sRGB to Oklab conversions per shot while retaining standard cube roots on misses

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i65 | 930.15 | -8.49% | 0.38077 | -0.28871 | 0.62409 | 1.0430 | 1.049 |

### quick · egret.mkv (528cde313cbb) · 320×184, 40 frames · 6833c1e

Concurrent run, up to 4 clips at once.

Cache exact sRGB to Oklab conversions per shot while retaining standard cube roots on misses

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i65 | 960.22 | -38.45% | 0.69771 | -0.01967 | 0.75629 | 0.7893 | 0.718 |

### quick · elephant.mkv (d474844ef844) · 320×180, 40 frames · 6833c1e

Concurrent run, up to 4 clips at once.

Cache exact sRGB to Oklab conversions per shot while retaining standard cube roots on misses

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i65 | 1635.10 | -16.37% | 0.94065 | -0.06899 | 1.00415 | 1.2244 | 0.988 |

### quick · orbit.mkv (888c4362a17f) · 320×180, 40 frames · 6833c1e

Concurrent run, up to 4 clips at once.

Cache exact sRGB to Oklab conversions per shot while retaining standard cube roots on misses

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i65 | 72.18 | -60.92% | 0.57218 | -0.32987 | 0.58964 | 0.0480 | 0.216 |

### quick · sunset.mkv (8f4270b88bc6) · 320×180, 40 frames · 6833c1e

Concurrent run, up to 4 clips at once.

Cache exact sRGB to Oklab conversions per shot while retaining standard cube roots on misses

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i65 | 668.04 | -32.73% | 0.42105 | +0.04049 | 0.49477 | 0.8641 | 0.643 |

### quick · surf.mkv (33913319eb0e) · 320×180, 40 frames · 6833c1e

Concurrent run, up to 4 clips at once.

Cache exact sRGB to Oklab conversions per shot while retaining standard cube roots on misses

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i65 | 909.65 | -26.12% | 0.42821 | +0.10077 | 0.59525 | 1.2908 | 0.630 |

### quick · train.mkv (b84df1fc4045) · 270×480, 40 frames · 6833c1e

Concurrent run, up to 4 clips at once.

Cache exact sRGB to Oklab conversions per shot while retaining standard cube roots on misses

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i65 | 3563.95 | -14.22% | 1.08049 | -0.73430 | 1.24832 | 1.3655 | 1.138 |

### quick · wiki.mkv (48934b47eba0) · 320×152, 40 frames · 6833c1e

Concurrent run, up to 4 clips at once.

Cache exact sRGB to Oklab conversions per shot while retaining standard cube roots on misses

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| i65 | 37.45 | -44.94% | 0.03388 | -0.02356 | 0.04752 | 0.1125 | 0.089 |

### Review · decision after iteration 65

i61 keeps the selected LZW phrase sequence, shrinks palettes that need at most 127 opaque slots, and translates the stored codes and widths. There was no gain on the development excerpts, but the 15-color animation saved 2,076 bytes (7.13%). The 28-frame palette change with two repeated frames saved 6,800 bytes across its ten local tables. Both fixtures passed independent decoding and retained identical RGB pixels. They are separate from the 11-clip aggregates. Recreate these inputs with `python3 tests/palette_fixtures.py` and benchmark them using `--samples work/palette-fixtures`. The 1×1 hold is 25 bytes with an eight-bit table and shorter with smaller global tables.

i62 keeps a single row of costs per worker and replays the packed codes without storing a separate vector of codes. All later quick GIFs were byte-identical to i59. Against i62, the five paired timing sums changed from 2.083 s to 2.090 s for sparse hash clearing (i63), 2.051 s to 2.063 s for whole-program LTO and abort on panic (i64), and 2.047 s to 2.059 s for a separate RGB to Oklab cache (i65). None showed a convincing speed improvement. Restore i62 for release.

The development result is 8,776.73 KB / 0.56937 DSSIM ×1000 / 0.84221 flicker. FFmpeg had 11,163.72 / 0.73485, lossy80 10,256.62 / 0.86841 and gifski Q100 10,446.26 / 0.92554.

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 13046.40 | -26.52% | 0.90497 | -0.78510 | 1.28724 | 1.2149 | 15.194 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 3891.32 | +2.22% | 0.34448 | -0.94698 | 0.56877 | 0.8096 | 6.646 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 7135.94 | -45.76% | 0.95962 | -0.09710 | 1.07520 | 0.7179 | 6.958 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 33355.07 | -11.89% | 1.19625 | -0.13746 | 1.32399 | 1.2837 | 14.763 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 5360.63 | -21.86% | 0.38245 | -0.12567 | 0.45344 | 1.0850 | 3.932 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 222.35 | -88.62% | 0.53387 | -0.36312 | 0.56513 | 0.0000 | 1.696 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 3770.43 | -28.79% | 0.56200 | -0.06376 | 0.72591 | 0.9542 | 5.633 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 8378.85 | -3.57% | 0.60874 | -0.67697 | 0.94723 | 1.4701 | 10.907 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 458.31 | -7.54% | 0.01129 | -0.00311 | 0.01519 | 0.0175 | 1.317 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 8925.83 | -14.94% | 0.99948 | -0.61087 | 1.17587 | 1.5336 | 5.282 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 1

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r1 | 532.74 | -39.21% | 0.09445 | -0.01080 | 0.16489 | 0.1962 | 4.468 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 11190.33 | -36.97% | 1.16738 | -0.52268 | 1.73973 | 1.1637 | 15.303 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 3574.48 | -6.11% | 0.43117 | -0.86029 | 0.79487 | 0.8558 | 6.834 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 5815.49 | -55.79% | 1.33646 | +0.27973 | 1.54267 | 0.6877 | 7.010 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 30708.26 | -18.88% | 1.43348 | +0.09976 | 1.59136 | 1.1506 | 14.859 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 4612.40 | -32.77% | 0.53423 | +0.02611 | 0.67499 | 1.1177 | 3.723 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 221.61 | -88.65% | 0.54163 | -0.35537 | 0.57937 | 0.0000 | 1.638 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 3285.39 | -37.95% | 0.72029 | +0.09453 | 0.95724 | 0.9702 | 5.382 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 7698.31 | -11.40% | 0.72123 | -0.56447 | 1.18217 | 1.5230 | 11.393 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 454.15 | -8.37% | 0.01191 | -0.00250 | 0.01540 | 0.0184 | 1.523 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 8006.14 | -23.71% | 1.37240 | -0.23795 | 1.55839 | 1.4678 | 5.918 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2.5 | 509.32 | -41.88% | 0.10332 | -0.00193 | 0.17424 | 0.1960 | 4.331 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 13983.26 | -21.24% | 0.83596 | -0.85410 | 1.20495 | 1.2853 | 15.939 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 4079.74 | +7.17% | 0.29620 | -0.99526 | 0.51082 | 0.7845 | 7.073 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 7779.51 | -40.86% | 0.85487 | -0.20186 | 0.90668 | 0.7877 | 7.628 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 33990.01 | -10.21% | 1.14039 | -0.19333 | 1.25449 | 1.3835 | 14.883 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 5662.07 | -17.47% | 0.33428 | -0.17384 | 0.38253 | 1.0807 | 3.970 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 222.82 | -88.59% | 0.53258 | -0.36441 | 0.56407 | 0.0000 | 1.859 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 3994.74 | -24.55% | 0.48951 | -0.13625 | 0.63682 | 0.9594 | 5.732 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 8622.92 | -0.76% | 0.56032 | -0.72538 | 0.83733 | 1.4594 | 11.373 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 458.06 | -7.58% | 0.01064 | -0.00377 | 0.01453 | 0.0173 | 1.405 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 9308.81 | -11.29% | 0.92252 | -0.68783 | 1.14405 | 1.6415 | 5.386 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 0.5

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0.5 | 534.63 | -38.99% | 0.07988 | -0.02538 | 0.13698 | 0.1939 | 4.618 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 11688.12 | -34.17% | 1.07451 | -0.61555 | 1.57204 | 1.1688 | 15.465 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 3642.93 | -4.31% | 0.40184 | -0.88962 | 0.71188 | 0.8402 | 7.224 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 6186.01 | -52.98% | 1.20555 | +0.14883 | 1.38767 | 0.6886 | 7.012 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 31496.65 | -16.80% | 1.34671 | +0.01300 | 1.49628 | 1.1790 | 15.020 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 4828.79 | -29.61% | 0.48092 | -0.02720 | 0.58928 | 1.1045 | 3.587 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 221.94 | -88.64% | 0.53994 | -0.35706 | 0.57561 | 0.0000 | 2.074 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 3422.16 | -35.36% | 0.66866 | +0.04291 | 0.89212 | 0.9620 | 5.653 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 7825.91 | -9.93% | 0.68485 | -0.60086 | 1.09997 | 1.5034 | 11.623 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 455.51 | -8.10% | 0.01150 | -0.00290 | 0.01532 | 0.0176 | 1.569 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 8259.83 | -21.29% | 1.23175 | -0.37860 | 1.39268 | 1.4758 | 5.278 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 2

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r2 | 517.61 | -40.94% | 0.10125 | -0.00400 | 0.17151 | 0.1968 | 4.366 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 9969.54 | -43.85% | 1.48243 | -0.20763 | 2.27668 | 1.1644 | 15.210 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 3388.79 | -10.98% | 0.50134 | -0.79012 | 0.94931 | 0.8920 | 6.978 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 5045.97 | -61.64% | 1.73495 | +0.67822 | 1.99215 | 0.6944 | 6.671 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 28809.53 | -23.90% | 1.70743 | +0.37372 | 1.88852 | 1.0995 | 15.199 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 4086.26 | -40.44% | 0.67493 | +0.16681 | 0.86363 | 1.1534 | 3.408 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 220.96 | -88.69% | 0.55603 | -0.34097 | 0.60435 | 0.0000 | 1.809 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 2969.88 | -43.91% | 0.85560 | +0.22984 | 1.14578 | 0.9941 | 5.423 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 7201.29 | -17.12% | 0.83430 | -0.45141 | 1.37885 | 1.5809 | 10.570 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 437.54 | -11.73% | 0.01364 | -0.00076 | 0.01917 | 0.0199 | 1.318 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 7422.78 | -29.27% | 1.82756 | +0.21721 | 2.10627 | 1.4830 | 5.139 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 4

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r4 | 490.03 | -44.08% | 0.10737 | +0.00212 | 0.17923 | 0.1943 | 3.974 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 8133.64 | -54.19% | 2.35175 | +0.66169 | 3.70677 | 1.1900 | 14.742 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 2947.05 | -22.59% | 0.70656 | -0.58489 | 1.33185 | 0.9673 | 6.697 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 3910.52 | -70.27% | 2.78824 | +1.73151 | 3.12567 | 0.7042 | 6.205 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 25692.38 | -32.13% | 2.47400 | +1.14029 | 2.73741 | 1.0295 | 14.751 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 3280.64 | -52.18% | 1.01342 | +0.50530 | 1.26591 | 1.2040 | 3.257 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 219.35 | -88.77% | 0.59708 | -0.29991 | 0.67404 | 0.0000 | 1.824 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 2478.67 | -53.18% | 1.20349 | +0.57773 | 1.58133 | 1.0569 | 5.035 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 6262.73 | -27.92% | 1.14571 | -0.14000 | 1.84299 | 1.6908 | 10.412 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 396.10 | -20.09% | 0.01999 | +0.00558 | 0.02781 | 0.0214 | 1.501 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 6514.04 | -37.92% | 3.13476 | +1.52441 | 3.77740 | 1.5111 | 5.040 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · 6024a26

Concurrent run, up to 4 clips at once.

Post-review sweep using retained i62 --rate 8

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r8 | 453.27 | -48.28% | 0.12870 | +0.02345 | 0.22082 | 0.1885 | 3.698 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · 6024a26

Single 480p clip on retained i62 without concurrent benchmarking

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-speed | 33355.07 | -11.89% | 1.19625 | -0.13746 | 1.32399 | 1.2837 | 5.378 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · 6024a26

Single 480p clip on retained i62 without concurrent benchmarking

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-speed | 13046.40 | -26.52% | 0.90497 | -0.78510 | 1.28724 | 1.2149 | 6.491 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 12040.92 | -32.18% | 2.07034 | +0.38028 | 3.29338 | 1.4304 | 0.616 |
| lossy80-224-none | 10527.40 | -40.71% | 3.33957 | +1.64951 | 9.61359 | 1.8970 | 10.219 |
| ff-224-sierra2_4a | 17261.16 | -2.78% | 1.92684 | +0.23678 | 3.18393 | 3.7843 | 3.385 |
| lossy80-224-sierra2_4a | 14611.68 | -17.70% | 3.28516 | +1.59509 | 8.54769 | 4.0282 | 19.447 |
| ff-192-none | 11426.27 | -35.64% | 2.24868 | +0.55861 | 3.45281 | 1.4805 | 1.046 |
| lossy80-192-none | 9968.67 | -43.85% | 3.48846 | +1.79839 | 9.59437 | 1.9760 | 21.624 |
| ff-192-sierra2_4a | 16613.77 | -6.43% | 2.23501 | +0.54495 | 3.68618 | 4.0769 | 12.802 |
| lossy80-192-sierra2_4a | 14037.02 | -20.94% | 3.58085 | +1.89078 | 8.51033 | 4.3124 | 29.122 |
| ff-160-none | 10747.01 | -39.47% | 2.55816 | +0.86810 | 4.26358 | 1.5011 | 1.413 |
| lossy80-160-none | 9406.85 | -47.02% | 3.82304 | +2.13298 | 10.59867 | 2.0096 | 20.862 |
| ff-160-sierra2_4a | 15928.96 | -10.28% | 2.47962 | +0.78956 | 4.07668 | 4.2635 | 6.466 |
| lossy80-160-sierra2_4a | 13507.69 | -23.92% | 3.81529 | +2.12522 | 8.80865 | 4.4882 | 13.312 |
| ff-128-none | 10167.42 | -42.73% | 3.07462 | +1.38456 | 4.80388 | 1.5476 | 0.584 |
| lossy80-128-none | 8837.94 | -50.22% | 4.31477 | +2.62471 | 11.09338 | 2.0125 | 8.795 |
| ff-96-none | 9155.02 | -48.44% | 3.74669 | +2.05663 | 6.54143 | 1.6558 | 0.576 |
| lossy80-96-none | 7940.19 | -55.28% | 4.93102 | +3.24095 | 11.31545 | 2.0916 | 8.313 |
| ff-96-sierra2_4a | 13917.07 | -21.62% | 3.52476 | +1.83470 | 5.32620 | 4.5809 | 3.413 |
| lossy80-96-sierra2_4a | 11724.10 | -33.97% | 4.88366 | +3.19359 | 10.12956 | 4.8059 | 11.382 |
| ff-64-none | 7951.55 | -55.22% | 4.93957 | +3.24950 | 7.70340 | 1.7808 | 0.606 |
| lossy80-64-none | 6886.84 | -61.21% | 6.18543 | +4.49537 | 14.06276 | 2.2136 | 7.008 |
| ff-32-none | 5977.28 | -66.33% | 9.02622 | +7.33615 | 12.91163 | 2.0105 | 0.579 |
| lossy80-32-none | 5137.94 | -71.06% | 10.33760 | +8.64754 | 18.56387 | 2.4692 | 4.674 |
| ff-32-sierra2_4a | 10022.25 | -43.55% | 7.97701 | +6.28695 | 11.14560 | 6.2577 | 3.519 |
| lossy80-32-sierra2_4a | 8445.91 | -52.43% | 9.10677 | +7.41671 | 16.08159 | 6.4412 | 6.262 |
| gifski-95 | 11082.58 | -37.58% | 2.53619 | +0.84613 | 3.93850 | 2.0124 | 4.786 |
| gifski-98 | 11776.27 | -33.67% | 2.09049 | +0.40043 | 3.16521 | 2.0772 | 5.022 |
| gifski-99 | 11776.27 | -33.67% | 2.09049 | +0.40043 | 3.16521 | 2.0772 | 4.763 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 2139.37 | -43.80% | 1.60277 | +0.31131 | 3.31621 | 0.9868 | 0.185 |
| lossy80-224-none | 1657.96 | -56.45% | 1.89098 | +0.59953 | 3.32120 | 1.2694 | 2.167 |
| ff-224-sierra2_4a | 3789.68 | -0.45% | 1.58195 | +0.29049 | 2.86905 | 2.0889 | 0.710 |
| lossy80-224-sierra2_4a | 2895.95 | -23.93% | 1.89797 | +0.60651 | 3.85964 | 2.3055 | 3.204 |
| ff-192-none | 1997.90 | -47.52% | 1.91437 | +0.62291 | 3.78122 | 1.0450 | 0.187 |
| lossy80-192-none | 1566.24 | -58.86% | 2.20017 | +0.90871 | 3.78910 | 1.3025 | 2.031 |
| ff-192-sierra2_4a | 3704.57 | -2.69% | 1.88892 | +0.59747 | 3.18101 | 2.3394 | 0.818 |
| lossy80-192-sierra2_4a | 2823.29 | -25.84% | 2.18958 | +0.89812 | 4.15163 | 2.5419 | 3.042 |
| ff-160-none | 1855.40 | -51.26% | 2.15406 | +0.86260 | 3.96854 | 1.0693 | 0.185 |
| lossy80-160-none | 1478.95 | -61.15% | 2.38514 | +1.09368 | 3.97541 | 1.2765 | 2.001 |
| ff-160-sierra2_4a | 3601.21 | -5.40% | 2.31571 | +1.02425 | 4.21347 | 2.5648 | 0.824 |
| lossy80-160-sierra2_4a | 2772.74 | -27.17% | 2.58885 | +1.29739 | 5.09886 | 2.7405 | 3.033 |
| ff-128-none | 1732.59 | -54.49% | 2.64821 | +1.35675 | 5.50394 | 1.1389 | 0.172 |
| lossy80-128-none | 1372.60 | -63.94% | 2.89153 | +1.60007 | 5.50476 | 1.3388 | 3.821 |
| ff-96-none | 1556.34 | -59.12% | 3.31003 | +2.01858 | 6.18012 | 1.2061 | 0.266 |
| lossy80-96-none | 1229.32 | -67.71% | 3.51888 | +2.22743 | 6.18012 | 1.3719 | 3.023 |
| ff-96-sierra2_4a | 3487.59 | -8.39% | 3.99642 | +2.70496 | 7.72446 | 3.2913 | 1.830 |
| lossy80-96-sierra2_4a | 2635.74 | -30.76% | 4.17861 | +2.88715 | 8.23360 | 3.4031 | 5.027 |
| ff-64-none | 1314.10 | -65.48% | 4.66060 | +3.36914 | 8.39917 | 1.3578 | 0.276 |
| lossy80-64-none | 1024.76 | -73.08% | 4.86233 | +3.57087 | 8.39917 | 1.5164 | 3.238 |
| ff-32-none | 991.34 | -73.96% | 6.92975 | +5.63829 | 11.88775 | 1.4093 | 0.254 |
| lossy80-32-none | 768.31 | -79.82% | 7.00758 | +5.71612 | 11.88775 | 1.4423 | 1.185 |
| ff-32-sierra2_4a | 2817.30 | -25.99% | 8.45269 | +7.16123 | 14.52081 | 6.2021 | 2.999 |
| lossy80-32-sierra2_4a | 2036.21 | -46.51% | 8.58129 | +7.28983 | 14.52081 | 6.2214 | 4.328 |
| gifski-95 | 1997.35 | -47.53% | 2.26675 | +0.97529 | 3.64726 | 1.2690 | 1.880 |
| gifski-98 | 2107.79 | -44.63% | 1.62266 | +0.33120 | 2.51640 | 1.2498 | 1.807 |
| gifski-99 | 2107.79 | -44.63% | 1.62266 | +0.33120 | 2.51640 | 1.2498 | 2.379 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 8157.04 | -37.99% | 1.02892 | -0.02780 | 1.08645 | 1.0591 | 0.614 |
| lossy80-224-none | 7762.53 | -40.99% | 1.22461 | +0.16788 | 1.29112 | 1.1240 | 8.590 |
| ff-224-sierra2_4a | 12809.31 | -2.63% | 1.22131 | +0.16459 | 1.27723 | 3.4519 | 2.497 |
| lossy80-224-sierra2_4a | 12386.01 | -5.85% | 1.40235 | +0.34563 | 1.47262 | 3.5007 | 12.302 |
| ff-192-none | 7787.54 | -40.80% | 1.16256 | +0.10583 | 1.22712 | 1.0770 | 1.514 |
| lossy80-192-none | 7483.12 | -43.12% | 1.33045 | +0.27372 | 1.40184 | 1.1303 | 15.919 |
| ff-192-sierra2_4a | 12446.45 | -5.39% | 1.40703 | +0.35030 | 1.46375 | 3.6037 | 5.370 |
| lossy80-192-sierra2_4a | 12139.90 | -7.72% | 1.57243 | +0.51571 | 1.64752 | 3.6466 | 30.687 |
| ff-160-none | 7358.71 | -44.06% | 1.36478 | +0.30805 | 1.43614 | 1.1194 | 1.121 |
| lossy80-160-none | 7095.31 | -46.07% | 1.52292 | +0.46619 | 1.61070 | 1.1618 | 20.362 |
| ff-160-sierra2_4a | 11787.28 | -10.40% | 1.63114 | +0.57442 | 1.70257 | 3.6504 | 7.490 |
| lossy80-160-sierra2_4a | 11531.70 | -12.34% | 1.78572 | +0.72900 | 1.87359 | 3.6849 | 25.888 |
| ff-128-none | 6902.48 | -47.53% | 1.62675 | +0.57003 | 1.71334 | 1.1787 | 1.437 |
| lossy80-128-none | 6557.47 | -50.15% | 1.78250 | +0.72577 | 1.88046 | 1.2148 | 8.541 |
| ff-96-none | 6085.73 | -53.74% | 1.97195 | +0.91522 | 2.08893 | 1.2882 | 0.617 |
| lossy80-96-none | 5828.89 | -55.69% | 2.08169 | +1.02497 | 2.20083 | 1.3057 | 7.557 |
| ff-96-sierra2_4a | 10174.52 | -22.66% | 2.25846 | +1.20173 | 2.33102 | 4.4057 | 3.000 |
| lossy80-96-sierra2_4a | 9924.12 | -24.56% | 2.35920 | +1.30248 | 2.43499 | 4.4214 | 10.120 |
| ff-64-none | 5117.61 | -61.10% | 3.09740 | +2.04067 | 3.24137 | 1.4233 | 0.588 |
| lossy80-64-none | 4857.29 | -63.08% | 3.24419 | +2.18746 | 3.39319 | 1.4370 | 5.822 |
| ff-32-none | 4008.03 | -69.53% | 6.47741 | +5.42069 | 6.75345 | 1.6071 | 0.572 |
| lossy80-32-none | 3795.68 | -71.15% | 6.52125 | +5.46452 | 6.79916 | 1.6076 | 4.194 |
| ff-32-sierra2_4a | 6875.62 | -47.74% | 10.02047 | +8.96375 | 10.71814 | 5.6810 | 2.355 |
| lossy80-32-sierra2_4a | 6645.52 | -49.48% | 10.06799 | +9.01126 | 10.76593 | 5.6817 | 5.334 |
| gifski-95 | 8684.48 | -33.99% | 2.82797 | +1.77125 | 3.44637 | 2.2215 | 4.397 |
| gifski-98 | 9331.09 | -29.07% | 2.28926 | +1.23253 | 2.83261 | 2.2964 | 4.654 |
| gifski-99 | 9331.09 | -29.07% | 2.28926 | +1.23253 | 2.83261 | 2.2964 | 4.702 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 34438.30 | -9.03% | 1.60209 | +0.26837 | 1.88429 | 1.2789 | 1.393 |
| lossy80-224-none | 32827.10 | -13.28% | 1.70653 | +0.37281 | 2.04594 | 1.3616 | 12.859 |
| ff-224-sierra2_4a | 36754.72 | -2.91% | 1.46365 | +0.12993 | 1.74769 | 3.7225 | 4.999 |
| lossy80-224-sierra2_4a | 35055.15 | -7.40% | 1.55169 | +0.21798 | 1.85477 | 3.7559 | 24.047 |
| ff-192-none | 33020.87 | -12.77% | 1.88039 | +0.54668 | 2.19927 | 1.3827 | 2.453 |
| lossy80-192-none | 31600.47 | -16.53% | 1.97546 | +0.64174 | 2.35168 | 1.4589 | 31.925 |
| ff-192-sierra2_4a | 35535.06 | -6.13% | 1.57574 | +0.24202 | 1.88041 | 3.9066 | 16.491 |
| lossy80-192-sierra2_4a | 33996.56 | -10.20% | 1.65656 | +0.32285 | 1.96949 | 3.9377 | 30.187 |
| ff-160-none | 31402.72 | -17.05% | 2.12189 | +0.78817 | 2.50485 | 1.4120 | 3.264 |
| lossy80-160-none | 29973.51 | -20.82% | 2.21346 | +0.87975 | 2.65285 | 1.4914 | 14.581 |
| ff-160-sierra2_4a | 33791.09 | -10.74% | 1.81217 | +0.47846 | 2.16425 | 4.1763 | 5.687 |
| lossy80-160-sierra2_4a | 32291.80 | -14.70% | 1.88324 | +0.54952 | 2.23950 | 4.1958 | 14.547 |
| ff-128-none | 29680.83 | -21.60% | 2.40751 | +1.07379 | 2.77130 | 1.4271 | 1.251 |
| lossy80-128-none | 27900.96 | -26.30% | 2.48892 | +1.15521 | 2.88307 | 1.4852 | 14.129 |
| ff-96-none | 27283.63 | -27.93% | 3.41590 | +2.08218 | 4.00690 | 1.6900 | 1.348 |
| lossy80-96-none | 25634.15 | -32.29% | 3.51719 | +2.18347 | 4.18154 | 1.7763 | 14.487 |
| ff-96-sierra2_4a | 29168.94 | -22.95% | 2.86375 | +1.53003 | 3.53231 | 5.5761 | 6.418 |
| lossy80-96-sierra2_4a | 27442.10 | -27.51% | 2.92154 | +1.58782 | 3.61615 | 5.6018 | 15.409 |
| ff-64-none | 24353.55 | -35.67% | 4.61093 | +3.27721 | 5.40388 | 1.6820 | 1.353 |
| lossy80-64-none | 22484.27 | -40.61% | 4.68036 | +3.34665 | 5.48680 | 1.7331 | 12.966 |
| ff-32-none | 20645.68 | -45.46% | 8.95774 | +7.62402 | 10.45500 | 2.2312 | 1.224 |
| lossy80-32-none | 18739.67 | -50.50% | 9.04422 | +7.71051 | 10.63163 | 2.3154 | 9.936 |
| ff-32-sierra2_4a | 21217.82 | -43.95% | 11.02217 | +9.68845 | 13.70906 | 9.7628 | 5.487 |
| lossy80-32-sierra2_4a | 19241.80 | -49.17% | 11.04281 | +9.70910 | 13.73970 | 9.7749 | 10.473 |
| gifski-95 | 33372.64 | -11.84% | 2.10804 | +0.77433 | 2.54968 | 2.3316 | 8.014 |
| gifski-98 | 33666.97 | -11.07% | 1.81009 | +0.47638 | 2.19357 | 2.3598 | 7.379 |
| gifski-99 | 33666.97 | -11.07% | 1.81009 | +0.47638 | 2.19357 | 2.3598 | 7.167 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 5928.07 | -13.59% | 0.44351 | -0.06461 | 0.47730 | 1.0154 | 0.210 |
| lossy80-224-none | 4653.71 | -32.17% | 1.90858 | +1.40046 | 2.18633 | 2.3647 | 4.772 |
| ff-224-sierra2_4a | 6625.25 | -3.43% | 0.58702 | +0.07890 | 0.63211 | 1.8647 | 0.674 |
| lossy80-224-sierra2_4a | 5227.57 | -23.80% | 1.99774 | +1.48962 | 2.24623 | 2.8886 | 5.048 |
| ff-192-none | 5558.29 | -18.98% | 0.52179 | +0.01367 | 0.55378 | 1.0856 | 0.211 |
| lossy80-192-none | 4415.63 | -35.64% | 1.97547 | +1.46735 | 2.35170 | 2.3873 | 4.730 |
| ff-192-sierra2_4a | 6331.25 | -7.71% | 0.63428 | +0.12616 | 0.68458 | 1.9442 | 0.798 |
| lossy80-192-sierra2_4a | 5041.21 | -26.52% | 2.11065 | +1.60253 | 2.40486 | 3.0258 | 5.002 |
| ff-160-none | 5121.18 | -25.35% | 0.63932 | +0.13120 | 0.67684 | 1.1627 | 0.197 |
| lossy80-160-none | 4188.16 | -38.95% | 2.02985 | +1.52173 | 2.30161 | 2.4068 | 10.443 |
| ff-160-sierra2_4a | 5942.63 | -13.38% | 0.74036 | +0.23224 | 0.79985 | 2.1742 | 1.347 |
| lossy80-160-sierra2_4a | 4860.32 | -29.15% | 2.17194 | +1.66382 | 2.43466 | 3.1643 | 8.342 |
| ff-128-none | 4641.05 | -32.35% | 0.82619 | +0.31807 | 0.88169 | 1.2551 | 0.305 |
| lossy80-128-none | 3806.16 | -44.52% | 2.29457 | +1.78645 | 2.62073 | 2.4453 | 6.587 |
| ff-96-none | 4154.97 | -39.44% | 1.16880 | +0.66068 | 1.24170 | 1.3245 | 0.234 |
| lossy80-96-none | 3467.42 | -49.46% | 2.40150 | +1.89338 | 2.62105 | 2.4009 | 8.221 |
| ff-96-sierra2_4a | 5034.64 | -26.61% | 1.46872 | +0.96060 | 1.67201 | 3.0815 | 1.362 |
| lossy80-96-sierra2_4a | 4149.12 | -39.52% | 2.75708 | +2.24896 | 2.96543 | 3.8970 | 13.409 |
| ff-64-none | 3477.40 | -49.31% | 1.84173 | +1.33361 | 1.93705 | 1.4259 | 0.469 |
| lossy80-64-none | 2992.39 | -56.38% | 3.01871 | +2.51059 | 3.26443 | 2.3501 | 7.522 |
| ff-32-none | 2511.36 | -63.39% | 4.00167 | +3.49355 | 4.26871 | 1.8644 | 0.238 |
| lossy80-32-none | 2194.13 | -68.02% | 5.25333 | +4.74521 | 5.71164 | 2.6715 | 4.129 |
| ff-32-sierra2_4a | 3549.55 | -48.26% | 2.76640 | +2.25828 | 2.95880 | 4.6947 | 2.839 |
| lossy80-32-sierra2_4a | 2972.60 | -56.67% | 4.08307 | +3.57495 | 4.49534 | 5.3957 | 4.207 |
| gifski-95 | 3253.80 | -52.57% | 2.95528 | +2.44716 | 3.44238 | 1.5228 | 3.227 |
| gifski-98 | 3591.99 | -47.64% | 2.33248 | +1.82436 | 2.62414 | 1.6037 | 3.237 |
| gifski-99 | 3591.99 | -47.64% | 2.33248 | +1.82436 | 2.62414 | 1.6037 | 2.320 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 160.78 | -91.77% | 4.06048 | +3.16348 | 4.11394 | 0.0000 | 0.451 |
| lossy80-224-none | 128.29 | -93.43% | 4.05997 | +3.16297 | 4.11333 | 0.0000 | 0.076 |
| ff-224-sierra2_4a | 2042.08 | +4.55% | 1.01889 | +0.12189 | 1.02958 | 2.3691 | 1.682 |
| lossy80-224-sierra2_4a | 2013.80 | +3.10% | 1.03430 | +0.13730 | 1.04547 | 2.3690 | 4.992 |
| ff-192-none | 158.55 | -91.88% | 5.00681 | +4.10981 | 5.06675 | 0.0000 | 0.470 |
| lossy80-192-none | 125.76 | -93.56% | 5.00684 | +4.10985 | 5.06659 | 0.0000 | 0.082 |
| ff-192-sierra2_4a | 2140.40 | +9.58% | 1.14809 | +0.25109 | 1.15978 | 2.7917 | 1.733 |
| lossy80-192-sierra2_4a | 2097.92 | +7.41% | 1.15839 | +0.26139 | 1.17092 | 2.7916 | 3.250 |
| ff-160-none | 155.89 | -92.02% | 5.73762 | +4.84063 | 5.85065 | 0.0000 | 0.569 |
| lossy80-160-none | 122.15 | -93.75% | 5.73761 | +4.84061 | 5.85070 | 0.0000 | 0.106 |
| ff-160-sierra2_4a | 2317.60 | +18.65% | 1.18724 | +0.29025 | 1.19724 | 3.3018 | 1.604 |
| lossy80-160-sierra2_4a | 2256.58 | +15.53% | 1.19139 | +0.29439 | 1.20149 | 3.3018 | 3.554 |
| ff-128-none | 153.38 | -92.15% | 7.07440 | +6.17740 | 7.31862 | 0.0000 | 0.353 |
| lossy80-128-none | 118.70 | -93.92% | 7.07432 | +6.17733 | 7.31854 | 0.0000 | 0.076 |
| ff-96-none | 149.93 | -92.32% | 10.29595 | +9.39896 | 10.57218 | 0.0000 | 0.374 |
| lossy80-96-none | 113.98 | -94.16% | 10.29597 | +9.39898 | 10.57220 | 0.0000 | 0.100 |
| ff-96-sierra2_4a | 2525.53 | +29.30% | 1.89955 | +1.00255 | 1.91832 | 4.7801 | 1.189 |
| lossy80-96-sierra2_4a | 2398.36 | +22.79% | 1.90049 | +1.00350 | 1.91926 | 4.7801 | 5.159 |
| ff-64-none | 146.54 | -92.50% | 15.25926 | +14.36227 | 15.46326 | 0.0000 | 0.421 |
| lossy80-64-none | 109.54 | -94.39% | 15.25923 | +14.36224 | 15.46323 | 0.0000 | 0.065 |
| ff-32-none | 140.09 | -92.83% | 25.86237 | +24.96538 | 26.76344 | 0.0000 | 0.284 |
| lossy80-32-none | 102.10 | -94.77% | 25.86237 | +24.96538 | 26.76344 | 0.0000 | 0.051 |
| ff-32-sierra2_4a | 2482.81 | +27.11% | 6.24643 | +5.34944 | 6.32762 | 9.3901 | 0.804 |
| lossy80-32-sierra2_4a | 2243.47 | +14.86% | 6.24643 | +5.34944 | 6.32762 | 9.3901 | 1.384 |
| gifski-95 | 448.03 | -77.06% | 1.07439 | +0.17740 | 1.18983 | 0.6441 | 1.062 |
| gifski-98 | 455.06 | -76.70% | 1.08674 | +0.18975 | 1.21198 | 0.6468 | 1.260 |
| gifski-99 | 455.06 | -76.70% | 1.08674 | +0.18975 | 1.21198 | 0.6468 | 1.224 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 3413.43 | -35.53% | 0.79596 | +0.17021 | 0.96922 | 0.9273 | 0.356 |
| lossy80-224-none | 3005.60 | -43.23% | 0.87946 | +0.25370 | 1.12849 | 0.9819 | 8.501 |
| ff-224-sierra2_4a | 5191.43 | -1.95% | 0.68978 | +0.06403 | 0.92708 | 2.2579 | 1.489 |
| lossy80-224-sierra2_4a | 4676.28 | -11.68% | 0.76881 | +0.14305 | 1.13985 | 2.2762 | 11.892 |
| ff-192-none | 3211.26 | -39.35% | 0.93374 | +0.30799 | 1.17720 | 0.9606 | 0.307 |
| lossy80-192-none | 2836.50 | -46.43% | 1.00842 | +0.38267 | 1.30445 | 1.0068 | 4.085 |
| ff-192-sierra2_4a | 5100.53 | -3.66% | 0.78932 | +0.16357 | 1.07932 | 2.4562 | 1.057 |
| lossy80-192-sierra2_4a | 4620.58 | -12.73% | 0.85532 | +0.22957 | 1.16966 | 2.4696 | 5.132 |
| ff-160-none | 2982.02 | -43.68% | 1.15507 | +0.52932 | 1.43189 | 1.0219 | 0.212 |
| lossy80-160-none | 2664.28 | -49.68% | 1.19705 | +0.57130 | 1.51428 | 1.0506 | 3.924 |
| ff-160-sierra2_4a | 5076.35 | -4.12% | 0.96431 | +0.33855 | 1.24512 | 2.8812 | 1.130 |
| lossy80-160-sierra2_4a | 4656.85 | -12.04% | 1.01120 | +0.38545 | 1.34860 | 2.8872 | 5.002 |
| ff-128-none | 2699.46 | -49.01% | 1.45004 | +0.82429 | 1.78130 | 1.0892 | 0.200 |
| lossy80-128-none | 2399.65 | -54.68% | 1.48183 | +0.85608 | 1.81826 | 1.1082 | 3.123 |
| ff-96-none | 2383.75 | -54.98% | 1.98029 | +1.35454 | 2.40218 | 1.1670 | 0.204 |
| lossy80-96-none | 2121.69 | -59.93% | 2.00179 | +1.37604 | 2.42575 | 1.1751 | 2.950 |
| ff-96-sierra2_4a | 4711.95 | -11.00% | 1.57005 | +0.94430 | 2.09836 | 3.6765 | 1.012 |
| lossy80-96-sierra2_4a | 4307.41 | -18.64% | 1.59224 | +0.96649 | 2.13501 | 3.6773 | 3.993 |
| ff-64-none | 1951.40 | -63.14% | 3.17588 | +2.55012 | 4.04037 | 1.3105 | 0.189 |
| lossy80-64-none | 1738.83 | -67.16% | 3.18111 | +2.55536 | 4.04147 | 1.3116 | 2.116 |
| ff-32-none | 1374.31 | -74.04% | 7.70611 | +7.08036 | 9.01164 | 1.5442 | 0.187 |
| lossy80-32-none | 1228.63 | -76.79% | 7.70611 | +7.08036 | 9.01164 | 1.5442 | 1.396 |
| ff-32-sierra2_4a | 3840.74 | -27.46% | 5.74144 | +5.11568 | 6.71375 | 6.9457 | 1.411 |
| lossy80-32-sierra2_4a | 3329.85 | -37.11% | 5.74144 | +5.11568 | 6.71375 | 6.9457 | 2.118 |
| gifski-95 | 2880.56 | -45.59% | 2.21000 | +1.58425 | 2.46644 | 1.6081 | 1.498 |
| gifski-98 | 3216.61 | -39.25% | 1.72809 | +1.10234 | 1.87655 | 1.6674 | 1.578 |
| gifski-99 | 3216.61 | -39.25% | 1.72809 | +1.10234 | 1.87655 | 1.6674 | 1.597 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 4675.43 | -46.19% | 2.38098 | +1.09527 | 4.18252 | 1.7267 | 0.303 |
| lossy80-224-none | 3967.15 | -54.34% | 2.39230 | +1.10659 | 4.18202 | 1.7501 | 4.445 |
| ff-224-sierra2_4a | 8637.48 | -0.59% | 1.49963 | +0.21392 | 3.49348 | 3.4489 | 1.595 |
| lossy80-224-sierra2_4a | 7344.96 | -15.47% | 1.52325 | +0.23754 | 3.49382 | 3.4600 | 7.396 |
| ff-192-none | 4352.11 | -49.91% | 2.71794 | +1.43224 | 4.88351 | 1.7821 | 0.306 |
| lossy80-192-none | 3660.72 | -57.87% | 2.72480 | +1.43910 | 4.88908 | 1.8038 | 3.991 |
| ff-192-sierra2_4a | 8420.59 | -3.09% | 1.79862 | +0.51291 | 4.25280 | 3.8754 | 1.479 |
| lossy80-192-sierra2_4a | 7096.02 | -18.33% | 1.82131 | +0.53561 | 4.25268 | 3.8848 | 7.102 |
| ff-160-none | 4075.88 | -53.09% | 3.06793 | +1.78223 | 5.69801 | 1.8519 | 0.293 |
| lossy80-160-none | 3409.95 | -60.75% | 3.07437 | +1.78866 | 5.69800 | 1.8682 | 3.952 |
| ff-160-sierra2_4a | 8145.97 | -6.25% | 1.99391 | +0.70821 | 5.03892 | 4.0766 | 1.572 |
| lossy80-160-sierra2_4a | 6826.98 | -21.43% | 2.01462 | +0.72891 | 5.03856 | 4.0826 | 6.925 |
| ff-128-none | 3701.79 | -57.40% | 3.57315 | +2.28744 | 6.57585 | 1.9184 | 0.310 |
| lossy80-128-none | 3046.26 | -64.94% | 3.56675 | +2.28105 | 6.55461 | 1.9302 | 3.577 |
| ff-96-none | 3260.72 | -62.47% | 4.76881 | +3.48310 | 7.87041 | 2.1023 | 0.283 |
| lossy80-96-none | 2624.82 | -69.79% | 4.77764 | +3.49193 | 7.87133 | 2.1085 | 3.024 |
| ff-96-sierra2_4a | 7534.95 | -13.28% | 3.05551 | +1.76980 | 7.21981 | 5.0895 | 1.975 |
| lossy80-96-sierra2_4a | 6114.94 | -29.62% | 3.07003 | +1.78432 | 7.21973 | 5.0916 | 5.323 |
| ff-64-none | 2866.01 | -67.02% | 6.78203 | +5.49632 | 11.49552 | 2.3417 | 0.265 |
| lossy80-64-none | 2226.38 | -74.38% | 6.79648 | +5.51078 | 11.56141 | 2.3462 | 2.351 |
| ff-32-none | 2147.32 | -75.29% | 11.06393 | +9.77822 | 16.83710 | 2.7188 | 0.274 |
| lossy80-32-none | 1628.27 | -81.26% | 11.06393 | +9.77822 | 16.83710 | 2.7188 | 1.638 |
| ff-32-sierra2_4a | 6080.10 | -30.02% | 7.63803 | +6.35233 | 22.38779 | 8.5740 | 1.947 |
| lossy80-32-sierra2_4a | 4587.76 | -47.20% | 7.63803 | +6.35233 | 22.38779 | 8.5740 | 3.139 |
| gifski-95 | 4042.47 | -53.48% | 3.03759 | +1.75188 | 4.64306 | 1.7520 | 1.900 |
| gifski-98 | 4236.09 | -51.25% | 2.28028 | +0.99458 | 3.16257 | 1.7469 | 1.956 |
| gifski-99 | 4236.09 | -51.25% | 2.28028 | +0.99458 | 3.16257 | 1.7469 | 1.898 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 486.35 | -1.88% | 0.01490 | +0.00050 | 0.02119 | 0.0212 | 0.139 |
| lossy80-224-none | 238.46 | -51.89% | 0.21301 | +0.19861 | 0.32372 | 0.2553 | 0.161 |
| ff-224-sierra2_4a | 488.33 | -1.48% | 0.01479 | +0.00039 | 0.02053 | 0.0224 | 0.436 |
| lossy80-224-sierra2_4a | 239.18 | -51.75% | 0.21584 | +0.20143 | 0.38927 | 0.2589 | 0.160 |
| ff-192-none | 481.29 | -2.90% | 0.01564 | +0.00123 | 0.02248 | 0.0213 | 0.159 |
| lossy80-192-none | 234.25 | -52.74% | 0.23235 | +0.21795 | 0.40359 | 0.2667 | 0.162 |
| ff-192-sierra2_4a | 482.59 | -2.64% | 0.01542 | +0.00102 | 0.02140 | 0.0226 | 0.458 |
| lossy80-192-sierra2_4a | 234.62 | -52.66% | 0.23465 | +0.22025 | 0.36182 | 0.2640 | 0.168 |
| ff-160-none | 471.45 | -4.88% | 0.01818 | +0.00377 | 0.02614 | 0.0221 | 0.127 |
| lossy80-160-none | 227.93 | -54.01% | 0.24073 | +0.22632 | 0.37144 | 0.2688 | 0.171 |
| ff-160-sierra2_4a | 472.71 | -4.63% | 0.01798 | +0.00358 | 0.02484 | 0.0234 | 0.445 |
| lossy80-160-sierra2_4a | 228.86 | -53.83% | 0.21613 | +0.20172 | 0.37761 | 0.2524 | 0.170 |
| ff-128-none | 449.63 | -9.28% | 0.01990 | +0.00549 | 0.02889 | 0.0223 | 0.146 |
| lossy80-128-none | 213.89 | -56.85% | 0.22971 | +0.21530 | 0.34579 | 0.2491 | 0.184 |
| ff-96-none | 420.36 | -15.19% | 0.02332 | +0.00891 | 0.03481 | 0.0223 | 0.140 |
| lossy80-96-none | 199.54 | -59.74% | 0.23259 | +0.21818 | 0.37353 | 0.2576 | 0.186 |
| ff-96-sierra2_4a | 422.14 | -14.83% | 0.02319 | +0.00878 | 0.03305 | 0.0238 | 0.432 |
| lossy80-96-sierra2_4a | 200.34 | -59.58% | 0.23113 | +0.21673 | 0.33675 | 0.2551 | 0.186 |
| ff-64-none | 361.73 | -27.02% | 0.03056 | +0.01615 | 0.04669 | 0.0246 | 0.135 |
| lossy80-64-none | 178.65 | -63.96% | 0.26096 | +0.24656 | 0.43000 | 0.2798 | 0.187 |
| ff-32-none | 278.92 | -43.73% | 0.10306 | +0.08865 | 0.16436 | 0.0325 | 0.131 |
| lossy80-32-none | 145.01 | -70.74% | 0.31425 | +0.29985 | 0.49306 | 0.2707 | 0.166 |
| ff-32-sierra2_4a | 281.81 | -43.14% | 0.08361 | +0.06920 | 0.12843 | 0.0427 | 0.438 |
| lossy80-32-sierra2_4a | 146.51 | -70.44% | 0.28809 | +0.27368 | 0.42970 | 0.2525 | 0.168 |
| gifski-95 | 477.49 | -3.66% | 0.16385 | +0.14944 | 0.18281 | 0.2647 | 0.249 |
| gifski-98 | 501.35 | +1.15% | 0.14990 | +0.13549 | 0.18126 | 0.2752 | 0.271 |
| gifski-99 | 501.35 | +1.15% | 0.14990 | +0.13549 | 0.18126 | 0.2752 | 0.263 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 9025.90 | -13.99% | 2.34210 | +0.73175 | 3.51652 | 1.8845 | 0.816 |
| lossy80-224-none | 8187.09 | -21.98% | 2.79946 | +1.18911 | 4.26534 | 2.5538 | 4.481 |
| ff-224-sierra2_4a | 10160.86 | -3.17% | 1.81027 | +0.19992 | 2.97459 | 5.1601 | 2.027 |
| lossy80-224-sierra2_4a | 9252.08 | -11.83% | 2.23226 | +0.62191 | 3.39302 | 5.4290 | 4.962 |
| ff-192-none | 8753.60 | -16.58% | 2.82306 | +1.21271 | 4.42369 | 1.9755 | 0.695 |
| lossy80-192-none | 7963.63 | -24.11% | 3.27607 | +1.66572 | 4.96800 | 2.6533 | 4.510 |
| ff-192-sierra2_4a | 9874.04 | -5.91% | 2.16584 | +0.55549 | 3.48040 | 5.5340 | 1.778 |
| lossy80-192-sierra2_4a | 9007.50 | -14.16% | 2.56500 | +0.95464 | 3.80017 | 5.7894 | 5.111 |
| ff-160-none | 8424.63 | -19.72% | 3.18958 | +1.57923 | 4.92228 | 2.0620 | 0.690 |
| lossy80-160-none | 7657.54 | -27.03% | 3.65909 | +2.04874 | 5.35719 | 2.7266 | 4.612 |
| ff-160-sierra2_4a | 9559.52 | -8.90% | 2.56610 | +0.95575 | 4.35175 | 6.2144 | 1.604 |
| lossy80-160-sierra2_4a | 8718.49 | -16.92% | 2.96682 | +1.35647 | 4.48607 | 6.4369 | 4.753 |
| ff-128-none | 7845.60 | -25.24% | 3.86691 | +2.25656 | 5.65788 | 2.1501 | 0.612 |
| lossy80-128-none | 7009.29 | -33.21% | 4.24680 | +2.63645 | 5.81210 | 2.7430 | 3.980 |
| ff-96-none | 7379.97 | -29.67% | 4.78521 | +3.17486 | 7.19545 | 2.1040 | 0.573 |
| lossy80-96-none | 6571.58 | -37.38% | 5.16875 | +3.55840 | 7.59830 | 2.7804 | 3.939 |
| ff-96-sierra2_4a | 8450.12 | -19.48% | 4.27295 | +2.66260 | 6.49524 | 7.3328 | 1.656 |
| lossy80-96-sierra2_4a | 7559.18 | -27.97% | 4.59476 | +2.98440 | 6.56735 | 7.5192 | 4.381 |
| ff-64-none | 6794.75 | -35.25% | 6.15061 | +4.54026 | 9.21171 | 2.0147 | 0.607 |
| lossy80-64-none | 5933.34 | -43.46% | 6.50494 | +4.89458 | 9.59096 | 2.6704 | 3.581 |
| ff-32-none | 5423.43 | -48.32% | 11.00450 | +9.39415 | 16.38051 | 2.6061 | 0.520 |
| lossy80-32-none | 4633.05 | -55.85% | 11.37555 | +9.76520 | 16.79696 | 3.1965 | 2.800 |
| ff-32-sierra2_4a | 6264.94 | -40.30% | 12.20276 | +10.59240 | 18.93744 | 9.4866 | 1.293 |
| lossy80-32-sierra2_4a | 5385.38 | -48.68% | 12.42852 | +10.81817 | 19.46803 | 9.6316 | 3.069 |
| gifski-95 | 8772.51 | -16.40% | 2.14158 | +0.53123 | 2.52088 | 2.0782 | 3.526 |
| gifski-98 | 8832.07 | -15.84% | 1.80581 | +0.19546 | 2.05373 | 2.1561 | 3.381 |
| gifski-99 | 8832.07 | -15.84% | 1.80581 | +0.19546 | 2.05373 | 2.1561 | 3.323 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · c18c7fd

Concurrent run, up to 5 clips at once.

BD-rate support points, both palette modes every 32 colors and gifski Q95, Q98, Q99

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| ff-224-none | 435.24 | -50.33% | 0.13598 | +0.03072 | 0.26250 | 0.1802 | 0.246 |
| lossy80-224-none | 423.66 | -51.66% | 0.13657 | +0.03132 | 0.26271 | 0.1804 | 1.188 |
| ff-224-sierra2_4a | 903.00 | +3.04% | 0.12767 | +0.02242 | 0.23243 | 0.4117 | 0.743 |
| lossy80-224-sierra2_4a | 818.50 | -6.60% | 0.12902 | +0.02376 | 0.23245 | 0.4122 | 1.870 |
| ff-192-none | 407.65 | -53.48% | 0.19740 | +0.09214 | 0.35827 | 0.1910 | 0.256 |
| lossy80-192-none | 398.14 | -54.57% | 0.19801 | +0.09276 | 0.35973 | 0.1913 | 1.182 |
| ff-192-sierra2_4a | 880.09 | +0.43% | 0.18956 | +0.08430 | 0.34530 | 0.4510 | 0.715 |
| lossy80-192-sierra2_4a | 795.25 | -9.25% | 0.19058 | +0.08533 | 0.34536 | 0.4514 | 1.744 |
| ff-160-none | 386.48 | -55.90% | 0.24517 | +0.13992 | 0.48564 | 0.1881 | 0.248 |
| lossy80-160-none | 375.33 | -57.17% | 0.24595 | +0.14069 | 0.48640 | 0.1882 | 1.065 |
| ff-160-sierra2_4a | 889.57 | +1.51% | 0.24019 | +0.13493 | 0.50962 | 0.4900 | 0.683 |
| lossy80-160-sierra2_4a | 785.81 | -10.33% | 0.24052 | +0.13527 | 0.50983 | 0.4905 | 1.516 |
| ff-128-none | 359.39 | -58.99% | 0.32398 | +0.21873 | 0.59568 | 0.1943 | 0.223 |
| lossy80-128-none | 345.41 | -60.59% | 0.32650 | +0.22125 | 0.59785 | 0.1945 | 0.971 |
| ff-96-none | 343.87 | -60.76% | 0.45060 | +0.34534 | 0.98162 | 0.2241 | 0.246 |
| lossy80-96-none | 331.36 | -62.19% | 0.45104 | +0.34579 | 0.98148 | 0.2241 | 0.976 |
| ff-96-sierra2_4a | 847.58 | -3.28% | 0.38060 | +0.27535 | 0.78653 | 0.5797 | 0.684 |
| lossy80-96-sierra2_4a | 734.36 | -16.20% | 0.38133 | +0.27608 | 0.78780 | 0.5799 | 1.498 |
| ff-64-none | 302.66 | -65.46% | 0.68923 | +0.58398 | 1.40767 | 0.3563 | 0.225 |
| lossy80-64-none | 289.87 | -66.92% | 0.68923 | +0.58397 | 1.40773 | 0.3563 | 0.797 |
| ff-32-none | 250.48 | -71.42% | 2.05728 | +1.95203 | 4.81010 | 0.2435 | 0.223 |
| lossy80-32-none | 238.39 | -72.80% | 2.05728 | +1.95203 | 4.81011 | 0.2435 | 0.707 |
| ff-32-sierra2_4a | 1099.21 | +25.43% | 1.91459 | +1.80934 | 4.65036 | 1.7059 | 0.650 |
| lossy80-32-sierra2_4a | 915.50 | +4.47% | 1.91459 | +1.80934 | 4.65036 | 1.7059 | 1.224 |
| gifski-95 | 619.13 | -29.35% | 0.20129 | +0.09604 | 0.34567 | 0.2179 | 0.660 |
| gifski-98 | 654.33 | -25.34% | 0.13152 | +0.02627 | 0.17395 | 0.2404 | 0.950 |
| gifski-99 | 654.33 | -25.34% | 0.13152 | +0.02627 | 0.17395 | 0.2404 | 0.786 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 7130.33 | -59.84% | 3.22346 | +1.53339 | 5.02715 | 1.2137 | 10.667 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 2561.62 | -32.71% | 0.93750 | -0.35396 | 1.68043 | 1.0224 | 4.974 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 3289.45 | -75.00% | 3.84919 | +2.79246 | 4.29018 | 0.7101 | 3.872 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 23797.17 | -37.14% | 3.28041 | +1.94670 | 3.63631 | 0.9635 | 8.572 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 2883.42 | -57.97% | 1.31963 | +0.81152 | 1.61081 | 1.2331 | 2.079 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 217.96 | -88.84% | 0.63613 | -0.26086 | 0.74579 | 0.0000 | 0.919 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 2155.03 | -59.30% | 1.54401 | +0.91826 | 1.98290 | 1.1125 | 3.305 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 5594.16 | -35.62% | 1.47689 | +0.19119 | 2.26423 | 1.7696 | 8.743 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 377.76 | -23.79% | 0.02665 | +0.01224 | 0.03771 | 0.0220 | 1.193 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 5966.05 | -43.15% | 4.50861 | +2.89826 | 5.53138 | 1.5152 | 5.013 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 12

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r12 | 433.22 | -50.57% | 0.17360 | +0.06835 | 0.31278 | 0.1847 | 2.120 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 7623.81 | -57.06% | 2.78440 | +1.09434 | 4.35951 | 1.2029 | 11.147 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 2756.32 | -27.60% | 0.81502 | -0.47644 | 1.51614 | 0.9970 | 5.042 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 3557.02 | -72.96% | 3.32621 | +2.26949 | 3.72263 | 0.7093 | 4.101 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 24654.35 | -34.87% | 2.86735 | +1.53363 | 3.17087 | 0.9924 | 9.415 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 3056.32 | -55.45% | 1.16374 | +0.65562 | 1.45187 | 1.2200 | 2.282 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 218.50 | -88.81% | 0.61785 | -0.27914 | 0.71186 | 0.0000 | 1.014 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 2319.98 | -56.18% | 1.36870 | +0.74294 | 1.77578 | 1.0838 | 4.298 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 5924.86 | -31.81% | 1.31062 | +0.02491 | 2.04169 | 1.7325 | 12.975 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 385.86 | -22.15% | 0.02340 | +0.00899 | 0.03243 | 0.0218 | 1.427 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 6214.80 | -40.78% | 3.81802 | +2.20767 | 4.63314 | 1.5239 | 7.749 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 10

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r10 | 445.17 | -49.20% | 0.15224 | +0.04698 | 0.26768 | 0.1862 | 2.907 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 8860.48 | -50.10% | 1.92081 | +0.23075 | 3.00610 | 1.1780 | 13.869 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 3172.20 | -16.67% | 0.59947 | -0.69199 | 1.14628 | 0.9327 | 5.912 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 4374.11 | -66.75% | 2.26134 | +1.20461 | 2.56196 | 0.6991 | 5.550 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 27011.02 | -28.65% | 2.08472 | +0.75101 | 2.30993 | 1.0644 | 9.307 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 3626.82 | -47.13% | 0.84786 | +0.33975 | 1.07258 | 1.1851 | 2.870 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 220.26 | -88.72% | 0.57516 | -0.32183 | 0.63867 | 0.0000 | 1.012 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 2680.76 | -49.37% | 1.02894 | +0.40319 | 1.37011 | 1.0273 | 3.643 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 6697.32 | -22.92% | 0.98622 | -0.29949 | 1.59379 | 1.6428 | 9.878 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 416.24 | -16.02% | 0.01614 | +0.00173 | 0.02261 | 0.0208 | 1.226 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 6893.05 | -34.31% | 2.47277 | +0.86242 | 2.90321 | 1.4843 | 5.476 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 6

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r6 | 466.68 | -46.75% | 0.11825 | +0.01300 | 0.19871 | 0.1907 | 2.395 |

### full · aerial.mkv (144ff4960e0b) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 15350.37 | -13.54% | 0.78328 | -0.90679 | 1.13987 | 1.4888 | 12.777 |

### full · edit.mkv (39f4159b8f9a) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 4307.47 | +13.15% | 0.21927 | -1.07219 | 0.47958 | 0.7321 | 5.151 |

### full · egret.mkv (528cde313cbb) · 640×368, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 8680.01 | -34.02% | 0.78294 | -0.27378 | 0.80541 | 1.0487 | 4.299 |

### full · elephant.mkv (d474844ef844) · 854×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 34652.30 | -8.46% | 1.10283 | -0.23088 | 1.21436 | 1.5915 | 6.647 |

### full · flight.mkv (9245ce00569b) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 5958.11 | -13.15% | 0.30659 | -0.20153 | 0.35025 | 1.1112 | 2.346 |

### full · orbit.mkv (888c4362a17f) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 223.11 | -88.58% | 0.52866 | -0.36834 | 0.55762 | 0.0000 | 0.871 |

### full · sunset.mkv (8f4270b88bc6) · 512×288, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 4276.82 | -19.22% | 0.42084 | -0.20492 | 0.55043 | 0.9968 | 4.870 |

### full · surf.mkv (33913319eb0e) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 9005.28 | +3.64% | 0.45705 | -0.82866 | 0.73378 | 1.4477 | 9.525 |

### full · terminal.mkv (be9b7b602eef) · 640×360, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 458.67 | -7.46% | 0.00922 | -0.00519 | 0.01356 | 0.0177 | 1.227 |

### full · train.mkv (b84df1fc4045) · 270×480, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 9624.89 | -8.28% | 0.88069 | -0.72966 | 1.11605 | 2.0587 | 4.334 |

### full · wiki.mkv (48934b47eba0) · 854×408, 100 frames · c18c7fd

Concurrent run, up to 2 clips at once.

BD-rate support point, unchanged i62 encoder --rate 0

| Method | KB | Δ size | DSSIM ×1000 | Δ DSSIM ×1000 | p95 | Flicker | s |
|:--|--:|--:|--:|--:|--:|--:|--:|
| review-r0 | 570.32 | -34.92% | 0.07710 | -0.02815 | 0.13203 | 0.1943 | 2.359 |
