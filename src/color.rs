use crate::clip::{Clip, Window};
use std::io::Result;

// Björn Ottosson's Oklab transforms, scaled so a unit is 0.01 in Oklab.
pub type Lab = [f32; 3];
pub type Rgb = [u8; 3];

pub fn linear_table() -> [f32; 256] {
    std::array::from_fn(|i| {
        let x = i as f32 / 255.;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    })
}
#[inline]
pub fn lab(rgb: &[u8], lut: &[f32; 256]) -> Lab {
    let [r, g, b] = [rgb[0], rgb[1], rgb[2]].map(|c| lut[c as usize]);
    let l = (0.41222147 * r + 0.53633255 * g + 0.05144599 * b).cbrt();
    let m = (0.2119035 * r + 0.6806995 * g + 0.10739696 * b).cbrt();
    let s = (0.08830246 * r + 0.28171885 * g + 0.6299787 * b).cbrt();
    [
        100. * (0.21045426 * l + 0.7936178 * m - 0.004072047 * s),
        100. * (1.9779985 * l - 2.4285922 * m + 0.4505937 * s),
        100. * (0.025904037 * l + 0.78277177 * m - 0.80867577 * s),
    ]
}
fn srgb([v, a, b]: Lab) -> Rgb {
    let l = ((v + 0.39633778 * a + 0.21580376 * b) * 0.01).powi(3);
    let m = ((v - 0.105561346 * a - 0.06385417 * b) * 0.01).powi(3);
    let s = ((v - 0.08948418 * a - 1.2914855 * b) * 0.01).powi(3);
    [
        4.0767417 * l - 3.3077116 * m + 0.23096994 * s,
        -1.268438 * l + 2.6097574 * m - 0.3413194 * s,
        -0.0041960863 * l - 0.7034186 * m + 1.7076147 * s,
    ]
    .map(|x| {
        let y = if x <= 0.0031308 {
            x * 12.92
        } else {
            1.055 * x.powf(1. / 2.4) - 0.055
        };
        (y * 255.).round() as u8
    })
}
#[inline]
pub fn distance(a: Lab, b: Lab) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

struct Node {
    axis: u8,
    index: u8,
    color: Lab,
}
pub struct Tree(Vec<Node>);
impl Tree {
    fn split(nodes: &mut [Node]) {
        if nodes.is_empty() {
            return;
        }
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for p in nodes.iter() {
            for i in 0..3 {
                lo[i] = lo[i].min(p.color[i]);
                hi[i] = hi[i].max(p.color[i]);
            }
        }
        let axis = (0..3)
            .max_by(|&i, &j| (hi[i] - lo[i]).total_cmp(&(hi[j] - lo[j])))
            .unwrap();
        let (l, m, r) = nodes.select_nth_unstable_by(nodes.len() / 2, |a, b| {
            a.color[axis].total_cmp(&b.color[axis])
        });
        m.axis = axis as u8;
        Self::split(l);
        Self::split(r);
    }
    fn new(pal: &[Lab]) -> Self {
        let mut nodes: Vec<_> = pal
            .iter()
            .enumerate()
            .map(|(i, &color)| Node {
                color,
                index: i as u8,
                axis: 0,
            })
            .collect();
        Self::split(&mut nodes);
        Self(nodes)
    }
    pub fn nearest(&self, x: Lab) -> (u8, f32) {
        self.nearest_bounded(x, f32::INFINITY)
    }
    // The bound must be an actual candidate distance. Start one ULP
    // above it so nearest-color ties retain the regular traversal order.
    pub fn nearest_bounded(&self, x: Lab, bound: f32) -> (u8, f32) {
        let mut best = (0u8, bound.next_up());
        let mut stack = [(0usize, 0usize, 0.0f32); 16];
        let mut sp = 0usize;
        let (mut lo, mut hi) = (0usize, self.0.len());
        loop {
            if lo < hi {
                let mid = lo + ((hi - lo) >> 1);
                let node = &self.0[mid];
                let d = distance(node.color, x);
                if d < best.1 {
                    best = (node.index, d);
                }
                let delta = x[node.axis as usize] - node.color[node.axis as usize];
                let (n_lo, n_hi, f_lo, f_hi) = if delta < 0. {
                    (lo, mid, mid + 1, hi)
                } else {
                    (mid + 1, hi, lo, mid)
                };
                let d2 = delta * delta;
                if f_lo < f_hi && d2 < best.1 {
                    stack[sp] = (f_lo, f_hi, d2);
                    sp += 1;
                }
                lo = n_lo;
                hi = n_hi;
            } else if sp > 0 {
                sp -= 1;
                let (f_lo, f_hi, d2) = stack[sp];
                if d2 < best.1 {
                    lo = f_lo;
                    hi = f_hi;
                }
            } else {
                break;
            }
        }
        best
    }
}

