//! Compare two time-aligned, opaque RGB24 videos. No encoder code is linked here.
use rayon::prelude::*;
use rgb::FromSlice;
use std::{env, fs};
fn main() {
    let args: Vec<_> = env::args().collect();
    let w: usize = args[1].parse().unwrap();
    let h: usize = args[2].parse().unwrap();
    let a = fs::read(&args[3]).unwrap();
    let b = fs::read(&args[4]).unwrap();
    let step = 3 * w * h;
    assert!(!a.is_empty() && a.len() % step == 0);
    assert_eq!(a.len(), b.len());
    let results: Vec<_> = (0..a.len() / step)
        .into_par_iter()
        .map(|i| {
            let frame = i * step..(i + 1) * step;
            let x = &a[frame.clone()];
            let y = &b[frame];
            let ds = dssim_core::Dssim::new();
            let make = |s: &[u8]| ds.create_image_rgb(s.as_rgb(), w, h).unwrap();
            let d = f64::from(ds.compare(&make(x), make(y)).0);
            let (mut err, mut count) = (0u64, 0u64);
            if i > 0 {
                let px = &a[(i - 1) * step..i * step];
                let py = &b[(i - 1) * step..i * step];
                // Erode a near-static source mask by one pixel to exclude moving edges.
                let mask: Vec<_> = x
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .zip(px.as_chunks::<3>().0.iter())
                    .map(|(p, q)| (0..3).all(|c| p[c].abs_diff(q[c]) <= 3))
                    .collect();
                for row in 1..h - 1 {
                    for col in 1..w - 1 {
                        let k = row * w + col;
                        if [k, k - w, k + w]
                            .iter()
                            .all(|&j| mask[j - 1] && mask[j] && mask[j + 1])
                        {
                            for c in 3 * k..3 * k + 3 {
                                let delta =
                                    (x[c] as i32 - px[c] as i32) - (y[c] as i32 - py[c] as i32);
                                err += (delta * delta) as u64;
                            }
                            count += 3;
                        }
                    }
                }
            }
            (d, err, count)
        })
        .collect();
    let n = results.len();
    let mut d: Vec<_> = results.iter().map(|v| v.0).collect();
    let mean = d.iter().sum::<f64>() / n as f64;
    d.sort_by(f64::total_cmp);
    let err = results.iter().map(|v| v.1).sum::<u64>();
    let count = results.iter().map(|v| v.2).sum::<u64>();
    println!(
        "{} {} {} {}",
        mean,
        d[(n * 95).div_ceil(100) - 1],
        (err as f64 / count.max(1) as f64).sqrt(),
        count / 3
    );
}
