use std::{
    fs::File,
    io::{self, BufRead, BufReader, Error, ErrorKind},
    str::FromStr,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over50Fps {
    Clamp,
    Slowdown,
    Keep,
}

impl FromStr for Over50Fps {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "clamp" => Ok(Self::Clamp),
            "slowdown" => Ok(Self::Slowdown),
            "keep" => Ok(Self::Keep),
            _ => Err(format!(
                "invalid --over-50fps value {s:?}, expected clamp, slowdown, or keep"
            )),
        }
    }
}

pub fn read_timestamps(path: &str) -> io::Result<Vec<f64>> {
    if path == "-" {
        let stdin = io::stdin();
        return parse_timestamps(stdin.lock());
    }
    let file = File::open(path)?;
    parse_timestamps(BufReader::new(file))
}

pub fn parse_timestamps<R: BufRead>(mut reader: R) -> io::Result<Vec<f64>> {
    let mut header = String::new();
    let n = reader.read_line(&mut header)?;
    if n == 0 {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "empty mkvtimestamp_v2 file",
        ));
    }
    let header = header.trim_start_matches('\u{feff}').trim();
    if header != "# timecode format v2" && header != "# timestamp format v2" {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "expected mkvtimestamp_v2 header (# timecode format v2)",
        ));
    }
    let mut timestamps = Vec::new();
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let s = line.trim();
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        let ts: f64 = s.parse().map_err(|_| {
            Error::new(
                ErrorKind::InvalidData,
                format!("invalid mkvtimestamp_v2 timestamp: {s:?}"),
            )
        })?;
        if !ts.is_finite() {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "timestamps must be finite numbers",
            ));
        }
        if let Some(&prev) = timestamps.last() {
            if ts < prev {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "timestamps must be non-decreasing",
                ));
            }
        }
        timestamps.push(ts);
    }
    if timestamps.is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "timestamps contain no frames",
        ));
    }
    Ok(timestamps)
}

