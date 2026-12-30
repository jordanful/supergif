#[cfg(test)]
#[allow(unused_imports)]
use crate::sweep::edges;
use crate::sweep::{edges_with, first, span, Scratch, STEP};
use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
};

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
    // Packed (table_epoch: u32) << 32 | (key: u20) << 12 | (code: u12).
    // Bumping table_epoch clears the hash table in O(1) without memset.
    table: Box<[u64; 8192]>,
    transparent: [u16; 4096],
    pairs: Vec<u16>,
    table_epoch: u32,
    epoch: u16,
    next: u16,
    prefix: u16,
}
impl Dictionary {
    fn new(x: u8) -> Self {
        Self {
            table: Box::new([0; 8192]),
            transparent: [0; 4096],
            pairs: vec![0; 65536],
            table_epoch: 1,
            epoch: 4096,
            next: 258,
            prefix: x as u16,
        }
    }
    fn reset(&mut self, x: u8) {
        self.epoch = self.epoch.wrapping_add(4096);
        if self.epoch == 0 {
            self.pairs.fill(0);
            self.transparent.fill(0);
            self.epoch = 4096;
        }
        self.table_epoch = self.table_epoch.wrapping_add(1);
        if self.table_epoch == 0 {
            self.table.fill(0);
            self.table_epoch = 1;
        }

        self.next = 258;
        self.prefix = x as u16;
    }
    fn width(&self) -> u8 {
        (16 - (self.next - 1).leading_zeros()) as u8
    }
    fn after_emit(&self) -> u8 {
        (16 - self.next.leading_zeros()).min(12) as u8
    }
    // A fresh table has emitted next-258 phrases. Charge the pending
    // phrase, the increments after 9, 10 and 11 bits, then CLEAR or EOI.
    fn segment_bits(&self) -> usize {
        let n = self.next as usize;
        (n - 257) * 9
            + n.saturating_sub(512)
            + n.saturating_sub(1024)
            + n.saturating_sub(2048)
            + self.after_emit() as usize
    }
    // Return false when adding this symbol requires emitting the old prefix.
    #[inline(always)]
    fn extend_sized<const SHIFT: u32, const MASK: usize>(&mut self, x: u8, limit: u16) -> bool {
        let key = (self.prefix as u32) << 8 | x as u32;
        // A literal pair uses 16 key bits. The high four bits of a slot
        // mark its generation. Clear the whole array only on wraparound.
        if self.prefix < 256 {
            let entry = self.pairs[key as usize];
            if (entry & !4095) == self.epoch {
                self.prefix = entry & 4095;
                return true;
            }
            if self.next < limit {
                self.pairs[key as usize] = self.epoch | self.next;
            }
        } else if x == 255 {
            let link = &mut self.transparent[self.prefix as usize];
            if *link & !4095 == self.epoch {
                self.prefix = *link & 4095;
                return true;
            }
            if self.next < limit {
                *link = self.epoch | self.next;
            }
        } else {
            let te = self.table_epoch as u64;
            let expected = (te << 20) | key as u64;
            let mut i = (key.wrapping_mul(2654435761) >> SHIFT) as usize;
            loop {
                let slot = self.table[i];
                if slot >> 32 != te {
                    if self.next < limit {
                        self.table[i] = (expected << 12) | self.next as u64;
                    }
                    break;
                }
                if slot >> 12 == expected {
                    self.prefix = (slot & 4095) as u16;
                    return true;
                }
                i = (i + 1) & MASK;
            }
        }

        if self.next < limit {
            self.next += 1;
        }
        self.prefix = x as u16;
        false
    }
    #[inline]
    fn extend(&mut self, x: u8, limit: u16) -> bool {
        self.extend_sized::<19, 8191>(x, limit)
    }
}

