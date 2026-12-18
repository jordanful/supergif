mod color;
mod gif;
mod rdo;
use color::{lab, linear_table, Palette};
use gif::Gif;
use std::{env, fs};

fn encode(w: usize, h: usize, fps: usize, src: &[u8], rate: f32) -> Vec<u8> {
    let lut = linear_table();
    let stride = 3 * w * h;
    let mut cuts = vec![0];
    let mut last = [0usize; 1024];
    for (t, frame) in src.chunks_exact(stride).enumerate() {
        let mut hist = [0usize; 1024];
        let sample = (w * h / 1024).max(1);
        for rgb in frame.as_chunks::<3>().0.iter().step_by(sample) {
            let [l, a, b] = lab(rgb, &lut);
            let bin = |x: f32| ((x / 6. + 4.) as usize).min(7);
            hist[((l * 0.15) as usize).min(15) * 64 + bin(a) * 8 + bin(b)] += 1;
        }
        let tv = hist
            .iter()
            .zip(last)
            .map(|(a, b)| a.abs_diff(b))
            .sum::<usize>();
        if t >= cuts.last().unwrap() / stride + 4 && tv > (w * h).div_ceil(sample) {
            cuts.push(t * stride);
        }
        last = hist;
    }
    cuts.push(src.len());
    let try_partition = |bounds: &[usize]| {
        let first = Palette::train(&src[..bounds[1]], &lut);
        let mut gif = Gif::new(w, h, &first.rgb);
        let mut error = 0.;
        for pair in bounds.windows(2) {
            let slice = &src[pair[0]..pair[1]];
            let local;
            let pal = if pair[0] == 0 {
                &first
            } else {
                local = Palette::train(slice, &lut);
                gif.set_local(&local.rgb);
                &local
            };
            error += encode_shot(&mut gif, w, h, fps, slice, rate, pal);
        }
        let bytes = gif.finish();
        let cost = error + bytes.len() as f64 * 8. * (0.02 + 0.11 * rate as f64);
        (bytes, cost)
    };
    let global = try_partition(&[0, src.len()]);
    if cuts.len() > 2 {
        let local = try_partition(&cuts);
        if local.1 < global.1 {
            return local.0;
        }
    }
    global.0
}

fn encode_shot(
    out: &mut Gif,
    w: usize,
    h: usize,
    fps: usize,
    src: &[u8],
    rate: f32,
    pal: &Palette,
) -> f64 {
    let lut = linear_table();
    let mut error = 0.;
    let mut canvas = vec![255; w * h];
    let mut targets = vec![rdo::Target::default(); w * h];
    let mut indices = vec![0; w * h];
    let mut prev = vec![[0.; 3]; w * h];
    let mut err = vec![[0.; 3]; w * h + w + 2];
    let decode = |frame: &[u8]| {
        frame
            .as_chunks::<3>()
            .0
            .iter()
            .map(|rgb| lab(rgb, &lut))
            .collect::<Vec<_>>()
    };
    let mut look = src.chunks_exact(3 * w * h).map(decode).peekable();
    while let Some(mut pixels) = look.next() {
        err.fill([0.; 3]);

        let next = look.peek();
        for (i, &raw) in pixels.iter().enumerate() {
            let mut p = raw;
            if let Some(next) = next {
                let delta = color::distance(prev[i], raw).max(color::distance(next[i], raw));
                if canvas[i] != 255 && delta < 4. {
                    let blend = 0.25 * (1. - delta / 4.);
                    for j in 0..3 {
                        p[j] += blend * (prev[i][j] + next[i][j] - 2. * raw[j]);
                    }
                }
            }
            let col = i % w;
            let activity = color::distance(p, pixels[if col == 0 { i } else { i - 1 }])
                + color::distance(p, pixels[if i < w { i } else { i - w }]);
            let strength = 0.98 * (1. - activity / 6.).max(0.);
            let x = std::array::from_fn(|j| p[j] + strength * err[i][j]);
            let (mut index, d) = pal.tree.nearest(x);
            let old = canvas[i];
            let change = color::distance(raw, prev[i]);
            let penalty = rate * (0.75 + 2.0 / (1. + change * 4.));
            if old != 255
                && (prev[i] == raw
                    || color::distance(x, pal.cols[old as usize]) <= d + penalty
                    || (change < 0.3
                        && color::distance(p, pal.cols[old as usize])
                            <= color::distance(p, pal.cols[index as usize]) + penalty))
            {
                index = old;
            }
            indices[i] = if index == old { 255 } else { index };
            targets[i] = rdo::Target {
                x,
                penalty,
                smooth: strength,
            };
            if strength > 0. {
                for j in 0..3 {
                    let e = (x[j] - pal.cols[index as usize][j]).clamp(-3., 3.) / 16.;
                    if col + 1 < w {
                        err[i + 1][j] += 7. * e;
                        err[i + w + 1][j] += e;
                    }
                    if col > 0 {
                        err[i + w - 1][j] += 3. * e;
                    }
                    err[i + w][j] += 5. * e;
                }
            }
        }
        std::mem::swap(&mut pixels, &mut prev);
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
        for (&idx, &p) in canvas.iter().zip(&prev) {
            error += color::distance(pal.cols[idx as usize], p) as f64;
        }
    }
    error
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let argv: Vec<_> = env::args().collect();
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
