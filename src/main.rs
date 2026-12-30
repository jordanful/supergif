mod clip;
mod color;
mod gif;
mod rdo;
mod sweep;
use clip::{Clip, Source};
use color::{lab, linear_table, Colors, Palette};
use gif::{Gif, Pool, PricePool};
use std::{
    env, fs, io,
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering},
        Arc, Mutex,
    },
};

// Repainting can reduce the temporal penalty. Its motion residual is
// nonnegative, so the discount cannot exceed either of these two bounds.
fn hold_bound(penalty: f32, change: f32) -> f32 {
    penalty - (0.5 * penalty).min(0.24 * change / (1. + change))
}

fn encode(w: usize, h: usize, fps: usize, src: Clip, rate: f32) -> io::Result<Vec<u8>> {
    let lut = linear_table();
    let stride = 3 * w * h;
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
    let cpus = std::thread::available_parallelism().map_or(1, usize::from);
    let max_workers = if w * h > 1_000_000 { 8 } else { 10 };
    if !competing {
        let workers = cpus.saturating_sub(1).clamp(1, max_workers);
        let mut gif = Gif::new(w, h, &reference.rgb, workers);
        encode_shot(&mut gif, (w, h), fps, src, rate, &reference, false)?;
        return Ok(gif.finish());
    }
    let total_cost = |error: f64, bytes: usize| error + bytes as f64 * 8. * (0.11 * rate) as f64;
    let shot_ranges: Vec<(usize, usize)> = cuts.windows(2).map(|p| (p[0], p[1])).collect();
    // Preserve the exact longest-shot tie-breaking (earliest shot of max length).
    let longest_idx = shot_ranges
        .iter()
        .enumerate()
        .rev()
        .max_by_key(|(_, (a, b))| b - a)
        .unwrap()
        .0;
    let shared_budget = AtomicU64::new(f64::INFINITY.to_bits());
    let pricer = (w * h >= 16384 && cpus >= 4).then(|| PricePool::new((cpus / 2).clamp(2, 4)));
    let pricer_ref = pricer.as_ref();
    // Encode the multi-shot partition in parallel across independent shots,
    // while concurrently probing the whole-clip quantization error so losing
    // global encodes abort without running LZW compression.
    let (local_bytes, local_budget, whole_error) =
        std::thread::scope(|scope| -> io::Result<(Vec<u8>, f64, Option<f64>)> {
            let probe = scope.spawn(|| -> io::Result<Option<f64>> {
                let mut gif = Gif::probe(w, pricer_ref);
                let err = encode_shot_checked(
                    &mut gif,
                    (w, h),
                    fps,
                    src,
                    rate,
                    &reference,
                    true,
                    Some(&|err, _| f64::from_bits(shared_budget.load(Ordering::Relaxed)) < err),
                );
                let _ = gif.finish_fragment();
                err
            });
            // Train shot palettes concurrently.
            let n_shots = shot_ranges.len();
            let next_pal = AtomicUsize::new(0);
            let palettes: Mutex<Vec<Option<Palette>>> =
                Mutex::new((0..n_shots).map(|_| None).collect());
            let pal_threads = n_shots.min(cpus.clamp(1, 8));
            let pal_res: io::Result<()> = std::thread::scope(|ps| {
                let handles: Vec<_> = (0..pal_threads)
                    .map(|_| {
                        ps.spawn(|| -> io::Result<()> {
                            loop {
                                let i = next_pal.fetch_add(1, Ordering::Relaxed);
                                if i >= n_shots {
                                    return Ok(());
                                }
                                let (a, b) = shot_ranges[i];
                                let pal = Palette::train(src.slice(a..b), &lut)?;
                                palettes.lock().unwrap()[i] = Some(pal);
                            }
                        })
                    })
                    .collect();
                for h in handles {
                    h.join().unwrap()?;
                }
                Ok(())
            });
            if let Err(e) = pal_res {
                shared_budget.store(0f64.to_bits(), Ordering::Relaxed);
                let _ = probe.join();
                return Err(e);
            }
            let palettes: Vec<Palette> = palettes
                .into_inner()
                .unwrap()
                .into_iter()
                .map(Option::unwrap)
                .collect();

            let (depth, mut out_bytes) = gif::header(w, h, &palettes[longest_idx].rgb);
            let workers = cpus.saturating_sub(2).clamp(1, max_workers);
            let pool = Pool::new(workers);
            let next_shot = AtomicUsize::new(0);
            type Fragment = (Vec<u8>, f64);
            let fragments: Mutex<Vec<Option<Fragment>>> =
                Mutex::new((0..n_shots).map(|_| None).collect());
            // Cap concurrent shot states by frame footprint to keep peak RSS bounded.
            let per_shot = 64 * w * h + 2_000_000;
            let max_conc = (64_000_000 / per_shot).clamp(2, 4);
            let shot_threads = n_shots.min(max_conc).min((cpus / 2).max(1));
            let frag_pending = if w * h > 500_000 { 2 } else { 4 };
            let shot_res: io::Result<()> = std::thread::scope(|ss| {
                let handles: Vec<_> = (0..shot_threads)
                    .map(|_| {
                        let pool = &pool;
                        let palettes = &palettes;
                        let shot_ranges = &shot_ranges;
                        let next_shot = &next_shot;
                        let fragments = &fragments;
                        ss.spawn(move || -> io::Result<()> {
                            loop {
                                let i = next_shot.fetch_add(1, Ordering::Relaxed);
                                if i >= n_shots {
                                    return Ok(());
                                }
                                let (a, b) = shot_ranges[i];
                                let mut frag = pool.fragment(w, depth, frag_pending, pricer_ref);
                                if i != longest_idx {
                                    frag.set_local(&palettes[i].rgb);
                                }
                                let err = encode_shot_checked(
                                    &mut frag,
                                    (w, h),
                                    fps,
                                    src.slice(a..b),
                                    rate,
                                    &palettes[i],
                                    true,
                                    None,
                                );
                                let bytes = frag.finish_fragment();
                                let err = err?.unwrap();
                                fragments.lock().unwrap()[i] = Some((bytes, err));
                            }
                        })
                    })
                    .collect();
                for h in handles {
                    h.join().unwrap()?;
                }
                Ok(())
            });
            pool.finish();
            if let Err(e) = shot_res {
                shared_budget.store(0f64.to_bits(), Ordering::Relaxed);
                let _ = probe.join();
                return Err(e);
            }
            let mut local_error = 0.;
            for item in fragments.into_inner().unwrap() {
                let (frag_bytes, shot_err) = item.unwrap();
                out_bytes.extend_from_slice(&frag_bytes);
                local_error += shot_err;
            }
            out_bytes.push(0x3b);
            let local_budget = total_cost(local_error, out_bytes.len());
            shared_budget.store(local_budget.to_bits(), Ordering::Relaxed);
            let whole_error = probe.join().unwrap()?;
            Ok((out_bytes, local_budget, whole_error))
        })?;
    if let Some(p) = pricer {
        p.finish();
    }
    let Some(whole_error) = whole_error else {
        return Ok(local_bytes);
    };
    if local_budget < whole_error {
        return Ok(local_bytes);
    }
    // The whole-clip quantization error did not exceed the local total cost;
    // compress it with an exact byte-budget early exit.
    let workers = cpus.saturating_sub(1).clamp(1, max_workers);
    let mut gif = Gif::new(w, h, &reference.rgb, workers);
    let aborted = encode_shot_checked(
        &mut gif,
        (w, h),
        fps,
        src,
        rate,
        &reference,
        false,
        Some(&|_, bytes| local_budget < total_cost(whole_error, bytes)),
    )?
    .is_none();
    let global_bytes = gif.finish();
    if aborted || local_budget < total_cost(whole_error, global_bytes.len()) {
        Ok(local_bytes)
    } else {
        Ok(global_bytes)
    }
}

