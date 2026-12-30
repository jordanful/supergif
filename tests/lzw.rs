//! Exercise the wire representation independently of the encoder's dictionary.
#[allow(dead_code)]
#[path = "../src/clip.rs"]
mod clip;
#[allow(dead_code)]
#[path = "../src/color.rs"]
mod color;
#[allow(dead_code)]
#[path = "../src/rdo.rs"]
mod rdo;
#[path = "../src/sweep.rs"]
mod sweep;
#[allow(dead_code)]
mod wire {
    include!("../src/gif.rs");

    // Literal expansion decoder with no prefix table, hash or encoder state.
    fn expand(stream: &[u8]) -> Vec<u8> {
        let mut pos: usize = 0;
        let mut width = 9;
        let mut table: Vec<Vec<u8>> = Vec::new();
        let mut prev = Vec::<u8>::new();
        let mut out = Vec::new();
        loop {
            let mut code = 0;
            for k in 0..width {
                code |= (((stream[pos / 8] >> (pos % 8)) & 1) as usize) << k;
                pos += 1;
            }
            if pos == 9 {
                assert_eq!(code, 256);
            }
            if code == 256 {
                table = (0..258).map(|i| vec![i as u8]).collect();
                prev.clear();
                width = 9;
            } else if code == 257 {
                assert!(!prev.is_empty());
                assert_eq!(pos.div_ceil(8), stream.len());
                if !pos.is_multiple_of(8) {
                    assert_eq!(stream[pos / 8] >> (pos % 8), 0);
                }
                return out;
            } else {
                let entry = if code == table.len() {
                    let mut p = prev.clone();
                    p.push(prev[0]);
                    p
                } else {
                    table[code].clone()
                };
                if !prev.is_empty() && table.len() < 4096 {
                    prev.push(entry[0]);
                    table.push(prev);
                    if table.len() == 1 << width && width < 12 {
                        width += 1;
                    }
                }
                out.extend(&entry);
                prev = entry;
            }
        }
    }

    #[test]
    fn end_code_on_width_transition() {
        // An uninterrupted sequence of distinct pairs grows by one code per symbol.
        let pairs: Vec<_> = (0..64)
            .flat_map(|a| (64..128).flat_map(move |b| [a, b]))
            .collect();
        for n in [
            1, 2, 254, 255, 256, 766, 767, 768, 1790, 1791, 1792, 3838, 3839, 3840, 3841,
        ] {
            let data = &pairs[..n];
            assert_eq!(expand(&lzw(data, 4096)), data);
        }
    }