#[derive(Clone, Default)]
struct Bucket {
    sum: [f64; 3],
    sq: [f64; 3],
    n: usize,
}
impl Bucket {
    fn add(&mut self, p: Lab) {
        for (i, v) in p.into_iter().enumerate() {
            self.sum[i] += v as f64;
            self.sq[i] += (v as f64).powi(2);
        }
        self.n += 1;
    }
    fn mean(&self) -> Lab {
        self.sum.map(|s| (s / self.n as f64) as f32)
    }
    fn variance(&self) -> (f64, usize) {
        (0..3)
            .map(|i| (self.sq[i] - self.sum[i].powi(2) / self.n as f64, i))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
    }
}

// One deterministic sample per stratum. Using the high product avoids
// periodic low LCG bits when the interval size is a power of two.
pub fn samples(pixels: usize, stride: usize) -> impl Iterator<Item = usize> {
    let mut state = 17u32;
    (0..pixels).step_by(stride).map(move |base| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        base + ((u128::from(state) * (pixels - base).min(stride) as u128) >> 32) as usize
    })
}

// Preserve first occurrence order. A slot holds an RGB key and an index.
// Index 255 is reserved for transparency, so it also marks an empty slot.
pub struct Colors {
    cells: [u32; 1024],
    rgb: Vec<Rgb>,
}
impl Colors {
    pub fn new() -> Self {
        Self {
            cells: [255; 1024],
            rgb: Vec::new(),
        }
    }

    #[inline]
    fn slot(&self, key: u32) -> usize {
        let mut i = (key.wrapping_mul(2654435761) >> 22) as usize;
        while self.cells[i] as u8 != 255 && self.cells[i] >> 8 != key {
            i = (i + 1) & 1023;
        }
        i
    }

    pub fn index(&self, [r, g, b]: Rgb) -> Option<u8> {
        let i = self.slot(u32::from_le_bytes([r, g, b, 0]));
        let index = self.cells[i] as u8;
        (index != 255).then_some(index)
    }

    // Stop as soon as an exact palette is impossible.
    pub fn scan(&mut self, pixels: &[Rgb]) -> bool {
        let mut last = None;
        for &c @ [r, g, b] in pixels {
            if last == Some(c) {
                continue;
            }
            last = Some(c);
            let key = u32::from_le_bytes([r, g, b, 0]);
            let i = self.slot(key);
            if self.cells[i] as u8 == 255 {
                if self.rgb.len() == 255 {
                    return false;
                }
                self.cells[i] = key << 8 | self.rgb.len() as u32;
                self.rgb.push(c);
            }
        }
        true
    }
}

pub struct Palette {
    pub rgb: Vec<Rgb>,
    pub tree: Tree,
    pub cols: Vec<Lab>,
    pub noise: f32,
    pub exact: bool,
    // The same flatness test controls lightness resolution and dithering.
    pub textured: bool,
}
impl Palette {
    pub fn train(data: Clip, lut: &[f32; 256]) -> Result<Self> {
        // Check the original pixels, since the sampler can miss a rare
        // highlight or an entire one-frame overlay.
        let mut colors = Colors::new();
        let mut window = Window::new(data);
        for pos in (0..data.len()).step_by(Window::SIZE) {
            if !colors.scan(window.at(pos, Window::SIZE)?.as_chunks::<3>().0) {
                return Self::from_scan(data, lut, None);
            }
        }
        Self::from_scan(data, lut, Some(colors))
    }