fn write_segment(
    bits: &mut Bits,
    dict: &mut Dictionary,
    pixels: &[u8],
    limit: u16,
    terminator: u16,
    defer: bool,
) {
    dict.reset(pixels[0]);
    for &x in &pixels[1..] {
        let (prefix, width, full) = (dict.prefix, dict.width(), dict.next == limit);
        if !dict.extend(x, limit) {
            bits.put(prefix, width);
            if full && !defer {
                bits.put(256, dict.after_emit());
                dict.reset(x);
            }
        }
    }
    bits.put(dict.prefix, dict.width());
    bits.put(terminator, dict.after_emit());
}

#[cfg(test)]
#[allow(dead_code)]
fn lzw(pixels: &[u8], limit: u16) -> Vec<u8> {
    let mut bits = Bits::start();
    write_segment(
        &mut bits,
        &mut Dictionary::new(0),
        pixels,
        limit,
        257,
        false,
    );
    bits.finish()
}

// Each edge starts with an empty dictionary. Include the cost of flushing
// the pending phrase and CLEAR (or EOI) at the destination, without padding.
// Mask variants must all produce the same displayed colors. A reset is a
// legal splice point: neither the dictionary nor the bit width crosses it.
#[cfg(test)]
#[allow(dead_code)]
fn adaptive(variants: &[&[u8]], bound: usize) -> Option<Vec<u8>> {
    adaptive_with(
        &mut Dictionary::new(0),
        &mut Scratch::new(),
        variants,
        bound,
    )
}
fn adaptive_with(
    dict: &mut Dictionary,
    sweep: &mut Scratch,
    variants: &[&[u8]],
    bound: usize,
) -> Option<Vec<u8>> {
    let len = variants[0].len();
    let n = len.div_ceil(STEP);
    let mut cost = vec![usize::MAX; n + 1];
    let mut from = vec![(0, 0); n + 1];
    cost[0] = 9;
    // Row i holds the cheapest edges from boundary i. Later rows never relax an
    // earlier node, so its cost is final here.
    let edges = edges_with(sweep, variants);
    for i in 0..n {
        let row = &edges[first(i)..first(i + 1)];
        for (k, &(bits, mask)) in row.iter().enumerate() {
            if bits == u16::MAX {
                break;
            }
            let j = (i + span(k)).min(n);
            let total = cost[i] + bits as usize;
            if total < cost[j] {
                cost[j] = total;
                from[j] = (i, mask as usize);
            }
        }
    }
    if cost[n].div_ceil(8) >= bound {
        return None;
    }
    let mut segments = Vec::new();
    let mut end = n;
    while end > 0 {
        let (start, mask) = from[end];
        segments.push((start * STEP, (end * STEP).min(len), mask));
        end = start;
    }
    let mut bits = Bits::start();
    for (start, end, mask) in segments.into_iter().rev() {
        let pixels = variants[mask];
        write_segment(
            &mut bits,
            dict,
            &pixels[start..end],
            4096,
            if end == pixels.len() { 257 } else { 256 },
            true,
        );
    }
    let stream = bits.finish();
    debug_assert_eq!(stream.len(), cost[n].div_ceil(8));
    Some(stream)
}

// No bit buffer is needed for rejected trials. The table size
// determines the number of phrases at each width since the last reset.
fn fixed_bytes_sized<const SHIFT: u32, const MASK: usize>(
    dict: &mut Dictionary,
    pixels: &[u8],
    limit: u16,
    bound: usize,
) -> (usize, u16) {
    let mut used = 9;
    let mut max_next = 258u16;
    dict.reset(pixels[0]);
    for &x in &pixels[1..] {
        let full = dict.next == limit;
        if !dict.extend_sized::<SHIFT, MASK>(x, limit) {
            if full {
                max_next = limit;
                used += dict.segment_bits();
                if used.div_ceil(8) >= bound {
                    return (bound, max_next);
                }
                dict.reset(x);
            } else if dict.next & 255 == 0 && (used + dict.segment_bits()).div_ceil(8) >= bound {
                return (bound, max_next.max(dict.next));
            }
        }
    }
    max_next = max_next.max(dict.next);
    ((used + dict.segment_bits()).div_ceil(8), max_next)
}

