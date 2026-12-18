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

fn lzw(pixels: &[u8], limit: u16) -> Vec<u8> {
    let mut bits = Bits {
        data: Vec::new(),
        pending: 0,
        used: 0,
    };
    let mut table = [0u32; 8192];
    let mut width = 9;
    let mut next = 258;
    bits.put(256, width);
    let mut prefix = pixels[0] as u16;
    for &x in &pixels[1..] {
        let key = (prefix as u32) << 8 | x as u32;
        let mut i = (key.wrapping_mul(2654435761) >> 19) as usize;
        while table[i] != 0 && table[i] >> 12 != key {
            i = (i + 1) & 8191;
        }
        if table[i] != 0 {
            prefix = (table[i] & 4095) as u16;
            continue;
        }
        bits.put(prefix, width);
        // The decoder inserts one entry behind the encoder.
        if next == 1 << width && width < 12 {
            width += 1;
        }
        if next < limit {
            table[i] = (key << 12) | next as u32;
            next += 1;
        } else {
            bits.put(256, width);
            width = 9;
            next = 258;
            table.fill(0);
        }
        prefix = x as u16;
    }
    bits.put(prefix, width);
    if next == 1 << width && width < 12 {
        width += 1;
    }
    bits.put(257, width);
    if bits.used != 0 {
        bits.data.push(bits.pending as u8);
    }
    bits.data
}

pub struct Gif {
    pub bytes: Vec<u8>,
    width: usize,
}
impl Gif {
    fn word(&mut self, n: usize) {
        self.bytes.extend_from_slice(&(n as u16).to_le_bytes());
    }
    pub fn new(w: usize, h: usize, pal: &[[u8; 3]]) -> Self {
        let mut gif = Self {
            bytes: b"GIF89a".to_vec(),
            width: w,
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
        self.bytes.extend([0, 8]);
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
        if skipped != 0 && skipped * 2 < rect.len() {
            rect.clear();
            for y in t..b {
                rect.extend_from_slice(&model.canvas[y * w + l..y * w + r]);
            }
            let flat = compress(&rect);
            if flat.len() < encoded.len() {
                encoded = flat;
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
