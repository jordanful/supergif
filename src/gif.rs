// GIF89a image data. Keys are (prefix code, next symbol), packed in 20 bits.
struct Bits {
    data: Vec<u8>,
    pending: u32,
    used: u8,
}
impl Bits {
    fn put(&mut self, code: u16, width: u8) {
        debug_assert!(code < 1 << width);
        self.pending |= (code as u32) << self.used;
        self.used += width;
        while self.used >= 8 {
            self.data.push(self.pending as u8);
            self.pending >>= 8;
            self.used -= 8;
        }
    }
}

impl Bits {
    fn start() -> Self {
        let mut bits = Self {
            data: Vec::new(),
            pending: 0,
            used: 0,
        };
        bits.put(256, 9);
        bits
    }
    fn finish(mut self) -> Vec<u8> {
        if self.used != 0 {
            self.data.push(self.pending as u8);
        }
        self.data
    }
}

struct Dictionary {
    table: [u32; 8192],
    pairs: Vec<u32>,
    epoch: u32,
    width: u8,
    next: u16,
    prefix: u16,
}
impl Dictionary {
    fn new(x: u8) -> Self {
        Self {
            table: [0; 8192],
            pairs: vec![0; 65536],
            epoch: 4096,
            width: 9,
            next: 258,
            prefix: x as u16,
        }
    }
    fn reset(&mut self, x: u8) {
        self.epoch = self.epoch.wrapping_add(4096);
        if self.epoch == 0 {
            self.pairs.fill(0);
            self.epoch = 4096;
        }
        self.table.fill(0);
        self.width = 9;
        self.next = 258;
        self.prefix = x as u16;
    }
    fn after_emit(&self) -> u8 {
        self.width + u8::from(self.next == 1 << self.width && self.width < 12)
    }
    // Return false when adding this symbol requires emitting the old prefix.
    #[inline]
    fn extend(&mut self, x: u8, limit: u16) -> bool {
        let key = (self.prefix as u32) << 8 | x as u32;
        // The first transition has exactly 65536 possible keys. A generation
        // number makes reset constant time for this dense level.
        if self.prefix < 256 {
            let entry = self.pairs[key as usize];
            if (entry & !4095) == self.epoch {
                self.prefix = (entry & 4095) as u16;
                return true;
            }
            if self.next < limit {
                self.pairs[key as usize] = self.epoch | self.next as u32;
            }
        } else {
            let mut i = (key.wrapping_mul(2654435761) >> 19) as usize;
            while self.table[i] != 0 && self.table[i] >> 12 != key {
                i = (i + 1) & 8191;
            }
            if self.table[i] != 0 {
                self.prefix = (self.table[i] & 4095) as u16;
                return true;
            }
            if self.next < limit {
                self.table[i] = (key << 12) | self.next as u32;
            }
        }
        self.width = self.after_emit();
        if self.next < limit {
            self.next += 1;
        }
        self.prefix = x as u16;
        false
    }
}

fn write_segment(bits: &mut Bits, pixels: &[u8], limit: u16, terminator: u16) {
    let mut dict = Dictionary::new(pixels[0]);
    for &x in &pixels[1..] {
        let (prefix, width, full) = (dict.prefix, dict.width, dict.next == limit);
        if !dict.extend(x, limit) {
            bits.put(prefix, width);
            if full {
                bits.put(256, dict.width);
                dict.reset(x);
            }
        }
    }
    bits.put(dict.prefix, dict.width);
    bits.put(terminator, dict.after_emit());
}

fn lzw(pixels: &[u8], limit: u16) -> Vec<u8> {
    let mut bits = Bits::start();
    write_segment(&mut bits, pixels, limit, 257);
    bits.finish()
}

// Each edge starts with an empty dictionary. Include the cost of flushing
// the pending phrase and CLEAR (or EOI) at the destination, without padding.
fn adaptive(pixels: &[u8], best: &mut Vec<u8>) {
    const STEP: usize = 512;
    let n = pixels.len().div_ceil(STEP);
    let mut cost = vec![usize::MAX; n + 1];
    let mut from = vec![0; n + 1];
    cost[0] = 9;
    let mut dict = Dictionary::new(0);
    for i in 0..n {
        dict.reset(pixels[i * STEP]);
        let mut used = cost[i];
        let mut pos = i * STEP + 1;
        'edge: for j in i + 1..=n.min(i + 24) {
            let end = (j * STEP).min(pixels.len());
            for &x in &pixels[pos..end] {
                let (width, full) = (dict.width, dict.next == 4096);
                if !dict.extend(x, 4096) {
                    if full {
                        break 'edge;
                    }
                    used += width as usize;
                }
            }
            pos = end;
            let total = used + (dict.width + dict.after_emit()) as usize;
            if total < cost[j] {
                cost[j] = total;
                from[j] = i;
            }
        }
    }
    if cost[n].div_ceil(8) >= best.len() {
        return;
    }
    let mut segments = Vec::new();
    let mut end = n;
    while end > 0 {
        let start = from[end];
        segments.push((start * STEP, (end * STEP).min(pixels.len())));
        end = start;
    }
    let mut bits = Bits::start();
    for (start, end) in segments.into_iter().rev() {
        write_segment(
            &mut bits,
            &pixels[start..end],
            4096,
            if end == pixels.len() { 257 } else { 256 },
        );
    }
    *best = bits.finish();
    debug_assert_eq!(best.len(), cost[n].div_ceil(8));
}

