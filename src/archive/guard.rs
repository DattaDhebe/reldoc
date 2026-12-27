//! Limit classic ZIP inputs before the ZIP decoder allocates its index.
//! Check local filenames too, since a second decoder (bundletool) may open
//! the same file using local records instead of the central directory.
use anyhow::{Context, Result, ensure};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
};

pub(super) const MAX_ARCHIVE: u64 = 1 << 30;
pub(super) const MAX_DECODED: u64 = 2 << 30;
const MAX_INDEX: usize = 32 << 20;
const MAX_ENTRIES: usize = 32_768;
const INVALID: &str = "invalid ZIP directory or unsupported ZIP64/multipart archive";

// Callers first check fixed-size record lengths.
fn short(bytes: &[u8], at: usize) -> usize {
    u16::from_le_bytes([bytes[at], bytes[at + 1]]) as usize
}

fn long(bytes: &[u8], at: usize) -> u64 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as u64
}

pub(super) fn validate_path(path: &str) -> Result<()> {
    ensure!(
        (1..=1024).contains(&path.len())
            && !path.contains(['\\', ':'])
            && !path.chars().any(|c| c.is_control()
                || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
            && path
                .strip_suffix('/')
                .unwrap_or(path)
                .split('/')
                .all(|part| !matches!(part, "" | "." | "..")),
        "unsafe or oversized archive path"
    );
    Ok(())
}

pub(super) fn check(file: &mut File, size: u64, poll: &impl Fn() -> Result<()>) -> Result<usize> {
    ensure!(
        (22..=MAX_ARCHIVE).contains(&size),
        "invalid archive size or archive exceeds 1 GiB"
    );
    let mut tail = vec![0; size.min(65_535 + 22) as usize];
    file.seek(SeekFrom::End(-(tail.len() as i64)))?;
    file.read_exact(&mut tail)?;
    let pos = tail
        .windows(4)
        .rposition(|sig| sig == b"PK\x05\x06")
        .context(INVALID)?;
    ensure!(
        pos < 20 || tail[pos - 20..pos - 16] != *b"PK\x06\x07",
        INVALID
    );
    let end = &tail[pos..];
    ensure!(end.len() >= 22 && end.len() == 22 + short(end, 20), INVALID);
    let count = short(end, 10);
    let len = long(end, 12) as usize;
    let start = long(end, 16);
    ensure!(
        long(end, 4) == 0
            && short(end, 8) == count
            && start + len as u64 == size - end.len() as u64,
        INVALID
    );
    ensure!(
        (1..=MAX_ENTRIES).contains(&count) && len <= MAX_INDEX,
        "archive entry or index limit exceeded"
    );
    let mut index = vec![0; len];
    file.seek(SeekFrom::Start(start))?;
    file.read_exact(&mut index)?;
    let mut central = index.as_slice();
    let mut records = Vec::with_capacity(count);
    let mut total = 0;
    for _ in 0..count {
        poll()?;
        ensure!(
            central.len() >= 46 && central.starts_with(b"PK\x01\x02") && short(central, 34) == 0,
            INVALID
        );
        ensure!(
            short(central, 8) & 1 == 0 && matches!(short(central, 10), 0 | 8),
            "encrypted or unsupported ZIP compression"
        );
        let path_end = 46 + short(central, 28);
        let path = central.get(46..path_end).context(INVALID)?;
        validate_path(std::str::from_utf8(path).context("archive entry names must be UTF-8")?)?;
        // Disallow alternate names or offsets overriding the records checked
        // here. Android ZIP filenames use UTF-8 even without the UTF-8 flag.
        let mut extra = central
            .get(path_end..path_end + short(central, 30))
            .context(INVALID)?;
        while !extra.is_empty() {
            ensure!(
                extra.len() >= 4 && !matches!(short(extra, 0), 0x0001 | 0x7075 | 0x9901),
                INVALID
            );
            extra = extra.get(4 + short(extra, 2)..).context(INVALID)?;
        }
        let local_offset = long(central, 42);
        let compressed = long(central, 20);
        total += long(central, 24);
        ensure!(total <= MAX_DECODED, "decompressed archive exceeds 2 GiB");
        ensure!(local_offset + 30 + compressed <= start, INVALID);
        records.push((local_offset, compressed, path, short(central, 10)));
        central = central
            .get(path_end + short(central, 30) + short(central, 32)..)
            .context(INVALID)?;
    }
    ensure!(central.is_empty(), INVALID);
    records.sort_unstable_by_key(|r| r.0);
    let mut last = 0;
    let mut buf = [0u8; 30 + 1024];
    for (offset, compressed, path, method) in records {
        poll()?;
        ensure!(offset >= last, "overlapping ZIP records");
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut buf[..30 + path.len()])?;
        ensure!(
            buf.starts_with(b"PK\x03\x04")
                && short(&buf, 26) == path.len()
                && &buf[30..30 + path.len()] == path
                && short(&buf, 6) & 1 == 0
                && short(&buf, 8) == method,
            "inconsistent ZIP headers"
        );
        last = offset + 30 + path.len() as u64 + short(&buf, 28) as u64 + compressed;
    }
    ensure!(last <= start, INVALID);
    file.rewind()?;
    Ok(count)
}
