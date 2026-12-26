#[cfg(unix)]
use std::os::unix::fs::FileExt;
#[cfg(not(unix))]
use std::sync::Mutex;
use std::{
    fs::{File, Metadata},
    io::{self, BufRead, BufReader, Error, ErrorKind, Read, Result, Seek, SeekFrom},
    ops::Range,
};

// Encoding takes several passes over the RGB24 frames. A regular PPM file stays
// on disk, so memory does not grow with the clip. A pipe can be read only once.
pub enum Source {
    // On Unix, pread allows lock-free concurrent reads from both partitions.
    File {
        #[cfg(unix)]
        file: File,
        #[cfg(not(unix))]
        file: Mutex<File>,
        meta: Metadata,
        frame_stride: usize,
        offsets: Vec<u64>,
    },
    Memory {
        data: Vec<u8>,
        frame_stride: usize,
    },
}

fn checked_stride(w: usize, h: usize) -> Result<usize> {
    if !(1..=65535).contains(&w) || !(1..=65535).contains(&h) {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "dimensions must fit in 1..65535",
        ));
    }
    w.checked_mul(h)
        .and_then(|n| n.checked_mul(3))
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, "frame size overflow"))
}

fn read_byte<R: BufRead>(r: &mut R) -> Result<Option<u8>> {
    let mut b = [0u8; 1];
    loop {
        match r.read(&mut b) {
            Ok(0) => return Ok(None),
            Ok(1) => return Ok(Some(b[0])),
            Ok(_) => unreachable!(),
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}

fn skip_comment<R: BufRead>(r: &mut R) -> Result<()> {
    while let Some(b) = read_byte(r)? {
        if b == b'\n' {
            return Ok(());
        }
    }
    Err(Error::new(ErrorKind::UnexpectedEof, "truncated PPM header"))
}

fn read_ppm_number<R: BufRead>(r: &mut R) -> Result<usize> {
    let mut first = loop {
        let b = read_byte(r)?
            .ok_or_else(|| Error::new(ErrorKind::UnexpectedEof, "truncated PPM header"))?;
        if b == b'#' {
            skip_comment(r)?;
            continue;
        }
        if b.is_ascii_whitespace() {
            continue;
        }
        break b;
    };
    if !first.is_ascii_digit() {
        return Err(Error::new(ErrorKind::InvalidData, "invalid PPM header"));
    }
    let mut val = (first - b'0') as usize;
    loop {
        first = read_byte(r)?
            .ok_or_else(|| Error::new(ErrorKind::UnexpectedEof, "truncated PPM header"))?;
        if first.is_ascii_digit() {
            val = val
                .checked_mul(10)
                .and_then(|v| v.checked_add((first - b'0') as usize))
                .ok_or_else(|| Error::new(ErrorKind::InvalidData, "PPM header number overflow"))?;
            continue;
        }
        if first == b'#' {
            skip_comment(r)?;
            return Ok(val);
        }
        if first.is_ascii_whitespace() {
            return Ok(val);
        }
        return Err(Error::new(ErrorKind::InvalidData, "invalid PPM header"));
    }
}

// Parse one P6 PPM header. Returns Ok(None) on clean EOF before the next frame.
fn read_ppm_header<R: BufRead>(r: &mut R) -> Result<Option<(usize, usize)>> {
    let Some(p) = read_byte(r)? else {
        return Ok(None);
    };
    let six = read_byte(r)?
        .ok_or_else(|| Error::new(ErrorKind::UnexpectedEof, "truncated PPM header"))?;
    if p != b'P' || six != b'6' {
        return Err(Error::new(ErrorKind::InvalidData, "invalid PPM magic"));
    }
    let sep = read_byte(r)?
        .ok_or_else(|| Error::new(ErrorKind::UnexpectedEof, "truncated PPM header"))?;
    if sep == b'#' {
        skip_comment(r)?;
    } else if !sep.is_ascii_whitespace() {
        return Err(Error::new(ErrorKind::InvalidData, "invalid PPM magic"));
    }
    let w = read_ppm_number(r)?;
    let h = read_ppm_number(r)?;
    let maxval = read_ppm_number(r)?;
    if maxval != 255 {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "PPM maxval must be 255",
        ));
    }
    let _ = checked_stride(w, h)?;
    Ok(Some((w, h)))
}

fn read_ppm_stream<R: BufRead>(mut reader: R) -> Result<(usize, usize, Source)> {
    let mut dims: Option<(usize, usize)> = None;
    let mut stride = 0usize;
    let mut data = Vec::new();
    while let Some((w, h)) = read_ppm_header(&mut reader)? {
        match dims {
            None => {
                stride = checked_stride(w, h)?;
                dims = Some((w, h));
            }
            Some(prev) if prev != (w, h) => {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "resolution changed midstream",
                ));
            }
            Some(_) => {}
        }
        let start = data.len();
        data.reserve(stride);
        reader.by_ref().take(stride as u64).read_to_end(&mut data)?;
        if data.len() != start + stride {
            return Err(Error::new(ErrorKind::UnexpectedEof, "truncated PPM frame"));
        }
    }
    let Some((w, h)) = dims else {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "expected at least one PPM frame",
        ));
    };
    Ok((
        w,
        h,
        Source::Memory {
            data,
            frame_stride: stride,
        },
    ))
}