fn fixed_bytes_shared<const SHIFT: u32, const MASK: usize>(
    dict: &mut Dictionary,
    pixels: &[u8],
    limit: u16,
    shared: &AtomicUsize,
) -> usize {
    let mut used = 9;
    dict.reset(pixels[0]);
    for &x in &pixels[1..] {
        let full = dict.next == limit;
        if !dict.extend_sized::<SHIFT, MASK>(x, limit) {
            if full {
                used += dict.segment_bits();
                let b = shared.load(Ordering::Relaxed);
                if used.div_ceil(8) >= b {
                    return b;
                }
                dict.reset(x);
            } else if dict.next & 255 == 0 {
                let b = shared.load(Ordering::Relaxed);
                if (used + dict.segment_bits()).div_ceil(8) >= b {
                    return b;
                }
            }
        }
    }
    let bytes = (used + dict.segment_bits()).div_ceil(8);
    // Publish bytes + 1 so an equal-size larger limit still completes for exact tie order.
    shared.fetch_min(bytes.saturating_add(1), Ordering::Relaxed);
    bytes
}

fn price_limit_shared(
    dict: &mut Dictionary,
    pixels: &[u8],
    limit: u16,
    shared: &AtomicUsize,
) -> usize {
    match limit {
        511 => fixed_bytes_shared::<23, 511>(dict, pixels, 511, shared),
        1023 => fixed_bytes_shared::<21, 2047>(dict, pixels, 1023, shared),
        2047 => fixed_bytes_shared::<20, 4095>(dict, pixels, 2047, shared),
        _ => fixed_bytes_shared::<19, 8191>(dict, pixels, 4096, shared),
    }
}

fn best_plan_from(results: [(u16, usize); 4], mask: usize, bound: usize) -> Plan {
    let mut best = Plan {
        bytes: bound,
        limit: 4096,
        mask,
    };
    for limit in [4096u16, 2047, 1023, 511] {
        let bytes = results.iter().find(|&&(l, _)| l == limit).unwrap().1;
        if bytes < best.bytes {
            best.bytes = bytes;
            best.limit = limit;
        }
    }
    best
}

#[cfg(test)]
#[allow(dead_code)]
fn fixed_bytes(dict: &mut Dictionary, pixels: &[u8], limit: u16, bound: usize) -> usize {
    match limit {
        511 => fixed_bytes_sized::<23, 511>(dict, pixels, limit, bound).0,
        1023 => fixed_bytes_sized::<21, 2047>(dict, pixels, limit, bound).0,
        2047 => fixed_bytes_sized::<20, 4095>(dict, pixels, limit, bound).0,
        _ => fixed_bytes_sized::<19, 8191>(dict, pixels, limit, bound).0,
    }
}

