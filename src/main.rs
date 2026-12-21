mod color;
mod gif;
mod rdo;
use color::{lab, linear_table, Palette};
use gif::Gif;
use std::{env, fs};

// Repainting can reduce the temporal penalty. Its motion residual is
// nonnegative, so the discount cannot exceed either of these two bounds.
fn hold_bound(penalty: f32, change: f32) -> f32 {
    penalty - (0.5 * penalty).min(0.24 * change / (1. + change))
}

fn encode(w: usize, h: usize, fps: usize, src: &[u8], rate: f32) -> Vec<u8> {
    let lut = linear_table();
    let stride = 3 * w * h;
    let mut cuts = vec![0];
    let mut last = [0usize; 1024];
    let mut start = last;
    for (t, frame) in src.chunks_exact(stride).enumerate() {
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
    }
    cuts.push(src.len());
    // Calibrate once before choosing the shot boundaries. Both complete
    // candidates pay the same price for a bit, including local tables.
    let reference = Palette::train(src, &lut);
    let rate = rate * (reference.noise / 1.15).clamp(0.10, 1.85);
    let competing = cuts.len() > 2 && !reference.exact;
    let cpus = std::thread::available_parallelism().map_or(1, usize::from);
    let workers = (cpus / if competing { 2 } else { 1 })
        .saturating_sub(1)
        .clamp(1, 8);
    let try_partition = |bounds: &[usize]| {
        // A GIF global table can be used by any image without a local
        // table, even when the first image itself needs a local table.
        let longest = bounds.windows(2).rev().max_by_key(|p| p[1] - p[0]).unwrap();
        let local_table;
        let global = if bounds.len() == 2 {
            &reference
        } else {
            local_table = Palette::train(&src[longest[0]..longest[1]], &lut);
            &local_table
        };
        let mut gif = Gif::new(w, h, &global.rgb, workers);
        let mut error = 0.;
        for pair in bounds.windows(2) {
            let slice = &src[pair[0]..pair[1]];
            let local;
            let pal = if pair == longest {
                gif.use_global();
                global
            } else {
                local = Palette::train(slice, &lut);
                gif.set_local(&local.rgb);
                &local
            };
            error += encode_shot(&mut gif, (w, h), fps, slice, rate, pal, competing);
        }
        let bytes = gif.finish();
        let cost = error + bytes.len() as f64 * 8. * (0.11 * rate) as f64;
        (bytes, cost)
    };
    let full = || try_partition(&[0, src.len()]);
    if !competing {
        return full().0;
    }
    // No canvas or dictionary is shared by the two complete alternatives.
    std::thread::scope(|scope| {
        let handle = scope.spawn(full);
        let local = try_partition(&cuts);
        let global = handle.join().unwrap();
        if local.1 < global.1 {
            local.0
        } else {
            global.0
        }
    })
}