struct Prepared {
    frame: Arc<Vec<u8>>,
    pixels: Arc<Vec<color::Lab>>,
    activity: Arc<Vec<f32>>,
    row_static: Vec<bool>,
}

// Convert RGB24 frames to Oklab and precompute four-neighbor activity.
// Identical pixels across adjacent frames or horizontal runs reuse prior
// conversions; Arc sharing avoids retaining duplicate previous-frame buffers.
struct FramePrep<'a> {
    src: Clip<'a>,
    lut: [f32; 256],
    w: usize,
    h: usize,
    pos: usize,
    last_rgb: Option<Arc<Vec<u8>>>,
    last_lab: Option<Arc<Vec<color::Lab>>>,
    last_act: Option<Arc<Vec<f32>>>,
    row_same: Vec<bool>,
    cache: Box<[(u32, color::Lab); 4096]>,
}

impl<'a> FramePrep<'a> {
    fn new(src: Clip<'a>, w: usize, h: usize) -> Self {
        Self {
            src,
            lut: linear_table(),
            w,
            h,
            pos: 0,
            last_rgb: None,
            last_lab: None,
            last_act: None,
            row_same: vec![false; h],
            cache: Box::new([(0, [0.; 3]); 4096]),
        }
    }

    fn next_frame(&mut self) -> Option<io::Result<Option<Prepared>>> {
        let stride = 3 * self.w * self.h;
        if self.pos >= self.src.len() {
            return None;
        }
        let pos = self.pos;
        self.pos += stride;
        let mut frame = vec![0u8; stride];
        if let Err(e) = self.src.read(pos, &mut frame) {
            return Some(Err(e));
        }
        if let Some(prev_rgb) = &self.last_rgb {
            if frame == **prev_rgb {
                return Some(Ok(None));
            }
        }
        let (w, h) = (self.w, self.h);
        let n = w * h;
        let mut pixels = vec![[0f32; 3]; n];
        let prev_rgb = self.last_rgb.as_deref().map(Vec::as_slice);
        let prev_lab = self.last_lab.as_deref().map(Vec::as_slice);
        let prev_act = self.last_act.as_deref().map(Vec::as_slice);
        let row_bytes = 3 * w;
        for y in 0..h {
            let byte_off = y * row_bytes;
            let row_rgb = &frame[byte_off..byte_off + row_bytes];
            let dst = &mut pixels[y * w..(y + 1) * w];
            if let (Some(pr), Some(pl)) = (prev_rgb, prev_lab) {
                if row_rgb == &pr[byte_off..byte_off + row_bytes] {
                    self.row_same[y] = true;
                    dst.copy_from_slice(&pl[y * w..(y + 1) * w]);
                    continue;
                }
            }
            self.row_same[y] = false;
            let prev_row_rgb = prev_rgb.map(|pr| &pr[byte_off..byte_off + row_bytes]);
            let prev_row_lab = prev_lab.map(|pl| &pl[y * w..(y + 1) * w]);
            let chunks = row_rgb.as_chunks::<3>().0;
            let prev_chunks = prev_row_rgb.map(|r| r.as_chunks::<3>().0);
            let mut run_rgb = [0u8; 3];
            let mut run_lab = [0f32; 3];
            let mut has_run = false;
            for x in 0..w {
                let rgb = chunks[x];
                if let (Some(pc), Some(pl)) = (prev_chunks, prev_row_lab) {
                    if rgb == pc[x] {
                        let p = pl[x];
                        dst[x] = p;
                        run_rgb = rgb;
                        run_lab = p;
                        has_run = true;
                        continue;
                    }
                }
                if has_run && rgb == run_rgb {
                    dst[x] = run_lab;
                } else {
                    let key = u32::from_le_bytes([rgb[0], rgb[1], rgb[2], 1]);
                    let slot = (key.wrapping_mul(2654435761) >> 20) as usize;
                    let entry = &mut self.cache[slot];
                    let p = if entry.0 == key {
                        entry.1
                    } else {
                        let p = lab(&rgb, &self.lut);
                        *entry = (key, p);
                        p
                    };
                    dst[x] = p;
                    run_rgb = rgb;
                    run_lab = p;
                    has_run = true;
                }
            }
        }
        // Compute exact 4-neighbor activity, reusing unchanged rows and
        // horizontal/vertical edge symmetry while preserving addition order.
        let mut activity = vec![0f32; n];
        let mut row_static = vec![false; h];
        for y in 0..h {
            let row = y * w;
            if let Some(pa) = prev_act {
                if self.row_same[y]
                    && (y == 0 || self.row_same[y - 1])
                    && (y + 1 == h || self.row_same[y + 1])
                {
                    row_static[y] = true;
                    activity[row..row + w].copy_from_slice(&pa[row..row + w]);
                    continue;
                }
            }
            let cur = &pixels[row..row + w];
            let up = if y > 0 { &pixels[row - w..row] } else { cur };
            let down = if y + 1 < h {
                &pixels[row + w..row + 2 * w]
            } else {
                cur
            };
            let act_row = &mut activity[row..row + w];
            let mut d_left = 0f32;
            for x in 0..w {
                let p = cur[x];
                let d_right = if x + 1 < w {
                    color::distance(p, cur[x + 1])
                } else {
                    0.
                };
                let d_up = if y > 0 { color::distance(p, up[x]) } else { 0. };
                let d_down = if y + 1 < h {
                    color::distance(p, down[x])
                } else {
                    0.
                };
                act_row[x] = 0.5 * (d_left + d_right + d_up + d_down);
                d_left = d_right;
            }
        }
        let frame = Arc::new(frame);
        let pixels = Arc::new(pixels);
        let activity = Arc::new(activity);
        self.last_rgb = Some(Arc::clone(&frame));
        self.last_lab = Some(Arc::clone(&pixels));
        self.last_act = Some(Arc::clone(&activity));
        Some(Ok(Some(Prepared {
            frame,
            pixels,
            activity,
            row_static,
        })))
    }
}