impl Source {
    #[cfg(test)]
    pub fn from_memory(data: Vec<u8>, frame_stride: usize) -> Self {
        Self::Memory { data, frame_stride }
    }

    pub fn open_ppm(path: &str) -> Result<(usize, usize, Self)> {
        if path == "-" {
            let stdin = io::stdin();
            return read_ppm_stream(stdin.lock());
        }
        let mut file = File::open(path)?;
        let meta = file.metadata()?;
        // On macOS /dev/stdin can start in the middle of a file.
        if meta.is_file() && file.stream_position()? == 0 {
            let file_len = meta.len();
            let mut reader = BufReader::new(file);
            let mut dims: Option<(usize, usize)> = None;
            let mut stride = 0usize;
            let mut offsets = Vec::new();
            while let Some((w, h)) = read_ppm_header(&mut reader)? {
                match dims {
                    None => {
                        stride = checked_stride(w, h)?;
                        dims = Some((w, h));
                    }
                    Some(prev) if prev != (w, h) => {
                        return Err(Error::new(
                            ErrorKind::InvalidData,
                            "resolution changed midstream",
                        ));
                    }
                    Some(_) => {}
                }
                let payload = reader.stream_position()?;
                let end = payload
                    .checked_add(stride as u64)
                    .ok_or_else(|| Error::new(ErrorKind::InvalidData, "file offset overflow"))?;
                if end > file_len {
                    return Err(Error::new(ErrorKind::UnexpectedEof, "truncated PPM frame"));
                }
                offsets.push(payload);
                reader.seek(SeekFrom::Start(end))?;
            }
            let Some((w, h)) = dims else {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "expected at least one PPM frame",
                ));
            };
            let file = reader.into_inner();
            return Ok((
                w,
                h,
                Self::File {
                    #[cfg(unix)]
                    file,
                    #[cfg(not(unix))]
                    file: Mutex::new(file),
                    meta,
                    frame_stride: stride,
                    offsets,
                },
            ));
        }
        read_ppm_stream(BufReader::new(file))
    }

    pub fn frame_count(&self) -> usize {
        match self {
            Self::File { offsets, .. } => offsets.len(),
            Self::Memory { data, frame_stride } => data.len() / *frame_stride,
        }
    }

    pub fn select_frames(&mut self, kept: &[usize]) {
        if kept.len() == self.frame_count() && kept.iter().enumerate().all(|(i, &k)| i == k) {
            return;
        }
        match self {
            Self::File { offsets, .. } => {
                *offsets = kept.iter().map(|&i| offsets[i]).collect();
            }
            Self::Memory { data, frame_stride } => {
                let stride = *frame_stride;
                for (dst_idx, &src_idx) in kept.iter().enumerate() {
                    if dst_idx != src_idx {
                        let src = src_idx * stride;
                        data.copy_within(src..src + stride, dst_idx * stride);
                    }
                }
                data.truncate(kept.len() * stride);
            }
        }
    }

    pub fn clip(&self) -> Clip<'_> {
        let len = match self {
            Self::File {
                frame_stride,
                offsets,
                ..
            } => offsets.len() * frame_stride,
            Self::Memory { data, .. } => data.len(),
        };
        Clip {
            source: self,
            start: 0,
            len,
        }
    }

    // The passes would disagree if the file was edited between them.
    pub fn check_unchanged(&self) -> Result<()> {
        if let Self::File {
            file, meta: old, ..
        } = self
        {
            #[cfg(unix)]
            let new = file.metadata()?;
            #[cfg(not(unix))]
            let new = file.lock().unwrap().metadata()?;
            // Not every platform and file system has modification times.
            if new.len() != old.len() || new.modified().ok() != old.modified().ok() {
                return Err(changed());
            }
        }
        Ok(())
    }
}

pub fn changed() -> Error {
    Error::other("input changed while encoding")
}

// A part of the input, used like a slice whose reads can fail.
#[derive(Clone, Copy)]
pub struct Clip<'a> {
    source: &'a Source,
    start: usize,
    len: usize,
}

impl<'a> Clip<'a> {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn slice(&self, range: Range<usize>) -> Self {
        Self {
            source: self.source,
            start: self.start + range.start,
            len: range.len(),
        }
    }

