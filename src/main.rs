mod clip;
mod color;
mod gif;
mod rdo;
mod sweep;
mod timing;
use clip::{Clip, Source};
use color::{lab, linear_table, Colors, Palette};
use gif::{Gif, Pool};
use std::{env, fs, io, sync::Arc};
use timing::Over50Fps;

const USAGE: &str = "\
Usage:
  supergif --ppm input.ppm --timestamps timestamps.txt [--rate 0..12] [--over-50fps clamp|slowdown|keep] output.gif
  supergif input.ppm timestamps.txt [--rate 0..12] [--over-50fps clamp|slowdown|keep] output.gif";

// Repainting can reduce the temporal penalty. Its motion residual is
// nonnegative, so the discount cannot exceed either of these two bounds.
fn hold_bound(penalty: f32, change: f32) -> f32 {
    penalty - (0.5 * penalty).min(0.24 * change / (1. + change))
}

fn encode(w: usize, h: usize, delays: &[usize], src: Clip, rate: f32) -> io::Result<Vec<u8>> {
    let lut = linear_table();
    let stride = 3 * w * h;
    assert_eq!(delays.len(), src.len() / stride);
    let mut cuts = vec![0];
    let mut last = [0usize; 1024];
    let mut start = last;
    let mut frame = vec![0; stride];
    let mut previous = Vec::new();
    let mut colors = Some(Colors::new());
    for t in 0..src.len() / stride {
        src.read(t * stride, &mut frame)?;
        let mut hist = [0usize; 1024];
        let sample = (w * h / 1024).max(1);
        for i in color::samples(w * h, sample) {
            let [l, a, b] = lab(&frame[3 * i..], &lut);
            let bin = |x: f32| ((x / 6. + 4.) as usize).min(7);
            hist[((l * 0.16) as usize).min(15) * 64 + bin(a) * 8 + bin(b)] += 1;
        }
        let variation = |ref_hist: &[usize]| {
            hist.iter()
                .zip(ref_hist)
                .map(|(a, b)| a.abs_diff(*b))
                .sum::<usize>()
        };
        let len = t - cuts.last().unwrap() / stride;
        let samples = (w * h).div_ceil(sample);
        if t == 0 {
            start = hist;
        }
        if (len >= 4 && variation(&last) > samples)
            || (len >= 12 && variation(&start) > samples / 2 && t + 8 <= src.len() / stride)
        {
            cuts.push(t * stride);
            start = hist;
        }
        last = hist;
        // Discover exact colors during the existing scene scan. Revisit
        // only changed spans and stop comparing once a 256th color occurs.
        if let Some(set) = colors.as_mut() {
            const SPAN: usize = 3 * 512;
            let exact = frame.chunks(SPAN).enumerate().all(|(i, span)| {
                let offset = i * SPAN;
                previous.get(offset..offset + span.len()) == Some(span)
                    || set.scan(span.as_chunks::<3>().0)
            });
            if exact {
                previous.resize(stride, 0);
                std::mem::swap(&mut frame, &mut previous);
            } else {
                colors = None;
                previous = Vec::new();
            }
        }
    }
    drop(frame);
    drop(previous);
    cuts.push(src.len());
    // Calibrate once before choosing the shot boundaries. Both complete
    // candidates pay the same price for a bit, including local tables.
    let reference = Palette::from_scan(src, &lut, colors)?;
    let rate = rate * (reference.noise / 1.15).clamp(0.10, 1.85);
    let competing = cuts.len() > 2 && !reference.exact;
    let cpus = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .clamp(1, 16);
    let main_threads = if competing { 2 } else { 1 };
    let pool = Arc::new(Pool::new(cpus.saturating_sub(main_threads), cpus));
    let try_partition = |bounds: &[usize]| -> io::Result<_> {
        // A GIF global table can be used by any image without a local
        // table, even when the first image itself needs a local table.
        let longest = bounds.windows(2).rev().max_by_key(|p| p[1] - p[0]).unwrap();
        let local_table;
        let global = if bounds.len() == 2 {
            &reference
        } else {
            local_table = Palette::train(src.slice(longest[0]..longest[1]), &lut)?;
            &local_table
        };
        let mut gif = Gif::with_pool(w, h, &global.rgb, Arc::clone(&pool));
        let mut error = 0.;
        for pair in bounds.windows(2) {
            let slice = src.slice(pair[0]..pair[1]);
            let shot_delays = &delays[pair[0] / stride..pair[1] / stride];
            let local;
            let pal = if pair == longest {
                gif.use_global();
                global
            } else {
                local = Palette::train(slice, &lut)?;
                gif.set_local(&local.rgb);
                &local
            };
            error += encode_shot(&mut gif, (w, h), shot_delays, slice, rate, pal, competing)?;
        }
        let bytes = gif.finish();
        let cost = error + bytes.len() as f64 * 8. * (0.11 * rate) as f64;
        Ok((bytes, cost))
    };
    let full = || try_partition(&[0, src.len()]);
    if !competing {
        return Ok(full()?.0);
    }
    // No canvas or dictionary is shared by the two complete alternatives.
    std::thread::scope(|scope| {
        let handle = scope.spawn(full);
        let local = try_partition(&cuts);
        let global = handle.join().unwrap();
        let (local, global) = (local?, global?);
        Ok(if local.1 < global.1 {
            local.0
        } else {
            global.0
        })
    })
}

