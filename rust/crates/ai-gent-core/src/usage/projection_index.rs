//! Operation-private disposable byte index. Values must be exact comparison
//! bytes: locator equality alone does not establish source-body equality.
//! Compiled for tests only; no persistent cache or source authority.
use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use tempfile::TempDir;
struct Budget {
    bytes: u64,
    limit: u64,
}
type Entry = (Vec<u8>, Vec<u8>);
const KEY: usize = 1 << 20;
const ENTRY: usize = 2 << 20;
const SCRATCH: u64 = 1 << 30;
fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid disposable index")
}
fn create(dir: &Path, n: usize) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .read(true)
        .create_new(true)
        .open(dir.join(n.to_string()))
}
fn write_record(f: &mut impl Write, e: &Entry, used: &mut Budget) -> io::Result<()> {
    let len = 8 + e.0.len() + e.1.len() + 32;
    if used.bytes.checked_add(len as u64).ok_or_else(bad)? > used.limit {
        return Err(bad());
    }
    used.bytes += len as u64;
    let mut bytes = Vec::with_capacity(len);
    bytes.extend_from_slice(&u32::try_from(e.0.len()).map_err(|_| bad())?.to_le_bytes());
    bytes.extend_from_slice(&u32::try_from(e.1.len()).map_err(|_| bad())?.to_le_bytes());
    bytes.extend_from_slice(&e.0);
    bytes.extend_from_slice(&e.1);
    let digest = Sha256::digest(&bytes);
    bytes.extend_from_slice(&digest);
    f.write_all(&bytes)
}
fn read_record(f: &mut impl Read) -> io::Result<Option<Entry>> {
    let mut h = [0; 8];
    if f.read(&mut h[..1])? == 0 {
        return Ok(None);
    }
    f.read_exact(&mut h[1..])?;
    let k = u32::from_le_bytes(h[..4].try_into().unwrap()) as usize;
    let v = u32::from_le_bytes(h[4..].try_into().unwrap()) as usize;
    if k > KEY || k.checked_add(v).ok_or_else(bad)? > ENTRY {
        return Err(bad());
    }
    let mut payload = vec![0; k + v];
    f.read_exact(&mut payload)?;
    let mut checksum = [0; 32];
    f.read_exact(&mut checksum)?;
    let mut hash = Sha256::new();
    hash.update(h);
    hash.update(&payload);
    if hash.finalize()[..] != checksum {
        return Err(bad());
    }
    let value = payload.split_off(k);
    Ok(Some((payload, value)))
}
fn emit(
    f: &mut File,
    previous: &mut Option<Entry>,
    next: Entry,
    used: &mut Budget,
) -> io::Result<()> {
    if let Some(p) = previous.as_ref() {
        if p.0 > next.0 {
            return Err(bad());
        }
        if p.0 == next.0 {
            return if p.1 == next.1 { Ok(()) } else { Err(bad()) };
        }
    }
    write_record(f, &next, used)?;
    *previous = Some(next);
    Ok(())
}
pub(super) struct Index {
    dir: TempDir,
    data: usize,
    count: u64,
}
/// Input is streamed, with at most 4096 entries / 32 MiB in a sort chunk.
/// Caller supplies a parent; a fresh private child owns every generated file.
pub(super) fn build(
    parent: &Path,
    input: impl IntoIterator<Item = Entry>,
    chunk_count: usize,
) -> io::Result<Index> {
    build_capped(parent, input, chunk_count, SCRATCH)
}
fn build_capped(
    parent: &Path,
    input: impl IntoIterator<Item = Entry>,
    chunk_count: usize,
    scratch_limit: u64,
) -> io::Result<Index> {
    if chunk_count == 0 || chunk_count > 4096 {
        return Err(bad());
    }
    let dir = tempfile::Builder::new()
        .prefix("projection-")
        .tempdir_in(parent)?;
    if !(48..=SCRATCH).contains(&scratch_limit) {
        return Err(bad());
    }
    let mut used = Budget {
        bytes: 48,
        limit: scratch_limit,
    };
    let mut runs = Vec::new();
    let mut next = 0;
    let mut chunk = Vec::new();
    let mut bytes = 0;
    let mut count = 0;
    for e in input {
        count += 1;
        if count > 1_048_576
            || e.0.len() > KEY
            || e.0.len().checked_add(e.1.len()).ok_or_else(bad)? > ENTRY
        {
            return Err(bad());
        }
        let size = e.0.len() + e.1.len() + 40;
        if !chunk.is_empty() && (chunk.len() == chunk_count || bytes + size > 32 << 20) {
            flush(dir.path(), &mut chunk, &mut runs, &mut next, &mut used)?;
            bytes = 0;
        }
        bytes += size;
        chunk.push(e);
    }
    if !chunk.is_empty() || runs.is_empty() {
        flush(dir.path(), &mut chunk, &mut runs, &mut next, &mut used)?;
    }
    let data = merge_runs(dir.path(), runs, &mut next, &mut used)?;
    let mut f = File::open(dir.path().join(data.to_string()))?;
    let mut table = create(dir.path(), usize::MAX)?;
    // Versioned fixed-size offset table, followed by exact SHA-256 checksum.
    table.write_all(b"AIDX0001")?;
    table.write_all(&0u64.to_le_bytes())?;
    let mut count = 0u64;
    loop {
        let offset = f.stream_position()?;
        if read_record(&mut f)?.is_none() {
            break;
        }
        if used.bytes + 8 > used.limit {
            return Err(bad());
        }
        used.bytes += 8;
        let bytes = offset.to_le_bytes();
        table.write_all(&bytes)?;

        count += 1;
    }
    table.seek(SeekFrom::Start(8))?;
    table.write_all(&count.to_le_bytes())?;
    table.seek(SeekFrom::Start(0))?;
    let mut checksum = Sha256::new();
    let mut buffer = [0; 8192];
    loop {
        let len = table.read(&mut buffer)?;
        if len == 0 {
            break;
        }
        checksum.update(&buffer[..len]);
    }
    table.write_all(&checksum.finalize())?;
    let index = Index { dir, data, count };
    measure(index.dir.path())?;
    index.verify()?;
    Ok(index)
}
fn merge_runs(
    dir: &Path,
    mut runs: Vec<usize>,
    next: &mut usize,
    used: &mut Budget,
) -> io::Result<usize> {
    // Two-way fan-in bounds simultaneously open streams to three files.
    while runs.len() > 1 {
        let mut outputs = Vec::new();
        for pair in runs.chunks(2) {
            if pair.len() == 1 {
                outputs.push(pair[0]);
                continue;
            }
            let mut left = File::open(dir.join(pair[0].to_string()))?;
            let mut right = File::open(dir.join(pair[1].to_string()))?;
            let mut out = create(dir, *next)?;
            outputs.push(*next);
            *next += 1;
            let mut left_entry = read_record(&mut left)?;
            let mut right_entry = read_record(&mut right)?;
            let mut prev = None;
            while left_entry.is_some() || right_entry.is_some() {
                let take_a = match (&left_entry, &right_entry) {
                    (Some(left), Some(right)) => left.0 <= right.0,
                    (Some(_), None) => true,
                    _ => false,
                };
                let entry = if take_a {
                    let entry = left_entry.take().unwrap();
                    left_entry = read_record(&mut left)?;
                    entry
                } else {
                    let entry = right_entry.take().unwrap();
                    right_entry = read_record(&mut right)?;
                    entry
                };
                emit(&mut out, &mut prev, entry, used)?;
            }
            drop(left);
            drop(right);
            drop(out);
            measure(dir)?;
            for number in pair {
                let path = dir.join(number.to_string());
                used.bytes -= path.metadata()?.len();
                std::fs::remove_file(path)?;
            }
        }
        runs = outputs;
    }
    Ok(runs[0])
}
// Reconcile reservations with measured regular-file lengths at spill boundaries.
fn measure(dir: &Path) -> io::Result<()> {
    let mut bytes = 0u64;
    let mut count = 0;
    for entry in std::fs::read_dir(dir)? {
        count += 1;
        let metadata = entry?.metadata()?;
        if count > 512 || !metadata.is_file() {
            return Err(bad());
        }
        bytes = bytes.checked_add(metadata.len()).ok_or_else(bad)?;
        if bytes > SCRATCH {
            return Err(bad());
        }
    }
    Ok(())
}
fn flush(
    dir: &Path,
    chunk: &mut Vec<Entry>,
    runs: &mut Vec<usize>,
    next: &mut usize,
    used: &mut Budget,
) -> io::Result<()> {
    if runs.len() >= 510 {
        return Err(bad());
    }
    chunk.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let mut f = create(dir, *next)?;
    let mut prev = None;
    for e in chunk.drain(..) {
        emit(&mut f, &mut prev, e, used)?;
    }
    measure(dir)?;
    runs.push(*next);
    *next += 1;
    Ok(())
}
impl Index {
    fn verify(&self) -> io::Result<()> {
        let mut table = File::open(self.dir.path().join(usize::MAX.to_string()))?;
        if table.metadata()?.len() != 16 + self.count * 8 + 32 {
            return Err(bad());
        }
        let mut header = [0; 8];
        table.read_exact(&mut header)?;
        if &header != b"AIDX0001" {
            return Err(bad());
        }
        let mut hash = Sha256::new();
        hash.update(header);
        let mut count = [0; 8];
        table.read_exact(&mut count)?;
        if u64::from_le_bytes(count) != self.count {
            return Err(bad());
        }
        hash.update(count);
        let mut data = File::open(self.dir.path().join(self.data.to_string()))?;
        let mut previous: Option<Vec<u8>> = None;
        for _ in 0..self.count {
            let mut bytes = [0; 8];
            table.read_exact(&mut bytes)?;
            hash.update(bytes);
            if u64::from_le_bytes(bytes) != data.stream_position()? {
                return Err(bad());
            }
            let e = read_record(&mut data)?.ok_or_else(bad)?;
            if previous.as_ref().is_some_and(|p| p >= &e.0) {
                return Err(bad());
            }
            previous = Some(e.0);
        }
        if read_record(&mut data)?.is_some() {
            return Err(bad());
        }
        let mut checksum = [0; 32];
        table.read_exact(&mut checksum)?;
        if hash.finalize()[..] != checksum {
            return Err(bad());
        }
        Ok(())
    }
    pub(super) fn lookup(&self, key: &[u8]) -> io::Result<Option<Vec<u8>>> {
        if key.len() > KEY {
            return Err(bad());
        }
        self.verify()?;
        let mut table = File::open(self.dir.path().join(usize::MAX.to_string()))?;
        let mut data = File::open(self.dir.path().join(self.data.to_string()))?;
        let (mut lo, mut hi) = (0, self.count);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            table.seek(SeekFrom::Start(16 + mid * 8))?;
            let mut bytes = [0; 8];
            table.read_exact(&mut bytes)?;
            data.seek(SeekFrom::Start(u64::from_le_bytes(bytes)))?;
            let (k, v) = read_record(&mut data)?.ok_or_else(bad)?;
            match k.as_slice().cmp(key) {
                std::cmp::Ordering::Equal => return Ok(Some(v)),
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
            }
        }
        Ok(None)
    }
}
#[cfg(test)]
#[path = "projection_index_tests.rs"]
mod tests;