    pub fn read(&self, pos: usize, buf: &mut [u8]) -> Result<()> {
        let pos = self.start + pos;
        match self.source {
            Source::File {
                file,
                frame_stride,
                offsets,
                ..
            } => {
                #[cfg(not(unix))]
                let mut file = file.lock().unwrap();
                let stride = *frame_stride;
                let mut abs_pos = pos;
                let mut dst = buf;
                while !dst.is_empty() {
                    let frame_idx = abs_pos / stride;
                    let in_frame = abs_pos % stride;
                    let chunk = dst.len().min(stride - in_frame);
                    let file_offset = offsets[frame_idx] + in_frame as u64;
                    #[cfg(unix)]
                    let res = file.read_exact_at(&mut dst[..chunk], file_offset);
                    #[cfg(not(unix))]
                    let res = {
                        file.seek(SeekFrom::Start(file_offset))?;
                        file.read_exact(&mut dst[..chunk])
                    };
                    res.map_err(|e| match e.kind() {
                        ErrorKind::UnexpectedEof => changed(),
                        _ => e,
                    })?;
                    abs_pos += chunk;
                    dst = &mut dst[chunk..];
                }
                Ok(())
            }
            Source::Memory { data, .. } => {
                buf.copy_from_slice(&data[pos..pos + buf.len()]);
                Ok(())
            }
        }
    }
}

// Buffers small reads at increasing positions.
pub struct Window<'a> {
    clip: Clip<'a>,
    start: usize,
    buf: Vec<u8>,
}

impl<'a> Window<'a> {
    // Whole pixels, and small enough to stay in the CPU cache.
    pub const SIZE: usize = 3 << 14;

    pub fn new(clip: Clip<'a>) -> Self {
        Self {
            clip,
            start: 0,
            buf: Vec::new(),
        }
    }

    // Up to `len` bytes, fewer at the end of the clip.
    pub fn at(&mut self, pos: usize, len: usize) -> Result<&[u8]> {
        let len = len.min(self.clip.len - pos);
        if pos + len > self.start + self.buf.len() {
            self.start = pos;
            self.buf.resize(Self::SIZE.min(self.clip.len - pos), 0);
            self.clip.read(pos, &mut self.buf)?;
        }
        Ok(&self.buf[pos - self.start..][..len])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parses_ppm_with_comments_and_whitespace_pixel_values() {
        // First pixel of frame 0 starts with '\n' (10) and ' ' (32) to verify
        // only a single whitespace byte is consumed after maxval 255.
        let mut ppm = Vec::new();
        ppm.extend_from_slice(b"P6\n# a comment\n2 1\n255\n");
        ppm.extend_from_slice(&[b'\n', b' ', 0, 255, 128, 64]);
        ppm.extend_from_slice(b"P6 2\t1 255 ");
        ppm.extend_from_slice(&[1, 2, 3, 4, 5, 6]);
        let (w, h, src) = read_ppm_stream(Cursor::new(&ppm)).unwrap();
        assert_eq!((w, h), (2, 1));
        assert_eq!(src.frame_count(), 2);
        let mut buf = vec![0; 12];
        src.clip().read(0, &mut buf).unwrap();
        assert_eq!(buf, vec![b'\n', b' ', 0, 255, 128, 64, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn rejects_bad_ppm_streams() {
        for bad in [
            &b""[..],
            b"P5\n1 1\n255\n\x00",
            b"P6\n1 1\n65535\n\x00\x00\x00",
            b"P6\n1 1\n255\n\x00\x00",
            b"P6\n1 1\n255\n\x00\x00\x00P6\n2 1\n255\n\x00\x00\x00\x00\x00\x00",
            b"P6\n0 1\n255\n",
        ] {
            assert!(read_ppm_stream(Cursor::new(bad)).is_err());
        }
    }

    #[test]
    fn select_frames_and_mapped_file_reads_match_memory() {
        let mut ppm = Vec::new();
        let frames = [
            [1u8, 2, 3, 4, 5, 6],
            [10, 20, 30, 40, 50, 60],
            [11, 22, 33, 44, 55, 66],
            [70, 80, 90, 100, 110, 120],
        ];
        for f in frames {
            ppm.extend_from_slice(b"P6\n2 1\n255\n");
            ppm.extend_from_slice(&f);
        }
        let path = std::env::temp_dir().join(format!("supergif-clip-{}.ppm", std::process::id()));
        std::fs::write(&path, &ppm).unwrap();
        let (w, h, mut file_src) = Source::open_ppm(path.to_str().unwrap()).unwrap();
        assert_eq!((w, h), (2, 1));
        assert!(matches!(file_src, Source::File { .. }));
        let (_, _, mut mem_src) = read_ppm_stream(Cursor::new(&ppm)).unwrap();
        file_src.select_frames(&[0, 2, 3]);
        mem_src.select_frames(&[0, 2, 3]);
        // Read across frame boundaries.
        let mut a = vec![0; 18];
        let mut b = vec![0; 18];
        file_src.clip().read(0, &mut a).unwrap();
        mem_src.clip().read(0, &mut b).unwrap();
        assert_eq!(a, b);
        assert_eq!(a, [frames[0], frames[2], frames[3]].concat());
        let mut sub_a = vec![0; 8];
        let mut sub_b = vec![0; 8];
        file_src.clip().slice(3..15).read(1, &mut sub_a).unwrap();
        mem_src.clip().slice(3..15).read(1, &mut sub_b).unwrap();
        assert_eq!(sub_a, sub_b);
        std::fs::remove_file(path).unwrap();
    }
}