fn encode_shot(
    out: &mut Gif,
    (w, h): (usize, usize),
    delays: &[usize],
    src: Clip,
    rate: f32,
    pal: &Palette,
    score: bool,
) -> io::Result<f64> {
    if pal.exact {
        encode_exact(out, (w, h), delays, src, pal)?;
        return Ok(0.);
    }
    let lut = linear_table();
    let mut error = 0.;
    let textured = cfg!(feature = "experimental-texture") && pal.textured;
    let mut lookup = color::Lookup::new(pal, src.len() / 3);
    let mut nearest = vec![u32::MAX; 65536];
    let mut canvas = vec![255; w * h];
    let mut targets = vec![rdo::Target::default(); w * h];
    let mut indices = vec![0; w * h];
    let mut prev = vec![[0.; 3]; w * h];
    // Diffusion never reaches beyond the following scanline.
    let mut err = vec![[0.; 3]; w];
    let mut below = vec![[0.; 3]; w];
    let mut up_dist = vec![0f32; w];
    let mut down_dist = vec![0f32; w];
    let mut row_h = vec![0f32; w + 1];
    let stride = 3 * w * h;
    // Direct-mapped RGB -> Oklab cache: skips 3x cbrtf for any recently seen
    // color across scanlines and frames while remaining bit-exact.
    let mut lab_cache = vec![(0u32, [0f32; 3]); 4096];
    let n_frames = delays.len();
    let mut cur_rgb = vec![0u8; stride];
    let mut cur_lab = vec![[0f32; 3]; w * h];
    let mut next_rgb = vec![0u8; stride];
    let mut next_lab = vec![[0f32; 3]; w * h];
    let mut prev_rgb = Vec::new();
    let mut cur_dup = false;
    let mut next_dup = false;

    let convert_frame = |rgb_buf: &[u8],
                         ref_rgb: &[u8],
                         ref_lab: &[color::Lab],
                         out_lab: &mut [color::Lab],
                         cache: &mut [(u32, color::Lab)]| {
        let mut run_rgb = [0u8; 3];
        let mut run_lab = lab(&run_rgb, &lut);
        let mut to_lab = |rgb: [u8; 3]| -> color::Lab {
            if rgb == run_rgb {
                return run_lab;
            }
            let tag = u32::from_le_bytes([rgb[0], rgb[1], rgb[2], 1]);
            let slot = &mut cache[(tag.wrapping_mul(2654435761) >> 20) as usize];
            let val = if slot.0 == tag {
                slot.1
            } else {
                let v = lab(&rgb, &lut);
                *slot = (tag, v);
                v
            };
            run_rgb = rgb;
            run_lab = val;
            val
        };
        if ref_rgb.is_empty() {
            for (&rgb, dst) in rgb_buf.as_chunks::<3>().0.iter().zip(out_lab) {
                *dst = to_lab(rgb);
            }
        } else {
            for (((&rgb, &old_rgb), &old_lab), dst) in rgb_buf
                .as_chunks::<3>()
                .0
                .iter()
                .zip(ref_rgb.as_chunks::<3>().0.iter())
                .zip(ref_lab)
                .zip(out_lab)
            {
                *dst = if rgb == old_rgb { old_lab } else { to_lab(rgb) };
            }
        }
    };

    if n_frames > 0 {
        src.read(0, &mut cur_rgb)?;
        convert_frame(&cur_rgb, &[], &[], &mut cur_lab, &mut lab_cache);
    }
    if n_frames > 1 {
        src.read(stride, &mut next_rgb)?;
        if next_rgb == cur_rgb {
            next_dup = true;
        } else {
            convert_frame(&next_rgb, &cur_rgb, &cur_lab, &mut next_lab, &mut lab_cache);
        }
    }

    for (t, &delay) in delays.iter().enumerate() {
        if !cur_dup {
            // A duplicate still counts as the very next frame for temporal
            // pricing. Reuse these pixels for lookahead before emitting a hold.
            let future = if t + 1 < n_frames {
                Some(if next_dup {
                    cur_lab.as_slice()
                } else {
                    next_lab.as_slice()
                })
            } else {
                None
            };
            let pixels = cur_lab.as_slice();
            let frame = cur_rgb.as_slice();
            err.fill([0.; 3]);
            up_dist.fill(0.);
            for y in 0..h {
                below.fill([0.; 3]);
                let row = &pixels[y * w..(y + 1) * w];
                row_h[0] = 0.;
                for x in 1..w {
                    row_h[x] = color::distance(row[x - 1], row[x]);
                }
                row_h[w] = 0.;
                if y + 1 < h {
                    let next_row = &pixels[(y + 1) * w..(y + 2) * w];
                    for x in 0..w {
                        down_dist[x] = color::distance(row[x], next_row[x]);
                    }
                } else {
                    down_dist.fill(0.);
                }
                let reverse = y % 2 == 1;
                for k in 0..w {
                    let col = if reverse { w - 1 - k } else { k };
                    let i = y * w + col;
                    let p = pixels[i];
                    let activity =
                        0.5 * (row_h[col] + row_h[col + 1] + up_dist[col] + down_dist[col]);
                    let strength = 0.98 * (1. - activity / 3.).max(0.);
                    // Keep the original diffusion on smooth patches. In the
                    // experiment, resume it above the undithered transition
                    // band and raise the bit price as detail increases.
                    let (diffuse, mask) = if textured {
                        let texture = (activity - 4.).max(0.) / (activity + 12.);
                        (strength + 0.78 * texture, 0.53 + 1.52 * texture)
                    } else {
                        (strength, 1.)
                    };
                    let x = std::array::from_fn(|j| p[j] + diffuse * err[col][j]);

                    let old = canvas[i];
                    let same = prev[i] == p;
                    let change = if same {
                        0.
                    } else {
                        color::distance(p, prev[i])
                    };
                    // The steeper temporal penalty limits flicker when the
                    // source barely moves but the diffused error changes.
                    let mut penalty = rate
                        * if textured {
                            0.75 * mask + if same { 5. } else { 5. / (1. + change * 10.) }
                        } else {
                            if same {
                                2.75
                            } else {
                                0.75 + 2. / (1. + change * 4.)
                            }
                        };
                    if let Some(next) = future {
                        if old != 255 {
                            // A return to the displayed color would require paying
                            // twice. A persistent movement can amortize this update.
                            let shown = pal.cols[old as usize];
                            let np = next[i];
                            let stay = color::distance(shown, np);
                            let scale = rate + 0.01;
                            let follow_term = if np == p {
                                1.
                            } else {
                                scale / (scale + color::distance(p, np))
                            };
                            penalty *= 1. + 0.70 * (scale / (scale + stay) - follow_term);
                        }
                    }
                    let index = if old != 255 && same {
                        old
                    } else {
                        // The nearest possible squared error is zero. If even that cannot
                        // overcome the temporal penalty, the old index is the exact answer.
                        let old_err = if old == 255 {
                            f32::INFINITY
                        } else {
                            color::distance(x, pal.cols[old as usize])
                        };
                        if old != 255 && old_err <= hold_bound(penalty, change) {
                            old
                        } else {
                            let (idx, d) = if x == p {
                                // Cache only unmodified queries. Full RGB tags distinguish
                                // collisions and 255 is reserved, never an opaque result.
                                let [r, g, b] = frame.as_chunks::<3>().0[i];
                                let key = u32::from_le_bytes([r, g, b, 0]);
                                let cell =
                                    &mut nearest[(key.wrapping_mul(2654435761) >> 16) as usize];
                                if *cell >> 8 == key && *cell as u8 != 255 {
                                    let idx = *cell as u8;
                                    (idx, color::distance(p, pal.cols[idx as usize]))
                                } else {
                                    let pair = lookup.nearest_bounded(x, old_err);
                                    *cell = (key << 8) | pair.0 as u32;
                                    pair
                                }
                            } else {
                                lookup.nearest_bounded(x, old_err)
                            };
                            if old != 255 {
                                // Holding has zero displayed motion. Repainting changes it
                                // by the palette step. Compare both to source motion.
                                let prior = pal.cols[old as usize];
                                let ideal = std::array::from_fn(|k| prior[k] + p[k] - prev[i][k]);
                                let extra =
                                    color::distance(ideal, pal.cols[idx as usize]) - change;
                                penalty +=
                                    (0.24 * extra / (1. + change)).clamp(-0.5 * penalty, penalty);
                            }
                            if old != 255
                                && (old_err <= d + penalty
                                    || (change < 0.3
                                        && color::distance(p, pal.cols[old as usize])
                                            <= color::distance(p, pal.cols[idx as usize])
                                                + penalty))
                            {
                                old
                            } else {
                                idx
                            }
                        }
                    };
                    indices[i] = if index == old { 255 } else { index };
                    targets[i] = rdo::Target {
                        x,
                        penalty,
                        bit_weight: mask * (1. - 0.90 * strength),
                    };
                    if diffuse > 0. {
                        for j in 0..3 {
                            let e = (x[j] - pal.cols[index as usize][j]).clamp(-3., 3.) / 16.;
                            if k + 1 < w {
                                let forward = if reverse { col - 1 } else { col + 1 };
                                err[forward][j] += 7. * e;
                                below[forward][j] += e;
                            }
                            if k > 0 {
                                let back = if reverse { col + 1 } else { col - 1 };
                                below[back][j] += 3. * e;
                            }
                            below[col][j] += 5. * e;
                        }
                    }
                }
                std::mem::swap(&mut err, &mut below);
                std::mem::swap(&mut up_dist, &mut down_dist);
            }
            std::mem::swap(&mut prev, &mut cur_lab);
            std::mem::swap(&mut prev_rgb, &mut cur_rgb);
            out.frame(
                &indices,
                rdo::Model {
                    colors: &pal.cols,
                    targets: &targets,
                    canvas: &mut canvas,
                    lambda: 0.11 * rate,
                },
                delay,
            );
        } else {
            out.hold(delay);
        }
        // Only competing partitions use this sum, including repeated frames.
        if score {
            for (&idx, &p) in canvas.iter().zip(&prev) {
                error += color::distance(pal.cols[idx as usize], p) as f64;
            }
        }
        if t + 1 < n_frames {
            if !next_dup {
                std::mem::swap(&mut cur_rgb, &mut next_rgb);
                std::mem::swap(&mut cur_lab, &mut next_lab);
                cur_dup = false;
            } else {
                cur_dup = true;
            }
            if t + 2 < n_frames {
                if next_rgb.len() != stride {
                    next_rgb.resize(stride, 0);
                }
                src.read((t + 2) * stride, &mut next_rgb)?;
                let (ref_rgb, ref_lab) = if cur_dup {
                    (prev_rgb.as_slice(), prev.as_slice())
                } else {
                    (cur_rgb.as_slice(), cur_lab.as_slice())
                };
                if next_rgb == ref_rgb {
                    next_dup = true;
                } else {
                    next_dup = false;
                    convert_frame(&next_rgb, ref_rgb, ref_lab, &mut next_lab, &mut lab_cache);
                }
            }
        }
    }
    Ok(error)
}