    pub fn from_scan(data: Clip, lut: &[f32; 256], colors: Option<Colors>) -> Result<Self> {
        if let Some(Colors { rgb, .. }) = colors {
            let cols: Vec<_> = rgb.iter().map(|c| lab(c, lut)).collect();
            return Ok(Self {
                rgb,
                tree: Tree::new(&cols),
                cols,
                noise: 0.,
                exact: true,
                textured: false,
            });
        }
        let pixels = data.len() / 3;
        let stride = (pixels / 90000).max(1);
        let mut window = Window::new(data);
        let mut flat = 0;
        let mut points: Vec<_> = samples(pixels, stride)
            .map(|i| {
                let pair = window.at(3 * i, 6)?;
                let p = lab(pair, lut);
                if i + 1 < pixels && distance(p, lab(&pair[3..], lut)) < 0.5 {
                    flat += 1;
                }
                Ok(p)
            })
            .collect::<Result<_>>()?;
        let textured = flat * 5 <= 4 * points.len();
        let boost = if textured { 1. } else { 1.5 };
        for p in &mut points {
            p[0] *= boost;
        }
        let stats = |p: &[Lab]| {
            let mut b = Bucket::default();
            for &x in p {
                b.add(x);
            }
            b
        };
        let mut bins = vec![(stats(&points), points)];
        while bins.len() < 255 {
            let (j, (v, k)) = bins
                .iter()
                .enumerate()
                .map(|(j, (b, _))| (j, b.variance()))
                .max_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
                .unwrap();
            if v < 1e-6 {
                break;
            }
            let (b, all) = bins.swap_remove(j);
            let mid = b.sum[k] / b.n as f64;
            let (a, c): (Vec<_>, Vec<_>) = all.into_iter().partition(|p| (p[k] as f64) < mid);
            if a.is_empty() || c.is_empty() {
                bins.push((b, [a, c].concat()));
                break;
            }
            bins.push((stats(&a), a));
            bins.push((stats(&c), c));
        }
        let mut cols: Vec<_> = bins.iter().map(|(b, _)| b.mean()).collect();
        // Group only exact duplicates. Replay assignments in sample order
        // so the floating-point reductions stay identical to a full search.
        let mut unique = Vec::new();
        let mut seen = std::collections::HashMap::new();
        let ids: Vec<_> = bins
            .iter()
            .flat_map(|(_, points)| points)
            .map(|&p| {
                *seen.entry(p.map(f32::to_bits)).or_insert_with(|| {
                    unique.push(p);
                    unique.len() - 1
                })
            })
            .collect();
        for _ in 0..6 {
            let tree = Tree::new(&cols);
            let mut sums = vec![Bucket::default(); cols.len()];
            let nearest: Vec<_> = unique.iter().map(|&p| tree.nearest(p).0).collect();
            for &i in &ids {
                let b = &mut sums[nearest[i] as usize];
                for (s, x) in b.sum.iter_mut().zip(unique[i]) {
                    *s += x as f64;
                }
                b.n += 1;
            }
            let mut worst = Vec::new();
            if sums.iter().any(|b| b.n == 0) {
                worst.extend(
                    unique
                        .iter()
                        .zip(&nearest)
                        .map(|(&p, &i)| (distance(p, cols[i as usize]), p)),
                );
                worst.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            }
            for (c, b) in cols.iter_mut().zip(sums) {
                if b.n > 0 {
                    *c = b.mean();
                } else if let Some((_, p)) = worst.pop() {
                    *c = p;
                }
            }
        }
        let rgb: Vec<_> = cols
            .into_iter()
            .map(|mut p| {
                p[0] /= boost;
                srgb(p)
            })
            .collect();
        // Rounding can merge centroids. Fill duplicates with the most
        // poorly represented distinct colors from the training samples.
        let mut seen = std::collections::HashSet::new();
        let mut rgb: Vec<_> = rgb.into_iter().filter(|&c| seen.insert(c)).collect();
        if rgb.len() < 255 {
            let labs: Vec<_> = rgb.iter().map(|c| lab(c, lut)).collect();
            let tree = Tree::new(&labs);
            let mut residuals: Vec<_> = unique
                .iter()
                .map(|&p| {
                    let x = [p[0] / boost, p[1], p[2]];
                    (tree.nearest(x).1, x)
                })
                .collect();
            while rgb.len() < 255 {
                let Some(&(d, x)) = residuals.iter().max_by(|a, b| a.0.total_cmp(&b.0)) else {
                    break;
                };
                if d < 1e-8 {
                    break;
                }
                let c = srgb(x);
                if seen.insert(c) {
                    rgb.push(c);
                }
                for (err, p) in &mut residuals {
                    *err = err.min(distance(x, *p));
                }
            }
        }
        let cols: Vec<_> = rgb.iter().map(|p| lab(p, lut)).collect();
        let tree = Tree::new(&cols);
        // Estimate the distortion of quantization alone in the original
        // (unweighted) space after rounding to displayable sRGB entries.
        let mut errors = 0.;
        let mut count = 0;
        for mut x in bins
            .iter()
            .flat_map(|(_, points)| points)
            .step_by(8)
            .copied()
        {
            x[0] /= boost;
            errors += tree.nearest(x).1;
            count += 1;
        }
        let noise = errors / count as f32;
        Ok(Self {
            rgb,
            tree,
            cols,
            noise,
            exact: false,
            textured,
        })
    }
}

