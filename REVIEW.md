# Encoder review follow-up

The released source at `6024a26` matches iteration 62. [Measurements and decisions](BENCHMARKS.md) include the rejected trials. The [comparison viewer](REPORT.html) labels the pre-review build i44. All comparisons below are on measured outputs.

## Correctness

| Finding | Outcome |
|---|---|
| Motion discount could invalidate the early exit | Fixed in i46. For initial penalty P and squared motion M, the maximum discount is min(0.5 P, 0.24 M / (1 + M)). The second bound follows from nonnegative residual motion error. The test includes a pixel for which an exact repaint wins only after the discount. The invalid region does not imply a visible trail for every affected pixel. |
| Shot-specific bit prices and rate zero | i50 calibrates once using the full-clip palette and applies the same bit price to the partition decision. Exact palettes skip lossy changes. Zero rate bypasses lossy phrase refinement and gives bytes zero weight in partition choice. Quantization and lossless compression still run. No guarantee of monotonic file sizes follows from a greedy search. |
| Timed holds and crops | i47 emits a transparent 1×1 global-table image on an unchanged frame. This saves 768 bytes in a local shot with the original 8-bit table. The encoder prices the refined crop before committing its descriptor. Re-cropping costs a bounds scan and can change the accepted reconstruction. |
| LIFO continuation ties | i48 prefers transparency when both extensions display the same held pixel. This also changes subsequent phrase choices, so the overall change can affect quality. |
| Sampling and lightness | i49 keeps aligned sample positions between frames and uses the high half of a scaled random product within each stratum. This avoids fixed-column aliasing and power-of-two modulo patterns. All 16 lightness bins cover intervals. |
| Short final shots | Kept the tail guard for gradual drift. A genuine last-frame cut may need a different palette. Both complete candidates are measured, including table overhead. |
| Empty and duplicate slots | i51 reseeds empty clusters from high-error colors, removes rounded duplicates and refills from distinct residual samples. A full-input scan protects rare colors on shots with at most 255 distinct values. |
| Command line | Equivalent frame-rate fractions compare numerically. Inputs without a video stream produce an argument error, including with explicit `--fps`. |

## Performance and compression

- i39 had been reverted after paired timings. i56 retries dictionary reuse with the smaller pair table, tags transparent transitions and compares candidate masks through the first failed extension, including the symbol that failed. i57 shrinks tree nodes to 16 bytes, starts with the canvas distance rounded up by one floating-point step to retain tie order, and omits unused second moments during Lloyd updates. These changes saved memory but did not measurably reduce wall time by themselves.
- i58 runs a bounded pool per competing partition. Workers own their dictionaries and receive immutable copies of finalized rectangles. The producer retains sequential canvas decisions and writes results in frame order. Across five short clips, the sum of mean paired times fell from 3.220 to 1.930 seconds.
- i59 permits a saturated dictionary to keep encoding until an adaptive reset. Each additional miss costs 12 bits. The search limits a candidate to 65,534 bits. This saved 7,227 bytes on eight short clips with identical decoded pixels. The i60 wildcard mask gained just 124 more bytes and was dropped.
- i61 remaps the final code stream and local table after selecting the transparency mask. This preserves the phrase sequence and uses narrower literal and dictionary codes. Low-color global palettes also shrink. i62 keeps one row of reset costs per worker. Sparse hash clearing, whole-program LTO with abort on panic, and caching complete Oklab conversions did not improve the paired timing totals.
- Square-root sample weights and frequent-color pinning hurt full-resolution wiki DSSIM. Principal-axis splitting increased both total size and mean DSSIM on the short set. Serpentine four-neighbor diffusion was retained for its size and flicker tradeoff. The full wiki default changed from 600,751 to 532,735 bytes with DSSIM ×1000 rising from 0.09256 to 0.09445. Gifski Q100 remains better on this clip by DSSIM.

## Open questions

Sharing palettes across recurring shots, preserving colors across palette changes, diffusing phrase residuals and lossy trimming of distant border updates remain untested. The current crop only removes transparent borders. The k-d tree is still recursive and the cube roots still use the standard library. Approximate cube roots can move nearest-color decisions. Neither frame coalescing nor alternating delays were enabled. Both would change the original one-image-per-frame, exact-uniform-delay contract.
