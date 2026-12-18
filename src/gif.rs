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

fn lzw(pixels: &[u8], limit: u16, min: u8) -> Vec<u8> {
    let mut bits = Bits {
        data: Vec::new(),
        pending: 0,
        used: 0,
    };
    let mut table = [0u32; 8192];
    let clear = 1u16 << min;
    let mut width = min + 1;
    let mut next = clear + 2;
    bits.put(clear, width);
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
            bits.put(clear, width);
            width = min + 1;
            next = clear + 2;
            table.fill(0);
        }
        prefix = x as u16;
    }
    bits.put(prefix, width);
    if next == 1 << width && width < 12 {
        width += 1;
    }
    bits.put(clear + 1, width);
    if bits.used != 0 {
        bits.data.push(bits.pending as u8);
    }
    bits.data
}

fn best_lzw(rect: &[u8], min: u8) -> Vec<u8> {
    [4096, 2047, 1023, 511]
        .into_iter()
        .map(|limit| lzw(rect, limit, min))
        .min_by_key(Vec::len)
        .unwrap()
}
fn wire_len(bytes: &[u8]) -> usize {
    bytes.len() + bytes.len().div_ceil(255)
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
    pub fn frame(&mut self, data: &[u8], delay: usize) {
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
        let transparent = self.bytes.len();
        self.bytes.extend([255, 0, 0x2c]);
        for v in [l, t, r - l, b - t] {
            self.word(v);
        }

        let mut rect = Vec::with_capacity((r - l) * (b - t));
        for y in t..b {
            rect.extend_from_slice(&data[y * w + l..y * w + r]);
        }
        let mut encoded = best_lzw(&rect, 8);
        let mut map = [0u8; 256];
        let mut colors = vec![[0, 0, 0]];
        for &x in &rect {
            if x != 255 && map[x as usize] == 0 {
                map[x as usize] = colors.len() as u8;
                let start = 13 + 3 * x as usize;
                colors.push(self.bytes[start..start + 3].try_into().unwrap());
            }
        }
        let levels = colors.len().max(4).next_power_of_two();
        let mut min = 8;
        if levels < 256 {
            let bits = levels.ilog2() as u8;
            for v in &mut rect {
                *v = map[*v as usize];
            }
            let local = best_lzw(&rect, bits);
            if wire_len(&local) + 3 * levels < wire_len(&encoded) {
                encoded = local;
                min = bits;
                self.bytes[transparent] = 0;
                self.bytes.push(0x80 | (bits - 1));
                colors.resize(levels, [0; 3]);
                for c in colors {
                    self.bytes.extend(c);
                }
            }
        }
        if min == 8 {
            self.bytes.push(0);
        }
        self.bytes.push(min);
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