// Cache a short, complete candidate list per occupied Oklab cube.
// A tag of zero means empty. An occupied cell with count zero overflowed.
// Four 16-byte cells form one 64-byte cache-line-aligned set.
#[derive(Clone, Copy, Default)]
#[repr(C, align(16))]
struct Cell {
    tag: u32,
    count: u8,
    choices: [u8; 11],
}

pub struct Lookup<'a> {
    pal: &'a Palette,
    scale: f32,
    cells: Vec<Cell>,
    evict: u8,
}

impl<'a> Lookup<'a> {
    pub fn new(pal: &'a Palette, pixels: usize) -> Self {
        // Denser palettes benefit from smaller cubes. Power-of-two scaling
        // makes both boundaries exact and affects only cache efficiency.
        let scale = if pal.noise < 0.25 {
            4.
        } else if pal.noise < 1. {
            2.
        } else {
            1.
        };
        // Populating a cell scans the palette. Short inputs and exact
        // palettes can use the tree and the existing RGB cache alone.
        let size = if pal.exact || pixels < 65536 {
            0
        } else {
            65536
        };
        Self {
            pal,
            scale,
            cells: vec![Cell::default(); size],
            evict: 0,
        }
    }

    #[inline(never)]
    fn populate(&self, key: [i32; 3], tag: u32) -> Cell {
        let inv = 1. / self.scale;
        let lo = key.map(|v| v as f32 * inv);
        let hi = lo.map(|v| v + inv);
        let center = lo.map(|v| v + 0.5 * inv);
        // The distance to the farthest corner from a single anchor color
        // bounds the nearest distance everywhere inside this cube.
        let anchor = self.pal.cols[self.pal.tree.nearest(center).0 as usize];
        let far = std::array::from_fn(|i| if anchor[i] > center[i] { lo[i] } else { hi[i] });
        let bound = distance(far, anchor);
        let mut cell = Cell {
            tag,
            ..Cell::default()
        };
        for (idx, &color) in self.pal.cols.iter().enumerate() {
            let closest = std::array::from_fn(|i| color[i].clamp(lo[i], hi[i]));
            if distance(closest, color) <= bound {
                if cell.count as usize == cell.choices.len() {
                    cell.count = 0;
                    break;
                }
                cell.choices[cell.count as usize] = idx as u8;
                cell.count += 1;
            }
        }
        cell
    }

    #[inline]
    fn scan_cell(&self, cell: &Cell, x: Lab) -> Option<(u8, f32)> {
        let count = cell.count as usize;
        if count == 0 {
            return None;
        }
        let cols = &self.pal.cols;
        let mut best_i = cell.choices[0];
        let mut best_d = distance(x, cols[best_i as usize]);
        if count == 1 {
            return Some((best_i, best_d));
        }
        let mut tied = false;
        for &index in &cell.choices[1..count] {
            let d = distance(x, cols[index as usize]);
            if d < best_d {
                best_i = index;
                best_d = d;
                tied = false;
            } else if d == best_d {
                tied = true;
            }
        }
        (!tied).then_some((best_i, best_d))
    }