fn encode_shot(
    out: &mut Gif,
    (w, h): (usize, usize),
    fps: usize,
    src: &[u8],
    rate: f32,
    pal: &Palette,
    score: bool,
) -> f64 {
    let lut = linear_table();
    let mut error = 0.;
    // On an exact palette no distortion budget is necessary.
    let rate = if pal.exact { 0. } else { rate };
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
    let mut last = &[][..];
    let mut frames = src
        .chunks_exact(3 * w * h)
        .map(|frame| {
            if frame == last {
                return None;
            }
            last = frame;
            let pixels: Vec<_> = frame
                .as_chunks::<3>()
                .0
                .iter()
                .map(|rgb| lab(rgb, &lut))
                .collect();
            Some((frame, pixels))
        })
        .peekable();
    while let Some(current) = frames.next() {
        if let Some((frame, pixels)) = current {
            // A duplicate still counts as the very next frame for temporal
            // pricing. Reuse these pixels for lookahead before emitting a hold.
            let future = frames.peek().map(|next| match next {
                Some((_, p)) => p.as_slice(),
                None => pixels.as_slice(),
            });
            err.fill([0.; 3]);
            for y in 0..h {
                below.fill([0.; 3]);
                let reverse = y % 2 == 1;
                for k in 0..w {
                    let col = if reverse { w - 1 - k } else { k };
                    let i = y * w + col;
                    let p = pixels[i];
                    let activity = 0.5
                        * (color::distance(p, pixels[if col == 0 { i } else { i - 1 }])
                            + color::distance(p, pixels[if col + 1 == w { i } else { i + 1 }])
                            + color::distance(p, pixels[if y == 0 { i } else { i - w }])
                            + color::distance(p, pixels[if y + 1 == h { i } else { i + w }]));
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
                    let change = color::distance(p, prev[i]);
                    // The steeper temporal penalty limits flicker when the
                    // source barely moves but the diffused error changes.
                    let mut penalty = rate
                        * if textured {
                            0.75 * mask + 5. / (1. + change * 10.)
                        } else {
                            0.75 + 2. / (1. + change * 4.)
                        };
                    if let Some(next) = future {
                        if old != 255 {
                            // A return to the displayed color would require paying
                            // twice. A persistent movement can amortize this update.
                            let shown = pal.cols[old as usize];
                            let stay = color::distance(shown, next[i]);
                            let follow = color::distance(p, next[i]);
                            let scale = rate + 0.01;
                            penalty *=
                                1. + 0.70 * (scale / (scale + stay) - scale / (scale + follow));
                        }
                    }
                    // The nearest possible squared error is zero. If even that cannot
                    // overcome the temporal penalty, the old index is the exact answer.
                    let old_err = if old == 255 {
                        f32::INFINITY
                    } else {
                        color::distance(x, pal.cols[old as usize])
                    };
                    let index = if old != 255
                        && (prev[i] == p || old_err <= hold_bound(penalty, change))
                    {
                        old
                    } else {
                        let (idx, d) = if x == p {
                            // Cache only unmodified queries. Full RGB tags distinguish
                            // collisions and 255 is reserved, never an opaque result.
                            let [r, g, b] = frame.as_chunks::<3>().0[i];
                            let key = u32::from_le_bytes([r, g, b, 0]);
                            let cell = &mut nearest[(key.wrapping_mul(2654435761) >> 16) as usize];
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
                            let extra = color::distance(ideal, pal.cols[idx as usize]) - change;
                            penalty +=
                                (0.24 * extra / (1. + change)).clamp(-0.5 * penalty, penalty);
                        }
                        if old != 255
                            && (old_err <= d + penalty
                                || (change < 0.3
                                    && color::distance(p, pal.cols[old as usize])
                                        <= color::distance(p, pal.cols[idx as usize]) + penalty))
                        {
                            old
                        } else {
                            idx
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
            }
            prev = pixels;
            out.frame(
                &indices,
                rdo::Model {
                    colors: &pal.cols,
                    targets: &targets,
                    canvas: &mut canvas,
                    lambda: 0.11 * rate,
                },
                100 / fps,
            );
        } else {
            out.hold(100 / fps);
        }
        // Only competing partitions use this sum, including repeated frames.
        if score {
            for (&idx, &p) in canvas.iter().zip(&prev) {
                error += color::distance(pal.cols[idx as usize], p) as f64;
            }
        }
    }
    error
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let argv: Vec<_> = env::args().collect();
    if argv.len() == 2 && argv[1] == "--version" {
        println!("supergif {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if argv.len() != 6 && (argv.len() != 8 || argv[5] != "--rate") {
        return Err("Usage: supergif WIDTH HEIGHT FPS input.rgb [--rate 0..12] output.gif".into());
    }
    let w: usize = argv[1].parse()?;
    let h: usize = argv[2].parse()?;
    let fps: usize = argv[3].parse()?;
    if !(1..=65535).contains(&w) || !(1..=65535).contains(&h) {
        return Err("dimensions must fit in 1..65535".into());
    }
    if fps == 0 || fps > 50 || 100 % fps != 0 {
        return Err("exact centisecond timing requires 1, 2, 4, 5, 10, 20, 25 or 50 fps".into());
    }
    let src = fs::read(&argv[4])?;
    if src.is_empty() || src.len() % (w * h * 3) != 0 {
        return Err("expected complete RGB24 frames".into());
    }
    let rate = if argv.len() == 8 {
        argv[6].parse()?
    } else {
        1.0
    };
    if !(0.0..=12.0).contains(&rate) {
        return Err("rate must be in 0..12".into());
    }
    let gif = encode(w, h, fps, &src, rate);
    fs::write(argv.last().unwrap(), gif)?;
    Ok(())
}

#[test]
fn duplicate_is_lookahead_and_still_gets_a_timed_image() {
    let a = [90; 3];
    let b = [94; 3];
    let mut pal = Palette::train(&[a, b].concat(), &linear_table());
    // Exercise temporal pricing with a controlled two-color palette.
    pal.exact = false;
    let change = color::distance(pal.cols[0], pal.cols[1]);
    let rate = 1.2 * change / (0.75 + 2. / (1. + change * 4.));
    let run = |frames: &[[u8; 3]]| {
        let mut gif = Gif::new(1, 1, &pal.rgb, 1);
        let error = encode_shot(&mut gif, (1, 1), 20, &frames.concat(), rate, &pal, true);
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