    #[test]
    fn adaptive_clear_and_dictionary_wrap() {
        let mut seed = 771u32;
        let data: Vec<u8> = (0..90000)
            .map(|i| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                match i / 9000 % 3 {
                    0 => 255,
                    1 => (seed >> 24) as u8,
                    _ => (seed >> 29) as u8,
                }
            })
            .collect();
        for limit in [511, 1023, 2047, 4096] {
            let mut bytes = lzw(&data, limit);
            assert_eq!(
                bytes.len(),
                fixed_bytes(&mut Dictionary::new(0), &data, limit, usize::MAX)
            );
            assert_eq!(expand(&bytes), data);
            let n = bytes.len();
            bytes = adaptive(&[&data], bytes.len()).unwrap_or(bytes);
            assert!(bytes.len() <= n);
            assert_eq!(expand(&bytes), data);
        }
        let bytes = adaptive(&[&data], usize::MAX).unwrap();
        assert_eq!(expand(&bytes), data);
    }

    #[test]
    fn trial_cost_matches_actual_bytes_at_boundaries() {
        // Every pair occurs only once before a reset.
        let pairs: Vec<_> = (0..64)
            .flat_map(|a| (64..128).flat_map(move |b| [a, b]))
            .collect();
        let mut dict = Dictionary::new(0);
        for len in [
            1, 2, 254, 255, 256, 766, 767, 768, 1790, 1791, 1792, 3838, 3839, 3840, 3841, 8192,
        ] {
            for limit in [511, 1023, 2047, 4096] {
                let data = &pairs[..len];
                assert_eq!(
                    fixed_bytes(&mut dict, data, limit, usize::MAX),
                    lzw(data, limit).len()
                );
            }
        }
        // Exercise the very long input epoch rollover without a giant buffer.
        dict.epoch = u16::MAX - 4095;
        dict.pairs[12] = 4096 | 258;
        dict.reset(0);
        assert!(!dict.extend(12, 4096));
    }

    #[test]
    fn switching_masks_preserves_the_canvas() {
        // Each section has a different best representation. Holding on
        // alternate pixels is free only where the previous canvas matches.
        let n = 65536;
        let old: Vec<_> = (0..n).map(|i| ((i * 31 + i / 19) % 201) as u8).collect();
        let mut delta = vec![255u8; n];
        let mut repaint = old.clone();
        for i in n / 2..n {
            repaint[i] = 3;
            if old[i] != 3 {
                delta[i] = 3;
            }
        }
        let masks = [&delta[..], &repaint[..]];
        let mixed = adaptive(&masks, usize::MAX).unwrap();
        for mask in masks {
            assert!(mixed.len() < adaptive(&[mask], usize::MAX).unwrap().len());
        }
        let mut shown = expand(&mixed);
        assert_eq!(shown.len(), n);
        for (x, &p) in shown.iter_mut().zip(&old) {
            if *x == 255 {
                *x = p;
            }
        }
        assert_eq!(shown, repaint);
    }

    #[test]
    fn sparse_long_edges_and_single_pixel_tail() {
        // A long constant span wants one uninterrupted dictionary.
        // Include the last partial 256-pixel block in the winner.
        let held = vec![255; 12_288 * 8 + 1];
        let bytes = adaptive(&[&held], usize::MAX).unwrap();
        assert_eq!(bytes, lzw(&held, 4096));
        assert_eq!(expand(&bytes), held);
        // A frequently branching nonliteral prefix exercises all three
        // transition tables and many more than fifteen resets.
        let mut mixed = Vec::new();
        for i in 0..50_000 {
            mixed.extend([255, 255, 9, (i % 251) as u8, 255, (i / 251) as u8]);
        }
        assert_eq!(expand(&lzw(&mixed, 511)), mixed);
    }

    #[test]
    fn local_hold_has_no_palette_or_canvas_effect() {
        let mut gif = Gif::new(4, 3, &[[1, 2, 3]; 255], 1);
        gif.set_local(&[[4, 5, 6]]);
        let mut canvas = [0; 12];
        let start = gif.bytes.len();
        gif.frame(
            &[255; 12],
            crate::rdo::Model {
                colors: &[[0.; 3]],
                canvas: &mut canvas,
                targets: &[],
                lambda: 0.,
            },
            5,
        );
        let frame = &gif.bytes[start..];
        assert_eq!(frame.len(), 25);
        assert_eq!(&frame[13..20], &[1, 0, 1, 0, 0, 8, 4]);
        assert_eq!(expand(&frame[20..24]), [255]);
        assert_eq!(canvas, [0; 12]);
        assert_eq!(gif.local.len(), 768);
        let mask = [255, 255, 255, 255, 255, 2, 1, 255, 255, 255, 255, 255];
        let r = Rect::bounds(&mask, 4).unwrap();
        assert_eq!(r.positions(4).collect::<Vec<_>>(), [5, 6]);
        assert_eq!(r.copy(&mask, 4), [2, 1]);
    }

    #[test]
    fn frozen_dictionary_roundtrip() {
        let mut state = 51515u32;
        let data: Vec<_> = (0..16000)
            .map(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state >> 24) as u8
            })
            .collect();
        let mut bits = Bits::start();
        let mut dict = Dictionary::new(0);
        write_segment(&mut bits, &mut dict, &data, 4096, 257, true);
        assert_eq!(dict.next, 4096);
        assert_eq!(expand(&bits.finish()), data);
        assert_eq!(expand(&adaptive(&[&data], usize::MAX).unwrap()), data);
    }

    #[test]
    fn descriptor_shrinks_after_a_transparent_phrase_extension() {
        // Pixel 3 can continue (0, transparent). The selected rectangle now
        // ends at pixel 2, while the old rightmost canvas value survives.
        let mut gif = Gif::new(4, 1, &[[0; 3]; 255], 1);
        let start = gif.bytes.len();
        let mut canvas = [1, 1, 1, 0];
        let mut targets = [crate::rdo::Target::default(); 4];
        targets[1].x = [10.; 3];
        gif.frame(
            &[0, 255, 0, 1],
            crate::rdo::Model {
                colors: &[[0.; 3], [10.; 3]],
                targets: &targets,
                canvas: &mut canvas,
                lambda: 0.1,
            },
            5,
        );
        let bytes = gif.finish();
        assert_eq!(&bytes[start + 13..start + 17], &[3, 0, 1, 0]);
        assert_eq!(canvas, [0, 1, 0, 0]);
    }

    #[test]
    fn transparent_successor_does_not_survive_epoch_wrap() {
        let mut d = Dictionary::new(0);
        d.prefix = 258;
        d.next = 259;
        assert!(!d.extend(255, 4096));
        d.prefix = 258;
        assert!(d.extend(255, 4096));
        assert_eq!(d.prefix, 259);
        for _ in 0..15 {
            d.reset(0);
        }
        d.prefix = 258;
        d.next = 259;
        assert!(!d.extend(255, 4096));
    }

    // The specification of `edges`: one dictionary per start and mask.
    fn separate_parses(variants: &[&[u8]]) -> Vec<crate::sweep::Edge> {
        let len = variants[0].len();
        let n = len.div_ceil(STEP);
        let mut all = Vec::new();
        let mut dict = Dictionary::new(0);
        for i in 0..n {
            let mut row = vec![(u16::MAX, 0); first(i + 1) - first(i)];
            for (mask, pixels) in variants.iter().enumerate() {
                dict.reset(pixels[i * STEP]);
                let mut frozen = 0;
                let mut pos = i * STEP + 1;
                for (k, edge) in row.iter_mut().enumerate() {
                    if pos >= len && k != 0 {
                        break;
                    }
                    let end = ((i + span(k)) * STEP).min(len);
                    for &x in &pixels[pos..end] {
                        let full = dict.next == 4096;
                        if !dict.extend(x, 4096) && full {
                            frozen += 12;
                        }
                    }
                    pos = end;
                    let bits = dict.segment_bits() + frozen;
                    if bits >= u16::MAX as usize {
                        break;
                    }
                    if bits < edge.0 as usize {
                        *edge = (bits as u16, mask as u8);
                    }
                }
            }
            all.extend(row);
        }
        all
    }

    #[test]
    fn one_sweep_prices_every_edge_like_separate_parses() {
        let mut seed = 1u64;
        let mut random = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 20) as usize % n
        };
        let sizes = [
            1, 2, 255, 256, 257, 12_287, 12_288, 12_289, 24_577, 196_607, 196_865, 300_000,
        ];
        for case in 0..60 {
            let len = *sizes.get(case).unwrap_or(&(1 + random(60_000)));
            let mut data = Vec::new();
            while data.len() < len {
                // The longest possible phrases, then noise that outgrows the
                // table, then phrases that stay in use after their first start.
                let (kind, colors) = match len {
                    196_607 => (1, 1),
                    196_865 => (0, 256),
                    300_000 => (0, 40),
                    _ => (random(5), 1 + random(256)),
                };
                let size = 1 + random([50, 2000, 40_000][case % 3]);
                let width = 1 + random(900);
                for i in 0..size {
                    data.push(match kind {
                        0 => random(colors) as u8,
                        1 => 255,
                        2 => (i / 97 % 3 * 85) as u8,
                        3 if data.len() >= width => data[data.len() - width],
                        _ => (i % width / 9 + (random(9) == 0) as usize) as u8,
                    });
                }
            }
            data.truncate(len);
            let mut masks = vec![data];
            for _ in 0..case % 4 {
                let mut mask = masks[random(masks.len())].clone();
                let from = random(len);
                let to = len.min(from + 1 + random(3000));
                for x in mask[from..to].iter_mut().step_by(1 + case % 3) {
                    *x = 255;
                }
                masks.push(mask);
            }
            let variants: Vec<&[u8]> = masks.iter().map(|m| m.as_slice()).collect();
            assert!(
                edges(&variants) == separate_parses(&variants),
                "case {case}"
            );
        }
        // Reusing one Scratch across a large sweep followed by tiny sweeps must
        // never expose stale block timestamps from the larger sweep.
        let mut scratch = crate::sweep::Scratch::new();
        let big: Vec<u8> = (0..300_000)
            .map(|i| ((i * 37 + i / 13) % 64) as u8)
            .collect();
        let small: Vec<u8> = (0..7_000).map(|i| ((i * 19 + i / 7) % 32) as u8).collect();
        let tiny: Vec<u8> = (0..500).map(|i| (i % 17) as u8).collect();
        for slice in [&big[..], &small[..], &tiny[..], &big[..], &tiny[..]] {
            assert_eq!(
                crate::sweep::edges_with(&mut scratch, &[slice]),
                separate_parses(&[slice])
            );
        }
    }
}
