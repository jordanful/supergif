use std::{
    fs::{File, Metadata},
    io::{Error, ErrorKind, Read, Result, Seek, SeekFrom},
    ops::Range,
    sync::Mutex,
};

// Encoding takes several passes over the RGB24 input. A regular file stays on
// disk, so memory does not grow with the clip. A pipe can be read only once.
pub enum Source {
    // The two concurrent partitions share one handle.
    File(Mutex<File>, Metadata),
    Memory(Vec<u8>),
}
impl Source {
    pub fn open(path: &str) -> Result<Self> {
        let mut file = File::open(path)?;
        let meta = file.metadata()?;
        // On macOS /dev/stdin can start in the middle of a file.
        if meta.is_file() && file.stream_position()? == 0 {
            return Ok(Self::File(Mutex::new(file), meta));
        }
        let mut data = Vec::new();
        file.read_to_end(&mut data)?;
        Ok(Self::Memory(data))
    }
    pub fn clip(&self) -> Clip<'_> {
        let len = match self {
            Self::File(_, meta) => meta.len() as usize,
            Self::Memory(data) => data.len(),
        };
        Clip {
            source: self,
            start: 0,
            len,
        }
    }
    // The passes would disagree if the file was edited between them.
    pub fn check_unchanged(&self) -> Result<()> {
        if let Self::File(file, old) = self {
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
            Source::File(file, _) => {
                let mut file = file.lock().unwrap();
                file.seek(SeekFrom::Start(pos as u64))?;
                file.read_exact(buf).map_err(|e| match e.kind() {
                    ErrorKind::UnexpectedEof => changed(),
                    _ => e,
                })
            }
            Source::Memory(data) => {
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
