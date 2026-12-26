#[cfg(test)]
#[allow(unused_imports)]
use crate::sweep::edges;
use crate::sweep::{edges_with, first, span, Scratch, STEP};
use std::{
    collections::VecDeque,
    sync::{mpsc, Arc, Condvar, Mutex},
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
    table: [u32; 8192],
    dirty: [u16; 4096],
    dirty_len: usize,
    transparent: [u16; 4096],
    pairs: Vec<u16>,
    epoch: u16,
    next: u16,
    prefix: u16,
}
impl Dictionary {
    fn new(x: u8) -> Self {
        Self {
            table: [0; 8192],
            dirty: [0; 4096],
            dirty_len: 0,
            transparent: [0; 4096],
            pairs: vec![0; 65536],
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
        for &i in &self.dirty[..self.dirty_len] {
            self.table[i as usize] = 0;
        }
        self.dirty_len = 0;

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
    #[inline]
    fn extend(&mut self, x: u8, limit: u16) -> bool {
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
                self.dirty[self.dirty_len] = i as u16;
                self.dirty_len += 1;
            }
        }

        if self.next < limit {
            self.next += 1;
        }
        self.prefix = x as u16;
        false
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
fn fixed_bytes_peak(
    dict: &mut Dictionary,
    pixels: &[u8],
    limit: u16,
    bound: usize,
) -> (usize, u16) {
    let mut used = 9;
    let mut resets = false;
    let max_bits = bound.saturating_sub(1).saturating_mul(8);
    dict.reset(pixels[0]);
    for &x in &pixels[1..] {
        let full = dict.next == limit;
        if !dict.extend(x, limit) {
            if full {
                resets = true;
                used += dict.segment_bits();
                if used > max_bits {
                    return (bound, limit);
                }
                dict.reset(x);
            } else if bound != usize::MAX && (dict.next & 63) == 0 && used + dict.segment_bits() > max_bits {
                return (bound, limit);
            }
        }
    }
    let peak = if resets { limit } else { dict.next };
    ((used + dict.segment_bits()).div_ceil(8), peak)
}

#[cfg(test)]
#[allow(dead_code)]
fn fixed_bytes(dict: &mut Dictionary, pixels: &[u8], limit: u16, bound: usize) -> usize {
    fixed_bytes_peak(dict, pixels, limit, bound).0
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
        let (bytes, peak) = fixed_bytes_peak(dict, pixels, 4096, best.bytes);
        if bytes < best.bytes {
            best.bytes = bytes;
            best.limit = 4096;
        }
        for limit in [2047, 1023, 511] {
            if peak < limit {
                continue;
            }
            let (bytes, _) = fixed_bytes_peak(dict, pixels, limit, best.bytes);
            if bytes < best.bytes {
                best.bytes = bytes;
                best.limit = limit;
            }
        }
        best
    }
    fn materialize(self, dict: &mut Dictionary, sweep: &mut Scratch, variants: &[&[u8]]) -> Vec<u8> {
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

struct Shared {
    queue: Mutex<(VecDeque<Job>, bool)>,
    ready: Condvar,
}

pub struct Pool {
    shared: Arc<Shared>,
    workers: Vec<thread::JoinHandle<()>>,
    concurrency: usize,
}
impl Pool {
    pub fn new(workers: usize, concurrency: usize) -> Self {
        let shared = Arc::new(Shared {
            queue: Mutex::new((VecDeque::new(), false)),
            ready: Condvar::new(),
        });
        let workers = (0..workers)
            .map(|_| {
                let shared = Arc::clone(&shared);
                thread::spawn(move || {
                    let mut dict = Dictionary::new(0);
                    let mut sweep = Scratch::new();
                    loop {
                        let job = {
                            let mut state = shared.queue.lock().unwrap();
                            while state.0.is_empty() && !state.1 {
                                state = shared.ready.wait(state).unwrap();
                            }
                            state.0.pop_front()
                        };
                        let Some(job) = job else {
                            break;
                        };
                        job.compress(&mut dict, &mut sweep);
                    }
                })
            })
            .collect();
        Self {
            shared,
            workers,
            concurrency: concurrency.max(1),
        }
    }
    fn send(&self, job: Job) {
        let mut state = self.shared.queue.lock().unwrap();
        state.0.push_back(job);
        self.shared.ready.notify_one();
    }
    fn try_work(&self, dict: &mut Dictionary, sweep: &mut Scratch) -> bool {
        let job = self.shared.queue.lock().unwrap().0.pop_front();
        if let Some(job) = job {
            job.compress(dict, sweep);
            true
        } else {
            false
        }
    }
    fn concurrency(&self) -> usize {
        self.concurrency
    }
}
impl Drop for Pool {
    fn drop(&mut self) {
        {
            let mut state = self.shared.queue.lock().unwrap();
            state.1 = true;
            self.shared.ready.notify_all();
        }
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

pub struct Gif {
    depth: u8,
    pool: Arc<Pool>,
    pending: VecDeque<Pending>,
    dict: Box<Dictionary>,
    sweep: Scratch,
    pub bytes: Vec<u8>,
    width: usize,
    local: Vec<u8>,
}
impl Gif {
    fn word(&mut self, n: usize) {
        self.bytes.extend_from_slice(&(n as u16).to_le_bytes());
    }
    #[allow(dead_code)]
    pub fn new(w: usize, h: usize, pal: &[[u8; 3]], count: usize) -> Self {
        Self::with_pool(w, h, pal, Arc::new(Pool::new(count, count)))
    }
    pub fn with_pool(w: usize, h: usize, pal: &[[u8; 3]], pool: Arc<Pool>) -> Self {
        let depth = depth(pal.len());
        let mut gif = Self {
            depth,
            pool,
            pending: VecDeque::new(),
            dict: Box::new(Dictionary::new(0)),
            sweep: Scratch::new(),
            bytes: b"GIF89a".to_vec(),
            width: w,
            local: Vec::new(),
        };
        gif.word(w);
        gif.word(h);
        gif.bytes.extend([0xf0 | (depth - 1), 0, 0]);
        for &c in pal {
            gif.bytes.extend(c);
        }
        gif.bytes.resize(13 + (3 << depth), 0);
        gif.bytes
            .extend_from_slice(b"\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0");
        gif
    }
    pub fn use_global(&mut self) {
        self.local.clear();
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
    pub fn hold(&mut self, mut delay: usize) {
        self.flush();
        // Leave the whole canvas alone. The transparent index uses the GCT
        // even when adjacent frames use a local palette.
        let mut bits = Bits::start();
        bits.put(255, 9);
        bits.put(257, 9);
        let stream = bits.finish();
        let area = Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        loop {
            let step = delay.min(u16::MAX as usize);
            self.image(area, &stream, step, &[]);
            delay -= step;
            if delay == 0 {
                break;
            }
        }
    }
    pub fn frame(&mut self, data: &[u8], model: crate::rdo::Model<'_>, delay: usize) {
        let w = self.width;
        let Some(mut area) = Rect::bounds(data, w) else {
            return self.hold(delay);
        };
        let mut rect = area.copy(data, w);
        let dict = &mut self.dict;
        let mut plan = Plan::price(dict, &rect, 0, usize::MAX);
        if model.lambda > 0. {
            let mut candidate = rect.clone();
            let distortion = model.refine(&mut candidate, area.positions(w));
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
                let cropped = crop.width != area.width || crop.height != area.height;
                let better = |b: usize| {
                    distortion
                        + model.lambda * 8. * (frame_cost(b) as f32 - frame_cost(plan.bytes) as f32)
                        < 0.
                };
                if (cropped || candidate != rect) && better(0) {
                    if cropped {
                        candidate = crop.copy(&candidate, area.width);
                    }
                    let bound = if !better(plan.bytes) {
                        let (mut lo, mut hi) = (0usize, plan.bytes);
                        while lo < hi {
                            let mid = lo + (hi - lo) / 2;
                            if better(mid) {
                                lo = mid + 1;
                            } else {
                                hi = mid;
                            }
                        }
                        lo
                    } else {
                        usize::MAX
                    };
                    let refined = Plan::price(dict, &candidate, 0, bound);
                    if refined.bytes < bound && better(refined.bytes) {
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
        }
        for (&idx, i) in rect.iter().zip(area.positions(w)) {
            if idx != 255 {
                model.canvas[i] = idx;
            }
        }
        // No references into the live canvas may escape to the workers.
        let opaque = rect
            .contains(&255)
            .then(|| area.positions(w).map(|i| model.canvas[i]).collect());
        let (tx, rx) = mpsc::channel();
        self.pool.send(Job {
            rect,
            opaque,
            plan,
            result: tx,
        });
        let first_delay = delay.min(u16::MAX as usize);
        self.pending.push_back(Pending {
            area,
            local: self.local.clone(),
            delay: first_delay,
            result: rx,
        });
        if delay > u16::MAX as usize {
            self.hold(delay - first_delay);
        } else if self.pending.len() >= self.pool.concurrency() * 2 {
            self.emit_next();
        }
    }
    fn emit_next(&mut self) {
        let next = self.pending.pop_front().unwrap();
        let bytes = loop {
            match next.result.try_recv() {
                Ok(bytes) => break bytes,
                Err(mpsc::TryRecvError::Empty) => {
                    if !self.pool.try_work(&mut self.dict, &mut self.sweep) {
                        break next.result.recv().unwrap();
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => panic!("compression worker disconnected"),
            }
        };
        self.image(next.area, &bytes, next.delay, &next.local);
    }
    fn flush(&mut self) {
        while !self.pending.is_empty() {
            self.emit_next();
        }
    }
    pub fn finish(mut self) -> Vec<u8> {
        self.flush();
        self.bytes.push(0x3b);
        self.bytes
    }
}