// At zero rate with an exact palette, nearest-color error and hence
// diffusion are zero. Repaint only pixels that changed on the canvas.
fn encode_exact(
    out: &mut Gif,
    (w, h): (usize, usize),
    delays: &[usize],
    src: Clip,
    pal: &Palette,
) -> io::Result<()> {
    let mut colors = Colors::new();
    assert!(colors.scan(&pal.rgb));
    let mut canvas = vec![255; w * h];
    let mut indices = vec![255; w * h];
    let stride = 3 * w * h;
    let mut frame = vec![0; stride];
    let mut previous = vec![0; stride];
    for (pos, &delay) in (0..src.len()).step_by(stride).zip(delays) {
        src.read(pos, &mut frame)?;
        indices.fill(255);
        for (y, row) in frame.chunks_exact(3 * w).enumerate() {
            let start = y * w;
            if pos != 0 && row == &previous[3 * start..3 * (start + w)] {
                continue;
            }
            let mut run = None;
            let mut index = 255;
            for ((&c, &old), target) in row
                .as_chunks::<3>()
                .0
                .iter()
                .zip(&canvas[start..])
                .zip(&mut indices[start..])
            {
                if run != Some(c) {
                    run = Some(c);
                    index = colors.index(c).ok_or_else(clip::changed)?;
                }
                if old != index {
                    *target = index;
                }
            }
        }
        std::mem::swap(&mut frame, &mut previous);
        out.frame(
            &indices,
            rdo::Model {
                colors: &pal.cols,
                targets: &[],
                canvas: &mut canvas,
                lambda: 0.,
            },
            delay,
        );
    }
    Ok(())
}