#[derive(Clone, Copy)]
struct Plan {
    bytes: usize,
    limit: u16,
    mask: usize,
}
impl Plan {
    fn price(dict: &mut Dictionary, pixels: &[u8], mask: usize, bound: usize) -> Self {
        let mut best = Self {
            bytes: bound,
            limit: 4096,
            mask,
        };
        let (b4096, max_next) = fixed_bytes_sized::<19, 8191>(dict, pixels, 4096, best.bytes);
        if b4096 < best.bytes {
            best.bytes = b4096;
            best.limit = 4096;
        }
        // A smaller reset limit can only differ if 4096 actually reached it.
        if max_next >= 2047 {
            let b = fixed_bytes_sized::<20, 4095>(dict, pixels, 2047, best.bytes).0;
            if b < best.bytes {
                best.bytes = b;
                best.limit = 2047;
            }
        }
        if max_next >= 1023 {
            let b = fixed_bytes_sized::<21, 2047>(dict, pixels, 1023, best.bytes).0;
            if b < best.bytes {
                best.bytes = b;
                best.limit = 1023;
            }
        }
        if max_next >= 511 {
            let b = fixed_bytes_sized::<23, 511>(dict, pixels, 511, best.bytes).0;
            if b < best.bytes {
                best.bytes = b;
                best.limit = 511;
            }
        }
        best
    }
    fn materialize(
        self,
        dict: &mut Dictionary,
        sweep: &mut Scratch,
        variants: &[&[u8]],
    ) -> Vec<u8> {
        adaptive_with(dict, sweep, variants, self.bytes).unwrap_or_else(|| {
            let mut bits = Bits::start();
            write_segment(&mut bits, dict, variants[self.mask], self.limit, 257, false);
            let data = bits.finish();
            debug_assert_eq!(data.len(), self.bytes);
            data
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}
impl Rect {
    fn bounds(data: &[u8], w: usize) -> Option<Self> {
        let (mut l, mut r, mut t, mut b) = (w, 0, data.len() / w, 0);
        for (y, row) in data.chunks_exact(w).enumerate() {
            // Unlike a search, this test of an empty row vectorizes.
            if row.iter().fold(255, |all, v| all & v) == 255 {
                continue;
            }
            if let Some(x) = row.iter().position(|&v| v != 255) {
                l = l.min(x);
                t = t.min(y);
                b = y + 1;
                r = r.max(row.iter().rposition(|&v| v != 255).unwrap() + 1);
            }
        }
        (b != 0).then(|| Self {
            x: l,
            y: t,
            width: r - l,
            height: b - t,
        })
    }
    fn positions(self, w: usize) -> impl Iterator<Item = usize> {
        (self.y..self.y + self.height)
            .flat_map(move |y| y * w + self.x..y * w + self.x + self.width)
    }
    fn copy(self, data: &[u8], w: usize) -> Vec<u8> {
        let mut rect = Vec::with_capacity(self.width * self.height);
        for y in self.y..self.y + self.height {
            let start = y * w + self.x;
            rect.extend_from_slice(&data[start..start + self.width]);
        }
        rect
    }
}

struct Job {
    rect: Vec<u8>,
    opaque: Option<Vec<u8>>,
    plan: Plan,
    result: mpsc::Sender<Vec<u8>>,
}
impl Job {
    fn compress(self, dict: &mut Dictionary, sweep: &mut Scratch) {
        let Self {
            rect,
            opaque,
            mut plan,
            result,
        } = self;
        let data = if let Some(opaque) = opaque {
            let mut hybrid = rect.clone();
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
                    hybrid[start..pos].copy_from_slice(&opaque[start..pos]);
                }
            }
            // Within a constant-color run, repaint held pixels only if
            // the run already includes at least one mandatory update.
            let mut runs = rect.clone();
            let mut start = 0;
            while start < runs.len() {
                let mut end = start + 1;
                let x = opaque[start];
                while end < runs.len() && opaque[end] == x {
                    end += 1;
                }
                if end > start + 1 && rect[start..end].contains(&x) {
                    runs[start..end].fill(x);
                }
                start = end;
            }
            let mut variants = vec![rect.as_slice()];
            for alt in [&hybrid, &opaque, &runs] {
                if variants.contains(&alt.as_slice()) {
                    continue;
                }
                let flat = Plan::price(dict, alt, variants.len(), plan.bytes);
                if flat.bytes < plan.bytes {
                    plan = flat;
                }
                variants.push(alt.as_slice());
            }
            plan.materialize(dict, sweep, &variants)
        } else {
            plan.materialize(dict, sweep, &[&rect])
        };
        // The encoder may have been dropped on a different worker's panic.
        let _ = result.send(data);
    }
}

struct Pending {
    area: Rect,
    local: Vec<u8>,
    delay: usize,
    result: mpsc::Receiver<Vec<u8>>,
}

// Reserve the highest index for transparency. GIF requires at least
// two bits in the image data, even for a monochrome image.
fn depth(colors: usize) -> u8 {
    (colors + 1).next_power_of_two().ilog2().max(2) as u8
}

// Decode only code boundaries in our own eight-bit stream. No phrase
// expansion or per-pixel storage is needed to rebase a smaller alphabet.
fn image_codes(data: &[u8]) -> impl Iterator<Item = u16> + '_ {
    let (mut pending, mut have, mut width, mut next) = (0u32, 0u8, 9u8, 258u16);
    let mut input = data.iter();
    let mut done = false;
    std::iter::from_fn(move || {
        if done {
            return None;
        }
        while have < width {
            pending |= (*input.next().unwrap() as u32) << have;
            have += 8;
        }
        let code = (pending & ((1 << width) - 1)) as u16;
        pending >>= width;
        have -= width;
        match code {
            257 => done = true,
            256 => {
                next = 258;
                width = 9;
            }
            _ => {
                width = (16 - next.leading_zeros()).min(12) as u8;
                next = (next + 1).min(4096);
            }
        }
        Some(code)
    })
}