type Abort<'a> = Option<&'a (dyn Fn(f64, usize) -> bool + Sync)>;

fn encode_shot(
    out: &mut Gif,
    (w, h): (usize, usize),
    fps: usize,
    src: Clip,
    rate: f32,
    pal: &Palette,
    score: bool,
) -> io::Result<f64> {
    Ok(encode_shot_checked(out, (w, h), fps, src, rate, pal, score, None)?.unwrap())
}

#[allow(clippy::too_many_arguments)]
fn encode_shot_checked(
    out: &mut Gif,
    (w, h): (usize, usize),
    fps: usize,
    src: Clip,
    rate: f32,
    pal: &Palette,
    score: bool,
    abort: Abort<'_>,
) -> io::Result<Option<f64>> {
    if pal.exact {
        encode_exact(out, (w, h), fps, src, pal)?;
        return Ok(Some(0.));
    }
    let stride = 3 * w * h;
    let use_prefetch = src.len() > 2 * stride && w * h >= 4096;
    if !use_prefetch {
        let mut prep = FramePrep::new(src, w, h);
        let iter = std::iter::from_fn(|| prep.next_frame());
        return encode_shot_stream(
            out,
            (w, h),
            fps,
            src.len() / 3,
            rate,
            pal,
            score,
            abort,
            iter,
        );
    }
    std::thread::scope(|scope| {
        // Rendezvous channel overlaps preparing frame t+2 with dithering frame t
        // while keeping one fewer full prepared frame buffered in memory.
        let (tx, rx) = std::sync::mpsc::sync_channel(0);
        let handle = scope.spawn(move || {
            let mut prep = FramePrep::new(src, w, h);
            while let Some(item) = prep.next_frame() {
                if tx.send(item).is_err() {
                    break;
                }
            }
        });
        let result = encode_shot_stream(
            out,
            (w, h),
            fps,
            src.len() / 3,
            rate,
            pal,
            score,
            abort,
            rx.into_iter(),
        );
        // Drop the receiver before joining so the prefetch thread exits immediately on abort.
        handle.join().unwrap();
        result
    })
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn dither_row<const REVERSE: bool>(
    textured: bool,
    rate: f32,
    scale: f32,
    cols: &[color::Lab],
    pixels: &[color::Lab],
    act: &[f32],
    prev: &[color::Lab],
    future: Option<&[color::Lab]>,
    rgb_chunks: &[[u8; 3]],
    canvas: &[u8],
    indices: &mut [u8],
    targets: &mut [rdo::Target],
    err: &[color::Lab],
    below: &mut [color::Lab],
    lookup: &mut color::Lookup<'_>,
    nearest: &mut [u32],
) -> bool {
    let w = pixels.len();
    assert!(
        act.len() == w
            && prev.len() == w
            && rgb_chunks.len() == w
            && canvas.len() == w
            && indices.len() == w
            && targets.len() == w
            && err.len() == w
            && below.len() == w
    );
    if let Some(next) = future {
        assert!(next.len() == w);
    }
    let mut all_held_same = true;
    // Keep horizontal carry (7/16) and the two sliding `below` accumulators
    // in registers to avoid store-to-load forwarding stalls on `err` and
    // redundant read-modify-writes on `below`.
    let mut carry = [0f32; 3];
    let mut b_prev = [0f32; 3];
    let mut b_cur = [0f32; 3];
    for k in 0..w {
        let col = if REVERSE { w - 1 - k } else { k };
        let p = pixels[col];
        let activity = act[col];
        let strength = 0.98 * (1. - activity / 3.).max(0.);
        let (diffuse, mask) = if textured {
            let texture = (activity - 4.).max(0.) / (activity + 12.);
            (strength + 0.78 * texture, 0.53 + 1.52 * texture)
        } else {
            (strength, 1.)
        };
        let er = err[col];
        let ec0 = er[0] + carry[0];
        let ec1 = er[1] + carry[1];
        let ec2 = er[2] + carry[2];
        let x = [
            p[0] + diffuse * ec0,
            p[1] + diffuse * ec1,
            p[2] + diffuse * ec2,
        ];

        let old = canvas[col];
        let index = if old != 255 && prev[col] == p {
            indices[col] = 255;
            targets[col] = rdo::Target {
                x,
                penalty: 0.,
                bit_weight: mask * (1. - 0.90 * strength),
            };
            old
        } else {
            all_held_same = false;
            let change = color::distance(p, prev[col]);
            let mut penalty = rate
                * if textured {
                    0.75 * mask + 5. / (1. + change * 10.)
                } else {
                    0.75 + 2. / (1. + change * 4.)
                };
            if let Some(next) = future {
                if old != 255 {
                    let shown = cols[old as usize];
                    let stay = color::distance(shown, next[col]);
                    let follow = color::distance(p, next[col]);
                    penalty *= 1. + 0.70 * (scale / (scale + stay) - scale / (scale + follow));
                }
            }
            let old_err = if old == 255 {
                f32::INFINITY
            } else {
                color::distance(x, cols[old as usize])
            };
            let index = if old != 255 && old_err <= hold_bound(penalty, change) {
                old
            } else {
                let (idx, d) = if x == p {
                    let [r, g, b] = rgb_chunks[col];
                    let key = u32::from_le_bytes([r, g, b, 0]);
                    let cell = &mut nearest[(key.wrapping_mul(2654435761) >> 16) as usize];
                    if *cell >> 8 == key && *cell as u8 != 255 {
                        let idx = *cell as u8;
                        (idx, color::distance(p, cols[idx as usize]))
                    } else {
                        let pair = lookup.nearest_bounded(x, old_err);
                        *cell = (key << 8) | pair.0 as u32;
                        pair
                    }
                } else {
                    lookup.nearest_bounded(x, old_err)
                };
                if old != 255 {
                    let prior = cols[old as usize];
                    let ideal = [
                        prior[0] + p[0] - prev[col][0],
                        prior[1] + p[1] - prev[col][1],
                        prior[2] + p[2] - prev[col][2],
                    ];
                    let extra = color::distance(ideal, cols[idx as usize]) - change;
                    penalty += (0.24 * extra / (1. + change)).clamp(-0.5 * penalty, penalty);
                }
                if old != 255
                    && (old_err <= d + penalty
                        || (change < 0.3
                            && color::distance(p, cols[old as usize])
                                <= color::distance(p, cols[idx as usize]) + penalty))
                {
                    old
                } else {
                    idx
                }
            };
            indices[col] = if index == old { 255 } else { index };
            targets[col] = rdo::Target {
                x,
                penalty,
                bit_weight: mask * (1. - 0.90 * strength),
            };
            index
        };

        if diffuse > 0. {
            let c = cols[index as usize];
            if x != c {
                let e0 = (x[0] - c[0]).clamp(-3., 3.) * (1. / 16.);
                let e1 = (x[1] - c[1]).clamp(-3., 3.) * (1. / 16.);
                let e2 = (x[2] - c[2]).clamp(-3., 3.) * (1. / 16.);
                if k > 0 {
                    let back = if REVERSE { col + 1 } else { col - 1 };
                    below[back] = [
                        b_prev[0] + 3. * e0,
                        b_prev[1] + 3. * e1,
                        b_prev[2] + 3. * e2,
                    ];
                }
                b_prev = [b_cur[0] + 5. * e0, b_cur[1] + 5. * e1, b_cur[2] + 5. * e2];
                b_cur = [e0, e1, e2];
                carry = [7. * e0, 7. * e1, 7. * e2];
                continue;
            }
        }
        if k > 0 {
            let back = if REVERSE { col + 1 } else { col - 1 };
            below[back] = b_prev;
        }
        b_prev = b_cur;
        b_cur = [0.; 3];
        carry = [0.; 3];
    }
    if w > 0 {
        let last = if REVERSE { 0 } else { w - 1 };
        below[last] = b_prev;
    }
    all_held_same
}

#[allow(clippy::too_many_arguments)]
fn encode_shot_stream(
    out: &mut Gif,
    (w, h): (usize, usize),
    fps: usize,
    total_pixels: usize,
    rate: f32,
    pal: &Palette,
    score: bool,
    abort: Abort<'_>,
    stream: impl Iterator<Item = io::Result<Option<Prepared>>>,
) -> io::Result<Option<f64>> {
    let mut error = 0.;
    let textured = cfg!(feature = "experimental-texture") && pal.textured;
    let mut lookup = color::Lookup::new(pal, total_pixels);
    let mut nearest = vec![u32::MAX; 65536];
    let mut canvas = vec![255; w * h];
    let mut targets = vec![rdo::Target::default(); w * h];
    let mut indices = vec![0; w * h];
    let mut prev = Arc::new(vec![[0.; 3]; w * h]);
    // Diffusion never reaches beyond the following scanline.
    let mut err = vec![[0.; 3]; w];
    let mut below = vec![[0.; 3]; w];
    // Lazily allocate per-row error cache only on clips with static rows and
    // bounded frame dimensions so high-resolution clips stay lean in memory.
    let mut saved_err: Vec<[f32; 3]> = Vec::new();
    let mut row_valid = vec![false; h];
    let mut frames = stream.peekable();
    let cols = &pal.cols;
    let scale = rate + 0.01;
    while let Some(current) = frames.next() {
        if let Some(Prepared {
            frame,
            pixels,
            activity: act,
            row_static,
        }) = current?
        {
            // A duplicate still counts as the very next frame for temporal
            // pricing. Reuse these pixels for lookahead before emitting a hold.
            let future = frames.peek().map(|next| match next {
                Ok(Some(p)) => p.pixels.as_slice(),
                // The next iteration reports a read error.
                Ok(None) | Err(_) => pixels.as_slice(),
            });
            let rgb_chunks = frame.as_chunks::<3>().0;
            let track_static = if !saved_err.is_empty() {
                true
            } else if w * h <= 500_000 && row_static.iter().filter(|&&s| s).count() * 4 >= h {
                saved_err.resize((h + 1) * w, [0.; 3]);
                true
            } else {
                false
            };
            err.fill([0.; 3]);
            let mut err_synced = false;
            for y in 0..h {
                let row = y * w;
                if track_static {
                    let err_in = &saved_err[row..row + w];
                    if row_valid[y] && row_static[y] && (err_synced || err.as_slice() == err_in) {
                        indices[row..row + w].fill(255);
                        err_synced = true;
                        continue;
                    }
                    if err_synced {
                        err.copy_from_slice(err_in);
                        err_synced = false;
                    }
                }
                let future_row = future.map(|f| &f[row..row + w]);
                let all_held_same = if y % 2 == 1 {
                    dither_row::<true>(
                        textured,
                        rate,
                        scale,
                        cols,
                        &pixels[row..row + w],
                        &act[row..row + w],
                        &prev[row..row + w],
                        future_row,
                        &rgb_chunks[row..row + w],
                        &canvas[row..row + w],
                        &mut indices[row..row + w],
                        &mut targets[row..row + w],
                        &err,
                        &mut below,
                        &mut lookup,
                        &mut nearest,
                    )
                } else {
                    dither_row::<false>(
                        textured,
                        rate,
                        scale,
                        cols,
                        &pixels[row..row + w],
                        &act[row..row + w],
                        &prev[row..row + w],
                        future_row,
                        &rgb_chunks[row..row + w],
                        &canvas[row..row + w],
                        &mut indices[row..row + w],
                        &mut targets[row..row + w],
                        &err,
                        &mut below,
                        &mut lookup,
                        &mut nearest,
                    )
                };
                if track_static {
                    row_valid[y] = all_held_same;
                    let next_saved = &mut saved_err[row + w..row + 2 * w];
                    if below.as_slice() != next_saved {
                        if y + 1 < h {
                            row_valid[y + 1] = false;
                        }
                        next_saved.copy_from_slice(&below);
                    }
                }
                std::mem::swap(&mut err, &mut below);
            }
            drop(frame);
            drop(act);
            drop(row_static);
            prev = pixels;
            out.frame(
                &indices,
                rdo::Model {
                    colors: cols,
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
            for (&idx, &p) in canvas.iter().zip(prev.iter()) {
                error += color::distance(cols[idx as usize], p) as f64;
            }
        }
        if let Some(stop) = abort {
            if stop(error, out.bytes.len()) {
                return Ok(None);
            }
        }
    }
    Ok(Some(error))
}
// At zero rate with an exact palette, nearest-color error and hence
// diffusion are zero. Repaint only pixels that changed on the canvas.
fn encode_exact(
    out: &mut Gif,
    (w, h): (usize, usize),
    fps: usize,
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
    for pos in (0..src.len()).step_by(stride) {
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
            100 / fps,
        );
    }
    Ok(())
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
    let source = Source::open(&argv[4])?;
    let src = source.clip();
    if src.len() == 0 || src.len() % (w * h * 3) != 0 {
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
    let gif = encode(w, h, fps, src, rate)?;
    source.check_unchanged()?;
    fs::write(argv.last().unwrap(), gif)?;
    Ok(())
}

#[test]
fn duplicate_is_lookahead_and_still_gets_a_timed_image() {
    let a = [90; 3];
    let b = [94; 3];
    let mut pal = Palette::train(Source::Memory([a, b].concat()).clip(), &linear_table()).unwrap();
    // Exercise temporal pricing with a controlled two-color palette.
    pal.exact = false;
    let change = color::distance(pal.cols[0], pal.cols[1]);
    let rate = 1.2 * change / (0.75 + 2. / (1. + change * 4.));
    let run = |frames: &[[u8; 3]]| {
        let mut gif = Gif::new(1, 1, &pal.rgb, 1);
        let source = Source::Memory(frames.concat());
        let error = encode_shot(&mut gif, (1, 1), 20, source.clip(), rate, &pal, true).unwrap();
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
    let mut state = 1u32;
    let data: Vec<u8> = (0..3 * w * h * 12)
        .map(|i| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 25) as u8 + if i < 3 * w * h * 6 { 0 } else { 128 }
        })
        .collect();
    let path = env::temp_dir().join(format!("supergif-{}.rgb", std::process::id()));
    fs::write(&path, &data).unwrap();
    let source = Source::open(path.to_str().unwrap()).unwrap();
    assert!(matches!(source, Source::File(..)));
    let bytes = encode(w, h, 20, source.clip(), 1.).unwrap();
    source.check_unchanged().unwrap();
    assert!(bytes == encode(w, h, 20, Source::Memory(data).clip(), 1.).unwrap());

    let file = fs::File::options().write(true).open(&path).unwrap();
    let time = file.metadata().unwrap().modified().unwrap();
    file.set_modified(time + std::time::Duration::from_secs(9))
        .unwrap();
    assert!(source.check_unchanged().is_err());
    // A frame that is gone must neither panic nor become a shorter GIF.
    file.set_len((3 * w * h * 9) as u64).unwrap();
    assert!(encode(w, h, 20, source.clip(), 1.).is_err());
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
        for _ in 0..1 + random(12) {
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
        let source = Source::Memory(src.clone());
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
        let run = |pal: &Palette, rate| {
            let mut gif = Gif::new(w, h, &pal.rgb, 1);
            let error = encode_shot(&mut gif, (w, h), 20, source.clip(), rate, pal, true).unwrap();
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
    for last in [254u8, 255] {
        *src.last_mut().unwrap() = last;
        let source = Source::Memory(src.clone());
        let pal = Palette::train(source.clip(), &linear_table()).unwrap();
        assert_eq!(pal.exact, last == 254);
        let mut gif = Gif::new(w, 1, &pal.rgb, 1);
        let rate = (pal.noise / 1.15).clamp(0.10, 1.85);
        encode_shot(&mut gif, (w, 1), 20, source.clip(), rate, &pal, false).unwrap();
        assert_eq!(encode(w, 1, 20, source.clip(), 1.).unwrap(), gif.finish());
    }
}

#[test]
fn unknown_color_after_training_is_an_input_error() {
    let source = Source::Memory(vec![1, 2, 3]);
    let pal = Palette::train(source.clip(), &linear_table()).unwrap();
    let changed = Source::Memory(vec![0, 0, 0]);
    let mut gif = Gif::new(1, 1, &pal.rgb, 1);
    let err = encode_exact(&mut gif, (1, 1), 20, changed.clip(), &pal).unwrap_err();
    assert_eq!(err.to_string(), "input changed while encoding");
}
