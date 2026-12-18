mod color;
mod gif;
mod rdo;
use color::{lab, linear_table, Palette};
use gif::Gif;
use std::{env, fs};

fn encode(w: usize, h: usize, fps: usize, src: &[u8], rate: f32) -> Vec<u8> {
    let lut = linear_table();
    let pal = Palette::train(src, &lut);
    let mut out = Gif::new(w, h, &pal.rgb);
    let mut canvas = vec![255; w * h];
    let mut targets = vec![rdo::Target::default(); w * h];
    let mut indices = vec![0; w * h];
    let mut prev = vec![[0.; 3]; w * h];
    let mut err = vec![[0.; 3]; w * h + w + 2];
    for frame in src.chunks_exact(3 * w * h) {
        err.fill([0.; 3]);
        let mut pixels: Vec<_> = frame.chunks_exact(3).map(|rgb| lab(rgb, &lut)).collect();
        for (i, &p) in pixels.iter().enumerate() {
            let col = i % w;
            let activity = color::distance(p, pixels[if col == 0 { i } else { i - 1 }])
                + color::distance(p, pixels[if i < w { i } else { i - w }]);
            let strength = 0.98 * (1. - activity / 6.).max(0.);
            let x = std::array::from_fn(|j| p[j] + strength * err[i][j]);
            let (mut index, d) = pal.tree.nearest(x);
            let old = canvas[i];
            let change = color::distance(p, prev[i]);
            let penalty = rate * (0.75 + 2.0 / (1. + change * 4.));
            if old != 255
                && (prev[i] == p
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
    }
    out.finish()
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
