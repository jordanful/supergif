// Price every reset edge of the LZW search in one pass over the pixels.
//
// One parse per open start runs in lockstep with the others. All of them read
// the same pixels, so their dictionaries are subsets of one trie: each phrase
// is stored once, with a 64-bit set of the starts that hold it. The starts with
// a phrase boundary at the same pixel walk the trie together, and each leaves
// the walk where its own dictionary ends. The price of an edge depends only on
// its number of phrases, so no codes are assigned.

pub const STEP: usize = 256;
// Every start prices edges to the next 48 boundaries. Every 48th start also
// prices 15 long ones, to every 48th boundary, across low-entropy spans.
const SHORT: usize = 48;
const LONG: usize = 15;
const LONG_SPAN: usize = (LONG + 1) * SHORT;
// The phrase that a segment begins as its dictionary freezes at 4096 codes.
const FULL: usize = 4096 - 257;
// Holding a phrase of n symbols takes n * (n - 1) / 2 earlier pixels, so no
// phrase within LONG_SPAN blocks is longer than 627. A block and the boundaries
// found from it fit in this ring.
const RING: usize = 1024;
// A start that holds a run of one color holds every shorter one. Tracking the
// longest run per color lets every run of length >= 2 bypass the trie.
const RUN: usize = 1;
// Marks a run of that color as the parent of a phrase. Other parents are a
// color, or 256 plus the number of a phrase.
const RUN_PARENT: u32 = 1 << 22;

// The first edge of start i. Its edges end where those of i + 1 begin.
pub fn first(i: usize) -> usize {
    i * SHORT + i.div_ceil(SHORT) * LONG
}
// The number of blocks that edge k of a start crosses.
pub fn span(k: usize) -> usize {
    if k < SHORT {
        k + 1
    } else {
        (2 + k - SHORT) * SHORT
    }
}
fn reach(i: usize) -> usize {
    if i.is_multiple_of(SHORT) {
        LONG_SPAN
    } else {
        SHORT
    }
}

// The bits of a segment of n phrases, then CLEAR or EOI. A phrase takes 9 bits,
// or up to 12 once 512, 1024 and 2048 codes exist.
fn price(n: usize) -> usize {
    let next = 257 + n.min(FULL);
    (next - 257) * 9
        + next.saturating_sub(512)
        + next.saturating_sub(1024)
        + next.saturating_sub(2048)
        + (next.ilog2() as usize + 1).min(12)
        + 12 * n.saturating_sub(FULL)
}

#[inline(always)]
fn mix(h: u64, x: u32) -> u64 {
    (h ^ (x as u64 + 1)).wrapping_mul(0x9e3779b97f4a7c15)
}
fn members(mut set: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        let s = set.trailing_zeros() as usize;
        set &= set.wrapping_sub(1);
        (s < 64).then_some(s)
    })
}

const WAYS: usize = 4;
const PROBES: usize = 16;
// One cache line of phrases: parent and last symbol, the last block that used
// the phrase, and the starts that held it then.
#[derive(Clone, Copy, Default)]
#[repr(align(64))]
struct Bucket {
    key: [u32; WAYS],
    seen: [u32; WAYS],
    held: [u64; WAYS],
}
struct Trie {
    buckets: Vec<Bucket>,
    // A phrase that finds its bucket full goes to a later one. Before block
    // spill[j], an open start may hold a phrase that went past bucket j. A search
    // reads on only then, so buckets of old phrases do not slow it down.
    spill: Vec<u32>,
    // The starts open in each block that are still open. Closing a start here
    // removes it from every phrase, and a phrase that nobody holds is free.
    open: Vec<u64>,
    // Global monotonic block offset so resetting skips zeroing buckets and spill.
    base: u32,
}
impl Trie {
    fn new() -> Self {
        Self {
            buckets: Vec::new(),
            spill: Vec::new(),
            open: Vec::new(),
            base: 1,
        }
    }
    fn reset(&mut self, size: usize, blocks: usize) {
        // Advance past every block and spill timestamp written by the previous sweep.
        let prev_advance = self.open.len() as u32 + LONG_SPAN as u32 + 1;
        let new_span = blocks as u32 + LONG_SPAN as u32 + 1;
        let next_base = self.base.checked_add(prev_advance);
        let fits = next_base.is_some_and(|b| b.checked_add(new_span).is_some());
        if self.buckets.len() != size || !fits {
            self.buckets.resize(size, Bucket::default());
            self.spill.resize(size, 0);
            self.buckets.fill(Bucket::default());
            self.spill.fill(0);
            self.base = 1;
        } else {
            self.base = next_base.unwrap();
        }
        self.open.clear();
    }
    // Return the starts in `set` that hold this phrase, and its number. Add it
    // to the others, except those in `full`. None means the table is too small.
    // The hash only picks a bucket. The key makes each match exact, because a
    // phrase cannot be freed while a longer one is held.
    #[inline(always)]
    fn visit(&mut self, parent: u32, x: u8, hash: u64, set: u64, full: u64) -> Option<(u64, u32)> {
        debug_assert!(parent < 2 * RUN_PARENT);
        let key = 1 << 31 | parent << 8 | x as u32; // zero marks an unused slot
        let base = self.base;
        let block = base + (self.open.len() - 1) as u32;
        let wrap = self.buckets.len() - 1;
        let home = (hash >> (64 - self.buckets.len().ilog2())) as usize;
        for d in 0..PROBES {
            let j = (home + d) & wrap;
            let c = &mut self.buckets[j];
            let mut hit = 0u32;
            for (w, &k) in c.key.iter().enumerate() {
                hit |= ((k == key) as u32) << w;
            }
            if hit != 0 {
                let w = hit.trailing_zeros() as usize % WAYS;
                let seen = c.seen[w];
                let live_open = if seen >= base {
                    self.open[(seen - base) as usize]
                } else {
                    0
                };
                let held = c.held[w] & live_open;
                c.held[w] = held | set & !full;
                c.seen[w] = block;
                for back in 0..d {
                    self.spill[(home + back) & wrap] = block + LONG_SPAN as u32;
                }
                return Some((set & held, (j * WAYS + w) as u32));
            }
            if self.spill[j] <= block {
                break;
            }
        }
        let add = set & !full;
        if add == 0 {
            return Some((0, 0));
        }
        for d in 0..PROBES {
            let j = (home + d) & wrap;
            let c = &mut self.buckets[j];
            for w in 0..WAYS {
                let seen = c.seen[w];
                let live_open = if seen >= base {
                    self.open[(seen - base) as usize]
                } else {
                    0
                };
                if c.held[w] & live_open == 0 {
                    c.key[w] = key;
                    c.seen[w] = block;
                    c.held[w] = add;
                    return Some((0, 0));
                }
            }
            self.spill[j] = block + LONG_SPAN as u32;
        }
        None
    }
}