    #[inline]
    pub fn nearest_bounded(&mut self, x: Lab, bound: f32) -> (u8, f32) {
        if self.cells.is_empty() {
            return self.pal.tree.nearest_bounded(x, bound);
        }
        let s = self.scale;
        let l = ((x[0] * s).floor() as i32 + 512) as u32;
        let a = ((x[1] * s).floor() as i32 + 512) as u32;
        let b = ((x[2] * s).floor() as i32 + 512) as u32;
        if (l | a | b) >= 1024 {
            return self.pal.tree.nearest_bounded(x, bound);
        }
        let tag = 1 + (l | (a << 10) | (b << 20));
        // Four-way set-associative lookup within one 64-byte cache line.
        let base = ((tag.wrapping_mul(2654435761) >> 18) as usize) << 2;
        let set = &self.cells[base..base + 4];
        if set[0].tag == tag {
            if let Some(best) = self.scan_cell(&set[0], x) {
                return best;
            }
            return self.pal.tree.nearest_bounded(x, bound);
        }
        let mut empty = if set[0].tag == 0 { Some(0) } else { None };
        for (w, cell) in set.iter().enumerate().skip(1) {
            if cell.tag == tag {
                if let Some(best) = self.scan_cell(cell, x) {
                    return best;
                }
                return self.pal.tree.nearest_bounded(x, bound);
            }
            if cell.tag == 0 && empty.is_none() {
                empty = Some(w);
            }
        }
        let slot = base
            + empty.unwrap_or_else(|| {
                let w = self.evict as usize & 3;
                self.evict = self.evict.wrapping_add(1);
                w
            });
        let key = [l as i32 - 512, a as i32 - 512, b as i32 - 512];
        let cell = self.populate(key, tag);
        self.cells[slot] = cell;
        if let Some(best) = self.scan_cell(&cell, x) {
            return best;
        }
        // Resolve exact ties and overflows in the original tree traversal order.
        self.pal.tree.nearest_bounded(x, bound)
    }
}

#[test]
fn samples_cover_columns_and_tail() {
    let idx: Vec<_> = samples(1024 * 512, 512).collect();
    assert_eq!(idx.len(), 1024);
    let cols: std::collections::HashSet<_> = idx.iter().map(|i| i % 1024).collect();
    assert!(cols.len() > 500);
    assert_eq!(samples(513, 256).last(), Some(512));
    assert!(samples(1024, 256)
        .zip(samples(1024, 256))
        .all(|(x, y)| x == y));
}

#[test]
fn bounded_nearest_preserves_ties() {
    assert_eq!(std::mem::size_of::<Node>(), 16);
    let colors: Vec<_> = (0..255)
        .map(|i| [(i % 7) as f32, (i % 11) as f32, (i % 3) as f32])
        .collect();
    let tree = Tree::new(&colors);
    for &c in &colors {
        for p in [c, [c[0] + 0.5, c[1] - 0.5, c[2] + 0.5]] {
            let best = tree.nearest(p);
            assert_eq!(best, tree.nearest_bounded(p, best.1));
            assert_eq!(best, tree.nearest_bounded(p, distance(p, c)));
        }
    }
}

#[test]
fn grid_preserves_nearest_indices_and_distances() {
    let mut cols: Vec<_> = (0..192)
        .map(|i| {
            [
                (i % 8) as f32 - 4.,
                ((i / 8) % 6) as f32 - 3.,
                (i / 48) as f32,
            ]
        })
        .collect();
    // Include a dense cluster large enough to overflow the shortlist.
    cols.extend((0..32).map(|i| [5., 5., i as f32 / 256.]));
    for noise in [0.1, 0.5, 2.] {
        let pal = Palette {
            tree: Tree::new(&cols),
            cols: cols.clone(),
            rgb: vec![],
            noise,
            exact: false,
            textured: true,
        };
        let mut lookup = Lookup::new(&pal, 65536);
        for &p in &cols {
            for delta in [-0.5, -0.125, 0., 0.125, 0.5, 0.999, 512.] {
                let x = [p[0] + delta, p[1] - delta, p[2] + delta];
                let best = pal.tree.nearest(x);
                assert_eq!(lookup.nearest_bounded(x, distance(p, x)), best);
                assert_eq!(lookup.nearest_bounded(x, best.1), best);
            }
        }
        assert!(lookup.cells.iter().any(|c| c.tag > 0 && c.count == 0));
        assert!(lookup.cells.iter().any(|c| c.count > 0));
    }
}