// A permutation of the literal alphabet preserves every phrase and reset.
// Rebase codes after mask selection so only symbols actually emitted pay
// for palette entries. Each nonliteral shifts by the same amount as CLEAR.
// The old encoder stops adding entries at 4096. A narrower decoder may
// learn extra entries after this point, but the stream never refers to them.
fn compact(data: &[u8], local: &[u8], global: u8) -> Option<(u8, Vec<u8>, Vec<u8>)> {
    if local.is_empty() && global == 8 {
        return None;
    }
    let mut used = [false; 256];
    let mut count = 0usize;
    if !local.is_empty() {
        for code in image_codes(data) {
            if code < 255 && !used[code as usize] {
                count += 1;
                if count >= 128 {
                    return None;
                }
                used[code as usize] = true;
            }
        }
    }
    let bits = if local.is_empty() {
        global
    } else {
        depth(count)
    };
    let clear = 1u16 << bits;
    let mut map: [u16; 256] = std::array::from_fn(|i| i as u16);
    let mut table = Vec::new();
    if !local.is_empty() {
        for (i, &present) in used.iter().enumerate() {
            if present {
                map[i] = (table.len() / 3) as u16;
                table.extend_from_slice(&local[i * 3..i * 3 + 3]);
            }
        }
        table.resize(3 * clear as usize, 0);
    }
    map[255] = clear - 1;
    let mut out = Bits {
        data: Vec::with_capacity(data.len()),
        pending: 0,
        used: 0,
    };
    let mut next = clear + 2;
    let mut width = bits + 1;
    for code in image_codes(data) {
        let wire = if code < 256 {
            map[code as usize]
        } else {
            code - 256 + clear
        };
        out.put(wire, width);
        if code == 256 {
            next = clear + 2;
            width = bits + 1;
        } else {
            width = (16 - next.leading_zeros()).min(12) as u8;
            next = (next + 1).min(4096);
        }
    }
    let result = out.finish();
    debug_assert!(result.len() <= data.len());
    Some((bits, table, result))
}

struct PriceWork {
    pixels: Arc<Vec<u8>>,
    limit: u16,
    shared: Arc<AtomicUsize>,
    reply: mpsc::Sender<(u16, usize)>,
}

// Dedicated low-latency pool for pricing the four fixed LZW limits concurrently,
// avoiding head-of-line blocking behind longer adaptive sweep jobs.
pub struct PricePool {
    tx: mpsc::Sender<PriceWork>,
    workers: Vec<thread::JoinHandle<()>>,
}
impl PricePool {
    pub fn new(count: usize) -> Self {
        let (tx, rx) = mpsc::channel::<PriceWork>();
        let queue = Arc::new(Mutex::new(rx));
        let workers = (0..count)
            .map(|_| {
                let queue = Arc::clone(&queue);
                thread::spawn(move || {
                    let mut dict = Dictionary::new(0);
                    loop {
                        let work = queue.lock().unwrap().recv();
                        let Ok(work) = work else {
                            break;
                        };
                        let PriceWork {
                            pixels,
                            limit,
                            shared,
                            reply,
                        } = work;
                        let bytes = price_limit_shared(&mut dict, &pixels, limit, &shared);
                        drop(pixels);
                        let _ = reply.send((limit, bytes));
                    }
                })
            })
            .collect();
        Self { tx, workers }
    }
    pub fn finish(self) {
        drop(self.tx);
        for w in self.workers {
            w.join().unwrap();
        }
    }
}