// Reusable scratch buffers owned by each compression worker.
pub struct Scratch {
    trie: Trie,
    // Transposed [color][start] so all 64 starts for one color occupy two cache lines.
    runs: Box<[[u16; 64]; 256]>,
    // Bitmask of colors modified by each start, for sparse reset on start open.
    touched: [[u64; 4]; 64],
}
impl Scratch {
    pub fn new() -> Self {
        Self {
            trie: Trie::new(),
            runs: Box::new([[RUN as u16; 64]; 256]),
            touched: [[0; 4]; 64],
        }
    }
}

// The price in bits and the mask of an edge. u16::MAX marks one never taken.
pub type Edge = (u16, u8);

// The cheapest way to take each edge, or to reach the end of the image if that
// comes first. The lowest mask wins ties.
#[cfg(test)]
#[allow(dead_code)]
pub fn edges(variants: &[&[u8]]) -> Vec<Edge> {
    edges_with(&mut Scratch::new(), variants)
}

pub fn edges_with(scratch: &mut Scratch, variants: &[&[u8]]) -> Vec<Edge> {
    let len = variants[0].len();
    let n = len.div_ceil(STEP);
    let mut edges = vec![(u16::MAX, 0); first(n)];
    let mut size = (len / 4).next_power_of_two().clamp(64, 8192);
    for (mask, pixels) in variants.iter().enumerate() {
        // An earlier mask with the same pixels over the whole reach of a start
        // wins every tie there.
        let mut skip = vec![false; n];
        for other in &variants[..mask] {
            let mut same = 0;
            for i in (0..n).rev() {
                let r = i * STEP..len.min((i + 1) * STEP);
                same = if pixels[r.clone()] == other[r] {
                    same + 1
                } else {
                    0
                };
                skip[i] |= same >= reach(i).min(n - i);
            }
        }
        if skip.iter().all(|&s| s) {
            continue;
        }
        // Repeating a sweep that ran out of space finds the same prices again.
        while !sweep(scratch, size, pixels, &skip, mask as u8, &mut edges) {
            size *= 2;
        }
    }
    edges
}

// Count how often each start occurs in the sets, one counter bit per plane.
fn tally(sets: &[u64], count: &mut [usize; 64]) {
    let mut planes = [0u64; STEP.ilog2() as usize + 1];
    for &set in sets {
        let mut carry = set;
        for plane in &mut planes {
            (*plane, carry) = (*plane ^ carry, *plane & carry);
        }
    }
    for (k, plane) in planes.iter().enumerate() {
        for (s, n) in count.iter_mut().enumerate() {
            *n += ((plane >> s & 1) as usize) << k;
        }
    }
}

