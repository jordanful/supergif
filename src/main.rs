mod color;
mod gif;
use color::{lab, linear_table, Palette};
use gif::Gif;
use std::{env, fs};

fn encode(w: usize, h: usize, fps: usize, src: &[u8]) -> Vec<u8> {
    let lut = linear_table();
    let pal = Palette::train(src, &lut);
    let mut out = Gif::new(w, h, &pal.rgb);
    let mut canvas = vec![255; w * h];
    let mut indices = vec![0; w * h];
    for frame in src.chunks_exact(3 * w * h) {
        for (i, rgb) in frame.chunks_exact(3).enumerate() {
            let p = lab(rgb, &lut);
            let (index, dist) = pal.tree.nearest(p);
            if canvas[i] != 255 && color::distance(p, pal.cols[canvas[i] as usize]) <= dist + 0.75 {
                indices[i] = 255;
                continue;
            }
            indices[i] = if canvas[i] == index { 255 } else { index };
            canvas[i] = index;
        }
        out.frame(&indices, 100 / fps);
    }
    out.finish()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let argv: Vec<_> = env::args().collect();
    if argv.len() != 6 {
        return Err("Usage: supergif WIDTH HEIGHT FPS input.rgb output.gif".into());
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
    let gif = encode(w, h, fps, &src);
    fs::write(&argv[5], gif)?;
    Ok(())
}