#[derive(Debug, PartialEq)]
struct Cli {
    ppm: String,
    timestamps: String,
    over_50fps: Over50Fps,
    rate: f32,
    output: String,
}

fn parse_cli(argv: &[String]) -> Result<Cli, String> {
    let mut ppm: Option<String> = None;
    let mut timestamps: Option<String> = None;
    let mut over_50fps: Option<Over50Fps> = None;
    let mut rate: Option<f32> = None;
    let mut positionals: Vec<String> = Vec::new();
    let mut i = 1;
    let mut after_sep = false;

    let take_value = |i: &mut usize, flag: &str| -> Result<String, String> {
        *i += 1;
        argv.get(*i)
            .cloned()
            .ok_or_else(|| format!("missing value for {flag}\n{USAGE}"))
    };

    while i < argv.len() {
        let arg = &argv[i];
        if !after_sep && arg == "--" {
            after_sep = true;
            i += 1;
            continue;
        }
        if !after_sep && arg.starts_with('-') && arg.len() > 1 {
            match arg.as_str() {
                "--ppm" => {
                    if ppm.is_some() {
                        return Err(format!("duplicate option --ppm\n{USAGE}"));
                    }
                    ppm = Some(take_value(&mut i, "--ppm")?);
                }
                "--timestamps" => {
                    if timestamps.is_some() {
                        return Err(format!("duplicate option --timestamps\n{USAGE}"));
                    }
                    timestamps = Some(take_value(&mut i, "--timestamps")?);
                }
                "--over-50fps" => {
                    if over_50fps.is_some() {
                        return Err(format!("duplicate option --over-50fps\n{USAGE}"));
                    }
                    let val = take_value(&mut i, "--over-50fps")?;
                    over_50fps = Some(val.parse()?);
                }
                "--rate" => {
                    if rate.is_some() {
                        return Err(format!("duplicate option --rate\n{USAGE}"));
                    }
                    let val = take_value(&mut i, "--rate")?;
                    rate = Some(
                        val.parse::<f32>()
                            .map_err(|_| format!("invalid --rate value: {val:?}"))?,
                    );
                }
                _ => return Err(format!("unknown option: {arg}\n{USAGE}")),
            }
        } else {
            positionals.push(arg.clone());
        }
        i += 1;
    }

    let rate = rate.unwrap_or(1.0);
    if !(0.0..=12.0).contains(&rate) {
        return Err("rate must be in 0..12".into());
    }
    let over_50fps = over_50fps.unwrap_or(Over50Fps::Clamp);

    let (ppm, timestamps, output) = match (ppm, timestamps, positionals.as_slice()) {
        (Some(p), Some(ts), [out]) => (p, ts, out.clone()),
        (Some(p), None, [ts, out]) => (p, ts.clone(), out.clone()),
        (None, Some(ts), [p, out]) => (p.clone(), ts, out.clone()),
        (None, None, [p, ts, out]) => (p.clone(), ts.clone(), out.clone()),
        _ => return Err(USAGE.into()),
    };

    if ppm == "-" && timestamps == "-" {
        return Err("cannot read both video and timestamps from stdin".into());
    }

    Ok(Cli {
        ppm,
        timestamps,
        over_50fps,
        rate,
        output,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let argv: Vec<_> = env::args().collect();
    if argv.len() == 2 && argv[1] == "--version" {
        println!("supergif {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let cli = parse_cli(&argv)?;

    // Read video and timestamps concurrently so two pipes (e.g. from FFmpeg)
    // can drain simultaneously without deadlocking on OS pipe buffers.
    let (video_res, ts_res) = std::thread::scope(|s| {
        let ts_handle = s.spawn(|| timing::read_timestamps(&cli.timestamps));
        let video_res = Source::open_ppm(&cli.ppm);
        let ts_res = ts_handle.join().unwrap();
        (video_res, ts_res)
    });
    let (w, h, mut source) = video_res?;
    let timestamps = ts_res?;
    if source.frame_count() != timestamps.len() {
        return Err(format!(
            "frame count mismatch: video has {} frames, timestamps file has {}",
            source.frame_count(),
            timestamps.len()
        )
        .into());
    }
    let (kept, delays) = timing::plan_frames(&timestamps, cli.over_50fps)?;
    source.select_frames(&kept);

    let gif = encode(w, h, &delays, source.clip(), cli.rate)?;
    source.check_unchanged()?;
    fs::write(&cli.output, gif)?;
    Ok(())
}

#[test]
fn duplicate_is_lookahead_and_still_gets_a_timed_image() {
    let a = [90; 3];
    let b = [94; 3];
    let mut pal =
        Palette::train(Source::from_memory([a, b].concat(), 3).clip(), &linear_table()).unwrap();
    // Exercise temporal pricing with a controlled two-color palette.
    pal.exact = false;
    let change = color::distance(pal.cols[0], pal.cols[1]);
    let rate = 1.2 * change / (0.75 + 2. / (1. + change * 4.));
    let run = |frames: &[[u8; 3]]| {
        let mut gif = Gif::new(1, 1, &pal.rgb, 1);
        let source = Source::from_memory(frames.concat(), 3);
        let delays = vec![5; frames.len()];
        let error = encode_shot(&mut gif, (1, 1), &delays, source.clip(), rate, &pal, true).unwrap();
        let data = gif.finish();
        let images = data
            .windows(6)
            .filter(|w| *w == [0x21, 0xf9, 4, 5, 5, 0])
            .count();
        assert_eq!(images, frames.len());
        error
    };
    // A single change is too expensive. When B repeats, repaint it on
    // its first occurrence, even if the next distinct frame returns to A.
    assert_eq!(run(&[a, b]), change as f64);
    assert_eq!(run(&[a, b, b, b]), 0.);
    assert_eq!(run(&[a, b, b, a, a]), 0.);
}

#[test]
fn exact_motion_can_beat_the_unadjusted_hold_threshold() {
    // The target moves to a palette entry. Holding costs 0.82 while an
    // exact repaint costs 0.88 before the derivative discount and 0.772 after.
    let (old_err, change, penalty) = (0.82, 0.82, 0.88);
    assert!(old_err < penalty && old_err > hold_bound(penalty, change));
    for cost in [0., 0.01, 0.5, 1., 10.] {
        for delta in [0., 0.1, 1., 10., 100.] {
            for residual in [0., 0.1, 1., 10.] {
                let adjusted =
                    cost + (0.24_f32 * (residual - delta) / (1. + delta)).clamp(-0.5 * cost, cost);
                assert!(hold_bound(cost, delta) <= adjusted);
            }
        }
    }
}

#[test]
fn input_file_matches_memory_and_must_not_change() {
    // Two noisy shots at different brightness, so both partitions compete.
    let (w, h) = (40, 30);
    let stride = 3 * w * h;
    let mut state = 1u32;
    let data: Vec<u8> = (0..stride * 12)
        .map(|i| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 25) as u8 + if i < stride * 6 { 0 } else { 128 }
        })
        .collect();
    let delays = vec![5; 12];
    let mut ppm = Vec::new();
    let header = format!("P6\n{w} {h}\n255\n");
    for frame in data.chunks_exact(stride) {
        ppm.extend_from_slice(header.as_bytes());
        ppm.extend_from_slice(frame);
    }
    let path = env::temp_dir().join(format!("supergif-{}.ppm", std::process::id()));
    fs::write(&path, &ppm).unwrap();
    let (pw, ph, source) = Source::open_ppm(path.to_str().unwrap()).unwrap();
    assert_eq!((pw, ph), (w, h));
    assert!(matches!(source, Source::File { .. }));
    let bytes = encode(w, h, &delays, source.clip(), 1.).unwrap();
    source.check_unchanged().unwrap();
    assert!(
        bytes
            == encode(
                w,
                h,
                &delays,
                Source::from_memory(data, stride).clip(),
                1.
            )
            .unwrap()
    );

    let file = fs::File::options().write(true).open(&path).unwrap();
    let time = file.metadata().unwrap().modified().unwrap();
    file.set_modified(time + std::time::Duration::from_secs(9))
        .unwrap();
    assert!(source.check_unchanged().is_err());
    // A frame that is gone must neither panic nor become a shorter GIF.
    file.set_len((stride * 9) as u64).unwrap();
    assert!(encode(w, h, &delays, source.clip(), 1.).is_err());
    fs::remove_file(path).unwrap();
}

#[test]
fn exact_palettes_match_the_general_path() {
    // With the flag cleared and rate zero, the same palette takes the
    // general path through Oklab and diffusion. It must emit the same bytes.
    let mut state = 7u32;
    let mut random = move |n: usize| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((u64::from(state) * n as u64) >> 32) as usize
    };
    let sizes = [(1, 1), (1, 40), (40, 1), (17, 9), (33, 24)];
    for case in 0..300 {
        let (w, h) = sizes[case % sizes.len()];
        let count = [1, 2, 16, 254, 255, 256][random(6)];
        // Neighboring colors, including black, keep Oklab distances small.
        let colors: Vec<[u8; 3]> = (0..count)
            .map(|i| [i % 7, i / 7 % 6, i / 42].map(|v| (v * (1 + case % 30)) as u8))
            .collect();
        let mut frame: Vec<_> = (0..w * h)
            .map(|i| colors[if case % 2 == 0 { i } else { random(count) } % count])
            .collect();
        let mut src = Vec::new();
        let n_frames = 1 + random(12);
        for _ in 0..n_frames {
            // Zero updates make a duplicate. Others change single pixels, a
            // run, or everything, and can restore an earlier color.
            for _ in 0..random(4) {
                let start = random(w * h);
                let len = [1, 1, w, w * h][random(4)];
                let c = colors[random(count)];
                let end = (start + len).min(w * h);
                frame[start..end].fill(c);
            }
            src.extend(frame.iter().flatten());
        }
        let source = Source::from_memory(src.clone(), 3 * w * h);
        let mut pal = Palette::train(source.clip(), &linear_table()).unwrap();
        let mut distinct = Vec::new();
        for c in src.as_chunks::<3>().0 {
            if !distinct.contains(c) {
                distinct.push(*c);
            }
        }
        assert_eq!(pal.exact, distinct.len() <= 255);
        if !pal.exact {
            continue;
        }
        assert_eq!(pal.rgb, distinct);
        let delays: Vec<usize> = (0..n_frames).map(|i| 2 + (i % 7)).collect();
        let run = |pal: &Palette, rate| {
            let mut gif = Gif::new(w, h, &pal.rgb, 1);
            let error =
                encode_shot(&mut gif, (w, h), &delays, source.clip(), rate, pal, true).unwrap();
            assert_eq!(error, 0.);
            gif.finish()
        };
        let fast = run(&pal, 1.);
        pal.exact = false;
        assert_eq!(fast, run(&pal, 0.), "case {case}");
    }
}

#[test]
fn last_pixel_can_change_the_palette_strategy() {
    // The last span has only one pixel. The second frame is otherwise
    // unchanged, and starts with black just like a zeroed buffer.
    let w = 1025;
    let mut src = Vec::new();
    for _ in 0..2 {
        for x in 0..w {
            src.extend([0u8, 0, (x % 255) as u8]);
        }
    }
    let delays = [5, 5];
    for last in [254u8, 255] {
        *src.last_mut().unwrap() = last;
        let source = Source::from_memory(src.clone(), 3 * w);
        let pal = Palette::train(source.clip(), &linear_table()).unwrap();
        assert_eq!(pal.exact, last == 254);
        let mut gif = Gif::new(w, 1, &pal.rgb, 1);
        let rate = (pal.noise / 1.15).clamp(0.10, 1.85);
        encode_shot(&mut gif, (w, 1), &delays, source.clip(), rate, &pal, false).unwrap();
        assert_eq!(
            encode(w, 1, &delays, source.clip(), 1.).unwrap(),
            gif.finish()
        );
    }
}

#[test]
fn unknown_color_after_training_is_an_input_error() {
    let source = Source::from_memory(vec![1, 2, 3], 3);
    let pal = Palette::train(source.clip(), &linear_table()).unwrap();
    let changed = Source::from_memory(vec![0, 0, 0], 3);
    let mut gif = Gif::new(1, 1, &pal.rgb, 1);
    let err = encode_exact(&mut gif, (1, 1), &[5], changed.clip(), &pal).unwrap_err();
    assert_eq!(err.to_string(), "input changed while encoding");
}

#[test]
fn variable_delays_and_long_delays_are_written_accurately() {
    let frames = [[255, 0, 0], [0, 255, 0], [0, 0, 255]];
    let source = Source::from_memory(frames.concat(), 3);
    let delays = [3, 70000, 12];
    let gif = encode(1, 1, &delays, source.clip(), 1.).unwrap();
    let gces: Vec<u16> = gif
        .windows(6)
        .filter(|w| w[..4] == [0x21, 0xf9, 4, 5])
        .map(|w| u16::from_le_bytes([w[4], w[5]]))
        .collect();
    assert_eq!(gces, vec![3, 65535, 4465, 12]);
}

#[test]
fn cli_parsing_accepts_vfr_modes_and_rejects_fps() {
    let args = |xs: &[&str]| xs.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    assert_eq!(
        parse_cli(&args(&[
            "supergif",
            "--ppm",
            "/dev/fd/3",
            "--timestamps",
            "/dev/fd/4",
            "--over-50fps",
            "slowdown",
            "--rate",
            "2.5",
            "out.gif"
        ]))
        .unwrap(),
        Cli {
            ppm: "/dev/fd/3".into(),
            timestamps: "/dev/fd/4".into(),
            over_50fps: Over50Fps::Slowdown,
            rate: 2.5,
            output: "out.gif".into(),
        }
    );
    assert_eq!(
        parse_cli(&args(&["supergif", "in.ppm", "ts.txt", "out.gif"])).unwrap(),
        Cli {
            ppm: "in.ppm".into(),
            timestamps: "ts.txt".into(),
            over_50fps: Over50Fps::Clamp,
            rate: 1.0,
            output: "out.gif".into(),
        }
    );
    assert_eq!(
        parse_cli(&args(&[
            "supergif",
            "-",
            "--timestamps",
            "ts.txt",
            "--over-50fps",
            "keep",
            "out.gif"
        ]))
        .unwrap(),
        Cli {
            ppm: "-".into(),
            timestamps: "ts.txt".into(),
            over_50fps: Over50Fps::Keep,
            rate: 1.0,
            output: "out.gif".into(),
        }
    );
    for bad in [
        &["supergif", "16", "12", "20", "in.rgb", "out.gif"][..],
        &["supergif", "16", "12", "in.rgb", "ts.txt", "out.gif"][..],
        &["supergif", "-fps", "20", "in.ppm", "ts.txt", "out.gif"][..],
        &["supergif", "--fps", "20", "in.ppm", "ts.txt", "out.gif"][..],
        &["supergif", "--ppm", "a.ppm", "out.gif"][..],
        &["supergif", "--ppm", "-", "--timestamps", "-", "out.gif"][..],
        &[
            "supergif",
            "--ppm",
            "a.ppm",
            "--timestamps",
            "ts.txt",
            "--over-50fps",
            "bad",
            "out.gif",
        ][..],
        &["supergif", "in.ppm", "ts.txt", "--rate", "13", "out.gif"][..],
    ] {
        assert!(parse_cli(&args(bad)).is_err(), "{bad:?}");
    }
}