// Lower the edges to their prices with this mask. Return false if the open
// starts hold too many phrases for the table.
fn sweep(
    scratch: &mut Scratch,
    size: usize,
    pixels: &[u8],
    skip: &[bool],
    mask: u8,
    edges: &mut [Edge],
) -> bool {
    let len = pixels.len();
    let n = skip.len();
    scratch.trie.reset(size, n);
    let trie = &mut scratch.trie;
    let runs = &mut *scratch.runs;
    let touched = &mut scratch.touched;
    // Reset any colors touched by a previous sweep.
    for (s, mask_words) in touched.iter_mut().enumerate() {
        for (word, slot) in mask_words.iter_mut().enumerate() {
            let mut bits = *slot;
            if bits != 0 {
                *slot = 0;
                while bits != 0 {
                    let c = (word << 6) | bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    runs[c][s] = RUN as u16;
                }
            }
        }
    }
    // ring[p]: the starts that begin a phrase at pixel p.
    let mut ring = [0u64; RING];
    let mut run_end = 0;
    // The block where each start began, and the phrases it has begun since.
    let mut origin = [0; 64];
    let mut count = [0; 64];
    let (mut live, mut full) = (0u64, 0u64);
    for (b, &skip) in skip.iter().enumerate() {
        let base = b * STEP;
        let end = (base + STEP).min(len);
        if !skip {
            // A start closes before the next one with the same number opens.
            let s = if b.is_multiple_of(SHORT) {
                SHORT + b / SHORT % (LONG + 1)
            } else {
                b % SHORT
            };
            origin[s] = b;
            count[s] = 0;
            for (word, slot) in touched[s].iter_mut().enumerate() {
                let mut bits = *slot;
                if bits != 0 {
                    *slot = 0;
                    while bits != 0 {
                        let c = (word << 6) | bits.trailing_zeros() as usize;
                        bits &= bits - 1;
                        runs[c][s] = RUN as u16;
                    }
                }
            }
            live |= 1 << s;
            full &= !(1 << s);
            ring[base & (RING - 1)] |= 1 << s;
        }
        trie.open.push(live);
        // Starts whose dictionary may freeze within this block count as they go.
        let near = members(live & !full)
            .filter(|&s| count[s] + STEP >= FULL)
            .fold(0u64, |set, s| set | 1 << s);
        let mut early = count;
        for p in base..end {
            let mut set = ring[p & (RING - 1)];
            if set == 0 {
                continue;
            }
            if set & near != 0 {
                for s in members(set & near) {
                    early[s] += 1;
                    full |= ((early[s] >= FULL) as u64) << s;
                }
            }
            // Each start leaves the set where it ends its phrase. It adds the
            // phrase with the next symbol and begins another at that symbol.
            let x = pixels[p];
            let mut q = p + 1;
            if q >= len {
                continue;
            }
            let (mut parent, mut hash) = if pixels[q] == x {
                if p >= run_end {
                    let rest = pixels[q + 1..].iter().position(|&y| y != x);
                    run_end = rest.map_or(len, |k| q + 1 + k);
                }
                let run = run_end - p;
                let row = &mut runs[x as usize];
                let word = (x >> 6) as usize;
                let bit = 1u64 << (x & 63);
                let mut rem = set;
                while rem != 0 {
                    let s = rem.trailing_zeros() as usize;
                    rem &= rem - 1;
                    let held = row[s] as usize;
                    if held < run {
                        ring[(p + held) & (RING - 1)] |= 1 << s;
                        if (full >> s) & 1 == 0 {
                            row[s] = (held + 1) as u16;
                            touched[s][word] |= bit;
                        }
                        set ^= 1 << s;
                    }
                }
                if set == 0 || run_end == len {
                    continue;
                }
                q = run_end;
                let parent = RUN_PARENT | (run as u32) << 8 | x as u32;
                (parent, mix(0, parent))
            } else {
                let parent = x as u32;
                (parent, mix(0, parent))
            };
            while q < len {
                let y = pixels[q];
                hash = mix(hash, y as u32);
                let Some((held, slot)) = trie.visit(parent, y, hash, set, full) else {
                    return false;
                };
                ring[q & (RING - 1)] |= set & !held;
                set = held;
                if set == 0 {
                    break;
                }
                parent = slot + 256;
                q += 1;
            }
        }
        let begun = &mut ring[base & (RING - 1)..][..end - base];
        tally(begun, &mut count);
        begun.fill(0);

        let mut closing = 0u64;
        for s in members(live) {
            let i = origin[s];
            let crossed = b + 1 - i;
            let edge = if crossed <= SHORT {
                Some(crossed - 1)
            } else if crossed.is_multiple_of(SHORT) || b + 1 == n {
                Some(SHORT - 2 + crossed.div_ceil(SHORT))
            } else {
                None
            };
            // Prices are 16 bits. A frozen dictionary stops at the limit.
            let bits = price(count[s]);
            let fits = bits < u16::MAX as usize;
            if let (Some(k), true) = (edge, fits) {
                let best = &mut edges[first(i) + k];
                if bits < best.0 as usize {
                    *best = (bits as u16, mask);
                }
            }
            if !fits || crossed == reach(i) {
                live &= !(1 << s);
                closing |= 1 << s;
                for open in &mut trie.open[i..] {
                    *open &= !(1 << s);
                }
            }
        }
        if closing != 0 {
            // Withdraw the one phrase each closing start may have begun ahead.
            let keep = !closing;
            for p in end..end + RING - STEP {
                ring[p & (RING - 1)] &= keep;
            }
        }
    }
    true
}
