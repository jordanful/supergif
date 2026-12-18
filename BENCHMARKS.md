# GIF89a experiment log

All clips use an identical 20 fps RGB24 reference. Quick runs use up to 40 frames and 320 px width. Full runs use every frame at original resolution. Lower is better in every numeric column. Deltas compare against the same clip's FFmpeg 256-color sierra2_4a output. KB means 1,000 bytes. DSSIM and its 95th percentile are scaled by 1,000. Flicker is RMS error in consecutive RGB changes on a 3×3 near-static source mask, in 8-bit levels. A dash means no static observations. Elapsed seconds measure the encoder process, excluding source preparation, metric calculation and, for lossy80, creation of the FFmpeg input. A star marks an uncommitted change. Logs include rejected trials.

Apple Silicon, FFmpeg 9.1, gifsicle 1.99 (-O3 --lossy=80), gifski 1.34.0, dssim-core 3.5.1.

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