// Convert millisecond frame timestamps into kept source frame indices and
// centisecond GIF delays, using cumulative quantization to avoid drift.
pub fn plan_frames(timestamps: &[f64], mode: Over50Fps) -> io::Result<(Vec<usize>, Vec<usize>)> {
    let n = timestamps.len();
    if n == 0 {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "timestamps contain no frames",
        ));
    }
    if n == 1 {
        return Ok((vec![0], vec![10]));
    }
    let t0 = timestamps[0];
    let last_dt = timestamps
        .windows(2)
        .rev()
        .map(|w| w[1] - w[0])
        .find(|&d| d > 0.0)
        .unwrap_or(0.0);
    let end_ms = timestamps[n - 1] + last_dt;
    let span_cs = (end_ms - t0) / 10.0;
    if !span_cs.is_finite() || span_cs < 0.0 || span_cs > (usize::MAX / 2) as f64 {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "timestamp span out of range",
        ));
    }
    let to_cs = |t: f64| -> u64 { ((t - t0) / 10.0).round() as u64 };
    let end_cs = to_cs(end_ms);

    match mode {
        Over50Fps::Clamp => {
            let mut kept = Vec::with_capacity(n);
            let mut kept_cs = Vec::with_capacity(n);
            kept.push(0);
            kept_cs.push(0u64);
            for (i, &t) in timestamps.iter().enumerate().skip(1) {
                let c = to_cs(t);
                if c - *kept_cs.last().unwrap() >= 2 {
                    kept.push(i);
                    kept_cs.push(c);
                }
            }
            let mut delays = Vec::with_capacity(kept.len());
            for w in kept_cs.windows(2) {
                delays.push((w[1] - w[0]) as usize);
            }
            let last_delay = end_cs.saturating_sub(*kept_cs.last().unwrap()).max(2) as usize;
            delays.push(last_delay);
            Ok((kept, delays))
        }
        Over50Fps::Slowdown => {
            let kept: Vec<usize> = (0..n).collect();
            let mut frame_cs: Vec<u64> = timestamps.iter().map(|&t| to_cs(t)).collect();
            frame_cs.push(end_cs);
            let delays: Vec<usize> = frame_cs
                .windows(2)
                .map(|w| (w[1] - w[0]).max(2) as usize)
                .collect();
            Ok((kept, delays))
        }
        Over50Fps::Keep => {
            let kept: Vec<usize> = (0..n).collect();
            let mut frame_cs: Vec<u64> = timestamps.iter().map(|&t| to_cs(t)).collect();
            frame_cs.push(end_cs);
            let delays: Vec<usize> = frame_cs.windows(2).map(|w| (w[1] - w[0]) as usize).collect();
            Ok((kept, delays))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parses_valid_and_rejects_invalid_mkvtimestamp_v2() {
        let data = "\u{feff}# timecode format v2\r\n0\r\n# comment\r\n\r\n33.333\n66.667\n100\n";
        assert_eq!(
            parse_timestamps(Cursor::new(data)).unwrap(),
            vec![0.0, 33.333, 66.667, 100.0]
        );
        let alt = "# timestamp format v2\n5000\n5050\n";
        assert_eq!(
            parse_timestamps(Cursor::new(alt)).unwrap(),
            vec![5000.0, 5050.0]
        );
        for bad in [
            "",
            "0\n50\n",
            "# timecode format v1\n0\n",
            "# timecode format v2\n",
            "# timecode format v2\n0\nabc\n",
            "# timecode format v2\n50\n40\n",
            "# timecode format v2\nNaN\n",
            "# timecode format v2\ninf\n",
        ] {
            assert!(parse_timestamps(Cursor::new(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn exact_cfr_rates_match_across_all_modes() {
        for fps in [1usize, 2, 4, 5, 10, 20, 25, 50] {
            let dt = 1000.0 / fps as f64;
            let ts: Vec<f64> = (0..6).map(|i| i as f64 * dt).collect();
            for mode in [Over50Fps::Clamp, Over50Fps::Slowdown, Over50Fps::Keep] {
                let (kept, delays) = plan_frames(&ts, mode).unwrap();
                assert_eq!(kept, vec![0, 1, 2, 3, 4, 5]);
                assert_eq!(delays, vec![100 / fps; 6]);
            }
        }
    }

    #[test]
    fn thirty_fps_uses_drift_free_cadence() {
        let ts = [0.0, 33.0, 67.0, 100.0, 133.0, 167.0, 200.0, 233.0];
        for mode in [Over50Fps::Clamp, Over50Fps::Slowdown, Over50Fps::Keep] {
            let (kept, delays) = plan_frames(&ts, mode).unwrap();
            assert_eq!(kept, (0..8).collect::<Vec<_>>());
            assert_eq!(delays, vec![3, 4, 3, 3, 4, 3, 3, 4]);
            assert_eq!(delays.iter().sum::<usize>(), 27);
        }
    }

    #[test]
    fn over_50fps_modes_behave_as_specified() {
        // 60 fps (15 frames = 250 ms)
        let ts60 = [
            0.0, 17.0, 33.0, 50.0, 67.0, 83.0, 100.0, 117.0, 133.0, 150.0, 167.0, 183.0, 200.0,
            217.0, 233.0,
        ];
        let (kept, delays) = plan_frames(&ts60, Over50Fps::Clamp).unwrap();
        assert_eq!(kept, vec![0, 1, 3, 4, 6, 7, 9, 10, 12, 13]);
        assert_eq!(delays, vec![2, 3, 2, 3, 2, 3, 2, 3, 2, 3]);
        assert_eq!(delays.iter().sum::<usize>(), 25);

        let (kept, delays) = plan_frames(&ts60, Over50Fps::Slowdown).unwrap();
        assert_eq!(kept, (0..15).collect::<Vec<_>>());
        assert_eq!(delays, vec![2; 15]);

        let (kept, delays) = plan_frames(&ts60, Over50Fps::Keep).unwrap();
        assert_eq!(kept, (0..15).collect::<Vec<_>>());
        assert_eq!(delays, vec![2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 1, 2]);
        assert_eq!(delays.iter().sum::<usize>(), 25);

        // 100 fps (4 frames = 40 ms)
        let ts100 = [0.0, 10.0, 20.0, 30.0];
        assert_eq!(
            plan_frames(&ts100, Over50Fps::Clamp).unwrap(),
            (vec![0, 2], vec![2, 2])
        );
        assert_eq!(
            plan_frames(&ts100, Over50Fps::Slowdown).unwrap(),
            (vec![0, 1, 2, 3], vec![2, 2, 2, 2])
        );
        assert_eq!(
            plan_frames(&ts100, Over50Fps::Keep).unwrap(),
            (vec![0, 1, 2, 3], vec![1, 1, 1, 1])
        );
    }

    #[test]
    fn vfr_nonzero_start_and_duplicates() {
        let ts = [5000.0, 5050.0, 5550.0, 5600.0, 5600.0];
        assert_eq!(
            plan_frames(&ts, Over50Fps::Clamp).unwrap(),
            (vec![0, 1, 2, 3], vec![5, 50, 5, 5])
        );
        assert_eq!(
            plan_frames(&ts, Over50Fps::Slowdown).unwrap(),
            (vec![0, 1, 2, 3, 4], vec![5, 50, 5, 2, 5])
        );
        assert_eq!(
            plan_frames(&ts, Over50Fps::Keep).unwrap(),
            (vec![0, 1, 2, 3, 4], vec![5, 50, 5, 0, 5])
        );
        // Single frame
        assert_eq!(
            plan_frames(&[1234.0], Over50Fps::Clamp).unwrap(),
            (vec![0], vec![10])
        );
        // All-equal timestamps
        assert_eq!(
            plan_frames(&[0.0, 0.0], Over50Fps::Clamp).unwrap(),
            (vec![0], vec![2])
        );
    }
}
