# GIF89a experiment log

All clips use an identical 20 fps RGB24 reference. Quick runs use up to 40 frames and 320 px width. Full runs use every frame at original resolution. Lower is better in every numeric column. Deltas compare against the same clip's FFmpeg 256-color sierra2_4a output. KB means 1,000 bytes. DSSIM and its 95th percentile are scaled by 1,000. Flicker is RMS error in consecutive RGB changes on a 3×3 near-static source mask, in 8-bit levels. A dash means no static observations. Elapsed seconds measure the encoder process, excluding source preparation, metric calculation and, for lossy80, creation of the FFmpeg input. A star marks an uncommitted change. Logs include rejected trials.

Apple Silicon, FFmpeg 9.1, gifsicle 1.99 (-O3 --lossy=80), gifski 1.34.0, dssim-core 3.5.1.