pub struct Pool {
    jobs: mpsc::SyncSender<Job>,
    workers: Vec<thread::JoinHandle<()>>,
}
impl Pool {
    pub fn new(count: usize) -> Self {
        let (jobs, rx) = mpsc::sync_channel::<Job>(count.max(1));
        let queue = Arc::new(Mutex::new(rx));
        let workers = (0..count)
            .map(|_| {
                let queue = Arc::clone(&queue);
                thread::spawn(move || {
                    let mut scratch = Dictionary::new(0);
                    let mut sweep = Scratch::new();
                    loop {
                        let job = queue.lock().unwrap().recv();
                        let Ok(job) = job else {
                            break;
                        };
                        job.compress(&mut scratch, &mut sweep);
                    }
                })
            })
            .collect();
        Self { jobs, workers }
    }
    pub fn fragment(
        &self,
        w: usize,
        depth: u8,
        max_pending: usize,
        pricer: Option<&PricePool>,
    ) -> Gif {
        Gif {
            depth,
            jobs: Some(self.jobs.clone()),
            owned_pool: None,
            owned_pricer: None,
            pricer_tx: pricer.map(|p| p.tx.clone()),
            max_pending: max_pending.max(2),
            pending: VecDeque::new(),
            dict: Box::new(Dictionary::new(0)),
            bytes: Vec::new(),
            width: w,
            local: Vec::new(),
        }
    }
    pub fn finish(self) {
        drop(self.jobs);
        for worker in self.workers {
            worker.join().unwrap();
        }
    }
}

pub fn header(w: usize, h: usize, pal: &[[u8; 3]]) -> (u8, Vec<u8>) {
    let d = depth(pal.len());
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend_from_slice(&(w as u16).to_le_bytes());
    bytes.extend_from_slice(&(h as u16).to_le_bytes());
    bytes.extend([0xf0 | (d - 1), 0, 0]);
    for &c in pal {
        bytes.extend(c);
    }
    bytes.resize(13 + (3 << d), 0);
    bytes.extend_from_slice(b"\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0");
    (d, bytes)
}