// GIF89a permits a full dictionary to stay in service. With repeated
// textures it can be cheaper to keep matching at 12 bits than relearn.
fn frozen(pixels: &[u8], best: &mut Vec<u8>) {
    if pixels.len() < 3840 {
        return;
    }
    let mut dict = Dictionary::new(pixels[0]);
    let mut bits = Bits::start();
    for &x in &pixels[1..] {
        let (prefix, width) = (dict.prefix, dict.width);
        if !dict.extend(x, 4096) {
            bits.put(prefix, width);
            if bits.data.len() >= best.len() {
                return;
            }
        }
    }
    bits.put(dict.prefix, dict.width);
    bits.put(257, dict.after_emit());
    let bytes = bits.finish();
    if bytes.len() < best.len() {
        *best = bytes;
    }
}

pub struct Gif {
    pub bytes: Vec<u8>,
    width: usize,
    local: Vec<u8>,
}
impl Gif {
    fn word(&mut self, n: usize) {
        self.bytes.extend_from_slice(&(n as u16).to_le_bytes());
    }
    pub fn new(w: usize, h: usize, pal: &[[u8; 3]]) -> Self {
        let mut gif = Self {
            bytes: b"GIF89a".to_vec(),
            width: w,
            local: Vec::new(),
        };
        gif.word(w);
        gif.word(h);
        gif.bytes.extend([0xf7, 0, 0]);
        for &c in pal {
            gif.bytes.extend(c);
        }
        gif.bytes.resize(13 + 768, 0);
        gif.bytes
            .extend_from_slice(b"\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0");
        gif
    }
    pub fn set_local(&mut self, pal: &[[u8; 3]]) {
        self.local.clear();
        for &rgb in pal {
            self.local.extend(rgb);
        }
        self.local.resize(768, 0);
    }
    pub fn frame(&mut self, data: &[u8], model: crate::rdo::Model<'_>, delay: usize) {
        let w = self.width;
        let (mut l, mut r, mut t, mut b) = (w, 0, data.len() / w, 0);
        for (y, row) in data.chunks_exact(w).enumerate() {
            if let Some(x) = row.iter().position(|&v| v != 255) {
                l = l.min(x);
                t = t.min(y);
                b = y + 1;
                r = r.max(row.iter().rposition(|&v| v != 255).unwrap() + 1);
            }
        }
        if b == 0 {
            (l, r, t, b) = (0, 1, 0, 1);
        }
        self.bytes.extend([0x21, 0xf9, 4, 5]); // leave in place, transparent index 255
        self.word(delay);
        self.bytes.extend([255, 0, 0x2c]);
        for v in [l, t, r - l, b - t] {
            self.word(v);
        }
        self.bytes
            .push(if self.local.is_empty() { 0 } else { 0x87 });
        self.bytes.extend_from_slice(&self.local);
        self.bytes.push(8);
        let mut rect = Vec::with_capacity((r - l) * (b - t));
        for y in t..b {
            rect.extend_from_slice(&data[y * w + l..y * w + r]);
        }
        let compress = |pixels: &[u8]| {
            [4096, 2047, 1023, 511]
                .into_iter()
                .map(|limit| lzw(pixels, limit))
                .min_by_key(Vec::len)
                .unwrap()
        };
        let mut encoded = compress(&rect);
        let positions = || (t..b).flat_map(|y| y * w + l..y * w + r);
        let mut candidate = rect.clone();
        let distortion = model.refine(&mut candidate, positions());
        let refined = compress(&candidate);
        let bytes = |n: usize| n + n.div_ceil(255);
        if distortion
            + model.lambda * 8. * (bytes(refined.len()) as f32 - bytes(encoded.len()) as f32)
            < 0.
        {
            encoded = refined;
            rect = candidate;
        }
        for (&idx, i) in rect.iter().zip(positions()) {
            if idx != 255 {
                model.canvas[i] = idx;
            }
        }
        let skipped = rect.iter().filter(|&&x| x == 255).count();
        adaptive(&rect, &mut encoded);
        frozen(&rect, &mut encoded);
        if skipped != 0 {
            let mut opaque = Vec::with_capacity(rect.len());
            for y in t..b {
                opaque.extend_from_slice(&model.canvas[y * w + l..y * w + r]);
            }
            let mut alt = None;
            if skipped * 2 < rect.len() {
                let flat = compress(&opaque);
                if flat.len() < encoded.len() + encoded.len() / 50 {
                    alt = Some(flat);
                }
            }
            let mut pos = 0;
            while pos < rect.len() {
                if rect[pos] != 255 {
                    pos += 1;
                    continue;
                }
                let start = pos;
                while pos < rect.len() && rect[pos] == 255 {
                    pos += 1;
                }
                if pos - start <= 3 {
                    rect[start..pos].copy_from_slice(&opaque[start..pos]);
                }
            }
            let mut hybrid = compress(&rect);
            if let Some(flat) = alt {
                if flat.len() < hybrid.len() {
                    hybrid = flat;
                    rect = opaque;
                }
            }
            if hybrid.len() <= encoded.len() + encoded.len() / 50 {
                adaptive(&rect, &mut hybrid);
                frozen(&rect, &mut hybrid);
                if hybrid.len() < encoded.len() {
                    encoded = hybrid;
                }
            }
        }
        for block in encoded.chunks(255) {
            self.bytes.push(block.len() as u8);
            self.bytes.extend_from_slice(block);
        }
        self.bytes.push(0);
    }
    pub fn finish(mut self) -> Vec<u8> {
        self.bytes.push(0x3b);
        self.bytes
    }
}
