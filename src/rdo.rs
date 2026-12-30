use crate::color::{distance, Lab};

#[derive(Clone, Copy)]
pub struct Target {
    pub x: Lab,
    pub penalty: f32,
    pub bit_weight: f32,
}

impl Default for Target {
    fn default() -> Self {
        Self {
            x: [0.; 3],
            penalty: 0.,
            bit_weight: 1.,
        }
    }
}

pub struct Model<'a> {
    pub colors: &'a [Lab],
    pub targets: &'a [Target],
    pub canvas: &'a mut [u8],
    pub lambda: f32,
}

// A trie of LZW phrase extensions. Children are keyed by the symbol that
// extends the pending prefix. Only an extension can avoid emitting that prefix.
#[derive(Clone, Copy, Default)]
struct Link {
    symbol: u8,
    sibling: u16,
}

impl Model<'_> {
    pub fn refine(&self, rect: &mut [u8], positions: impl Iterator<Item = usize>) -> f32 {
        let mut children = [0u16; 4096];
        let mut transparent = [0u16; 4096];
        let mut links = [Link::default(); 4096];
        let mut next = 258u16;
        let mut width = 9;
        let mut prefix = rect[0] as usize;
        let mut distortion = 0.;
        for (v, i) in rect.iter_mut().zip(positions).skip(1) {
            // A hold can only extend with transparency or the canvas
            // color. Both have zero extra distortion and transparency
            // wins ties, so a direct hit needs no target or sibling scan.
            if *v == 255 && transparent[prefix] != 0 {
                prefix = transparent[prefix] as usize;
                continue;
            }
            let mut child = children[prefix];
            if child != 0 {
                let old = self.canvas[i];
                if *v == 255 {
                    // Since transparent[prefix] == 0, only `old` can match.
                    if old != 255 {
                        let mut winner = 0u16;
                        while child != 0 {
                            let link = links[child as usize];
                            if link.symbol == old {
                                winner = child;
                                break;
                            }
                            child = link.sibling;
                        }
                        if winner != 0 {
                            let target = self.targets[i];
                            let d0 = distance(target.x, self.colors[old as usize]);
                            let bits = if next == 4096 { 24 } else { width };
                            if d0 < d0 + target.bit_weight * self.lambda * bits as f32 {
                                *v = old;
                                prefix = winner as usize;
                                continue;
                            }
                        }
                    }
                } else {
                    let target = self.targets[i];
                    let cost = |code: u8| {
                        let color = if code == 255 { old } else { code };
                        if color == 255 {
                            return f32::INFINITY;
                        }
                        distance(target.x, self.colors[color as usize])
                            + if color == old { 0. } else { target.penalty }
                    };
                    let d0 = cost(*v);
                    let weight = target.bit_weight;
                    let bits = if next == 4096 { 24 } else { width };
                    let mut best = d0 + weight * self.lambda * bits as f32;
                    let mut winner = 0;
                    while child != 0 {
                        let link = links[child as usize];
                        let d = cost(link.symbol);
                        if d < best {
                            best = d;
                            winner = child;
                            if d <= d0 {
                                break;
                            }
                        }
                        child = link.sibling;
                    }
                    if winner != 0 {
                        *v = links[winner as usize].symbol;
                        distortion += (best - d0) / weight;
                        prefix = winner as usize;
                        continue;
                    }
                }
            }
            if next == 4096 {
                children.fill(0);
                transparent.fill(0);
                next = 258;
                width = 9;
            } else {
                if next == 1 << width {
                    width += 1;
                }
                links[next as usize] = Link {
                    symbol: *v,
                    sibling: children[prefix],
                };
                children[prefix] = next;
                if *v == 255 {
                    transparent[prefix] = next;
                }
                next += 1;
            }
            prefix = *v as usize;
        }
        distortion
    }
}

#[test]
fn held_tie_prefers_transparency_over_the_newest_child() {
    // Insert (0,255), then (0,1), then ask to hold canvas color 1.
    let mut rect = [0, 255, 0, 1, 0, 255];
    let mut canvas = [1; 6];
    canvas[3] = 255;
    let mut targets = [Target::default(); 6];
    targets[3].x = [10.; 3];
    targets[1].x = [10.; 3];
    targets[5].x = [10.; 3];
    let m = Model {
        colors: &[[0.; 3], [10.; 3]],
        targets: &targets,
        canvas: &mut canvas,
        lambda: 0.1,
    };
    m.refine(&mut rect, 0..6);
    assert_eq!(rect[5], 255);
}

#[test]
fn clear_discards_a_cached_transparent_extension() {
    // Insert (200, transparent), fill the dictionary with unique pairs,
    // then force a CLEAR on the next 200. Only (200, 1) can extend the
    // final hold in the new dictionary.
    let mut rect = vec![200, 255];
    rect.extend(
        (0..64)
            .flat_map(|a| (64..128).flat_map(move |b| [a, b]))
            .take(3837),
    );
    rect.extend([200, 1, 200, 255]);
    let colors: Vec<_> = (0..=200).map(|v| [v as f32; 3]).collect();
    let targets: Vec<_> = rect
        .iter()
        .map(|&v| Target {
            x: colors[if v == 255 { 1 } else { v as usize }],
            ..Target::default()
        })
        .collect();
    let mut canvas = vec![1; rect.len()];
    let model = Model {
        colors: &colors,
        targets: &targets,
        canvas: &mut canvas,
        lambda: 0.01,
    };
    assert_eq!(model.refine(&mut rect, 0..targets.len()), 0.);
    assert_eq!(rect.last(), Some(&1));
}