pub struct Gif {
    depth: u8,
    jobs: Option<mpsc::SyncSender<Job>>,
    owned_pool: Option<Pool>,
    owned_pricer: Option<PricePool>,
    pricer_tx: Option<mpsc::Sender<PriceWork>>,
    max_pending: usize,
    pending: VecDeque<Pending>,
    dict: Box<Dictionary>,
    pub bytes: Vec<u8>,
    width: usize,
    local: Vec<u8>,
}
impl Gif {
    fn word(&mut self, n: usize) {
        self.bytes.extend_from_slice(&(n as u16).to_le_bytes());
    }
    pub fn new(w: usize, h: usize, pal: &[[u8; 3]], count: usize) -> Self {
        let pool = Pool::new(count);
        let jobs = pool.jobs.clone();
        let owned_pricer =
            (w * h >= 16384 && count >= 3).then(|| PricePool::new((count / 2).clamp(2, 4)));
        let pricer_tx = owned_pricer.as_ref().map(|p| p.tx.clone());
        let (depth, bytes) = header(w, h, pal);
        let max_pending = if w * h > 500_000 {
            count.max(2)
        } else {
            count.min(8) * 2
        };
        Self {
            depth,
            jobs: Some(jobs),
            owned_pool: Some(pool),
            owned_pricer,
            pricer_tx,
            max_pending,
            pending: VecDeque::new(),
            dict: Box::new(Dictionary::new(0)),
            bytes,
            width: w,
            local: Vec::new(),
        }
    }
    // Quantization-and-RDO-only mode for measuring exact partition error without LZW compression.
    pub fn probe(w: usize, pricer: Option<&PricePool>) -> Self {
        Self {
            depth: 8,
            jobs: None,
            owned_pool: None,
            owned_pricer: None,
            pricer_tx: pricer.map(|p| p.tx.clone()),
            max_pending: 0,
            pending: VecDeque::new(),
            dict: Box::new(Dictionary::new(0)),
            bytes: Vec::new(),
            width: w,
            local: Vec::new(),
        }
    }
    pub fn finish_fragment(mut self) -> Vec<u8> {
        self.flush();
        drop(self.pricer_tx.take());
        drop(self.jobs.take());
        self.bytes
    }
    pub fn set_local(&mut self, pal: &[[u8; 3]]) {
        self.local.clear();
        for &rgb in pal {
            self.local.extend(rgb);
        }
        self.local.resize(768, 0);
    }
    fn image(&mut self, area: Rect, data: &[u8], delay: usize, local: &[u8]) {
        let remap = compact(data, local, self.depth);
        let (bits, local, data) = match &remap {
            Some((bits, table, stream)) => (*bits, table.as_slice(), stream.as_slice()),
            None => (8, local, data),
        };
        self.bytes.extend([0x21, 0xf9, 4, 5]);
        self.word(delay);
        self.bytes.extend([((1u16 << bits) - 1) as u8, 0, 0x2c]);
        for v in [area.x, area.y, area.width, area.height] {
            self.word(v);
        }
        if !local.is_empty() {
            self.bytes.push(0x80 | (bits - 1));
            self.bytes.extend_from_slice(local);
        } else {
            self.bytes.push(0);
        }
        self.bytes.push(bits);
        for block in data.chunks(255) {
            self.bytes.push(block.len() as u8);
            self.bytes.extend_from_slice(block);
        }
        self.bytes.push(0);
    }
    pub fn hold(&mut self, delay: usize) {
        if self.jobs.is_none() {
            return;
        }
        self.flush();
        // Leave the whole canvas alone. The transparent index uses the GCT
        // even when adjacent frames use a local palette.
        let mut bits = Bits::start();
        bits.put(255, 9);
        bits.put(257, 9);
        self.image(
            Rect {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            },
            &bits.finish(),
            delay,
            &[],
        );
    }
    pub fn frame(&mut self, data: &[u8], model: crate::rdo::Model<'_>, delay: usize) {
        let w = self.width;
        let Some(mut area) = Rect::bounds(data, w) else {
            return self.hold(delay);
        };
        let mut rect = area.copy(data, w);
        let mut plan;
        if model.lambda > 0. {
            let mut candidate = rect.clone();
            let distortion;
            if let Some(ptx) = self.pricer_tx.as_ref().filter(|_| rect.len() >= 16384) {
                // Price all four limits concurrently on the price pool while
                // the producer runs RDO refinement.
                let rect_arc = Arc::new(rect);
                let shared = Arc::new(AtomicUsize::new(usize::MAX));
                let (rtx, rrx) = mpsc::channel();
                for limit in [4096u16, 2047, 1023, 511] {
                    ptx.send(PriceWork {
                        pixels: Arc::clone(&rect_arc),
                        limit,
                        shared: Arc::clone(&shared),
                        reply: rtx.clone(),
                    })
                    .unwrap();
                }
                drop(rtx);
                distortion = model.refine(&mut candidate, area.positions(w));
                let mut res = [(0u16, 0usize); 4];
                for slot in &mut res {
                    *slot = rrx.recv().unwrap();
                }
                plan = best_plan_from(res, 0, usize::MAX);
                rect = Arc::try_unwrap(rect_arc).unwrap();
            } else {
                plan = Plan::price(&mut self.dict, &rect, 0, usize::MAX);
                distortion = model.refine(&mut candidate, area.positions(w));
            }
            if candidate != rect {
                // Refinement may turn the outermost updates into transparent holds.
                // Compare the new rectangle with the original using its own dimensions.
                let inner = Rect::bounds(&candidate, area.width);
                let frame_cost = |n: usize| n + n.div_ceil(255);
                if inner.is_none() {
                    let saving = frame_cost(plan.bytes) + self.local.len() - frame_cost(4);
                    if distortion < model.lambda * 8. * saving as f32 {
                        return self.hold(delay);
                    }
                } else if let Some(crop) = inner {
                    if crop.width != area.width || crop.height != area.height {
                        candidate = crop.copy(&candidate, area.width);
                    }
                    // When distortion >= 0, refined.bytes must beat plan.bytes
                    // enough to pay for it; prune hopeless limits early.
                    let bound = if distortion >= 0. {
                        let drop = (distortion / (model.lambda * 8.)).floor() as usize;
                        plan.bytes
                            .saturating_sub(drop.saturating_sub(2) * 255 / 256)
                    } else {
                        usize::MAX
                    };
                    let refined = if let Some(ptx) =
                        self.pricer_tx.as_ref().filter(|_| candidate.len() >= 16384)
                    {
                        let cand_arc = Arc::new(candidate);
                        let shared = Arc::new(AtomicUsize::new(bound));
                        let (rtx, rrx) = mpsc::channel();
                        for limit in [2047u16, 1023, 511] {
                            ptx.send(PriceWork {
                                pixels: Arc::clone(&cand_arc),
                                limit,
                                shared: Arc::clone(&shared),
                                reply: rtx.clone(),
                            })
                            .unwrap();
                        }
                        drop(rtx);
                        let b4096 = price_limit_shared(&mut self.dict, &cand_arc, 4096, &shared);
                        let mut res = [(4096u16, b4096), (0, 0), (0, 0), (0, 0)];
                        for slot in &mut res[1..] {
                            *slot = rrx.recv().unwrap();
                        }
                        candidate = Arc::try_unwrap(cand_arc).unwrap();
                        best_plan_from(res, 0, bound)
                    } else {
                        Plan::price(&mut self.dict, &candidate, 0, bound)
                    };
                    if refined.bytes < bound
                        && distortion
                            + model.lambda
                                * 8.
                                * (frame_cost(refined.bytes) as f32 - frame_cost(plan.bytes) as f32)
                            < 0.
                    {
                        area = Rect {
                            x: area.x + crop.x,
                            y: area.y + crop.y,
                            ..crop
                        };
                        plan = refined;
                        rect = candidate;
                    }
                }
            }
        } else {
            plan = Plan::price(&mut self.dict, &rect, 0, usize::MAX);
        }
        for (&idx, i) in rect.iter().zip(area.positions(w)) {
            if idx != 255 {
                model.canvas[i] = idx;
            }
        }
        let Some(jobs) = &self.jobs else {
            return;
        };
        // No references into the live canvas may escape to the workers.
        let opaque = rect
            .contains(&255)
            .then(|| area.positions(w).map(|i| model.canvas[i]).collect());
        let (tx, rx) = mpsc::channel();
        jobs.send(Job {
            rect,
            opaque,
            plan,
            result: tx,
        })
        .unwrap();
        self.pending.push_back(Pending {
            area,
            local: self.local.clone(),
            delay,
            result: rx,
        });
        if self.pending.len() >= self.max_pending {
            self.emit_next();
        }
    }
    fn emit_next(&mut self) {
        let next = self.pending.pop_front().unwrap();
        let bytes = next.result.recv().unwrap();
        self.image(next.area, &bytes, next.delay, &next.local);
    }
    fn flush(&mut self) {
        while !self.pending.is_empty() {
            self.emit_next();
        }
    }
    pub fn finish(mut self) -> Vec<u8> {
        self.flush();
        drop(self.pricer_tx.take());
        if let Some(pricer) = self.owned_pricer.take() {
            pricer.finish();
        }
        drop(self.jobs.take());
        if let Some(pool) = self.owned_pool.take() {
            pool.finish();
        }
        self.bytes.push(0x3b);
        self.bytes
    }
}
