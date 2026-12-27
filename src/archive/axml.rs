//! Decoder for the chunked binary AndroidManifest.xml used in APKs.
//! Layout: AOSP frameworks/base/libs/androidfw/include/androidfw/ResourceTypes.h.

use super::manifest::{Attributes, Manifest};
use anyhow::{Context, Result, bail, ensure};

const NO_INDEX: u32 = u32::MAX;
const TRUNCATED: &str = "truncated Android binary XML";

fn word(buf: &[u8], pos: usize) -> Result<u16> {
    let bytes = buf.get(pos..pos + 2).context(TRUNCATED)?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn dword(buf: &[u8], pos: usize) -> Result<u32> {
    let bytes = buf.get(pos..pos + 4).context(TRUNCATED)?;
    Ok(u32::from_le_bytes(bytes.try_into()?))
}

fn length8(buf: &[u8], pos: &mut usize) -> Result<usize> {
    let high = *buf.get(*pos).context(TRUNCATED)?;
    *pos += 1;
    if high < 128 {
        Ok(high as usize)
    } else {
        *pos += 1;
        Ok(((high as usize & 127) << 8) | *buf.get(*pos - 1).context(TRUNCATED)? as usize)
    }
}

fn decode_string(buf: &[u8], utf8: bool) -> Result<String> {
    if utf8 {
        let mut pos = 0;
        let units = length8(buf, &mut pos)?;
        let len = length8(buf, &mut pos)?;
        ensure!(buf.get(pos + len) == Some(&0), TRUNCATED);
        let value =
            std::str::from_utf8(&buf[pos..pos + len]).context("invalid UTF-8 in manifest")?;
        ensure!(
            value.encode_utf16().count() == units,
            "invalid manifest string length"
        );
        Ok(value.to_owned())
    } else {
        let first = word(buf, 0)? as usize;
        let (length, pos) = if first & 0x8000 != 0 {
            (((first & 0x7fff) << 16) | word(buf, 2)? as usize, 4)
        } else {
            (first, 2)
        };
        ensure!(length <= buf.len() / 2, TRUNCATED);
        let end = pos + length * 2;
        ensure!(word(buf, end)? == 0, "unterminated UTF-16 manifest string");
        let units = buf[pos..end]
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes);
        char::decode_utf16(units)
            .collect::<Result<String, _>>()
            .context("invalid UTF-16 in manifest")
    }
}

fn string_pool(chunk: &[u8], header: usize) -> Result<Vec<String>> {
    ensure!(header >= 28, TRUNCATED);
    let count = dword(chunk, 8)? as usize;
    let styles = dword(chunk, 12)? as usize;
    let utf8 = dword(chunk, 16)? & 0x100 != 0;
    let start = dword(chunk, 20)? as usize;
    ensure!(
        count <= 65_536 && styles <= 65_536,
        "manifest string table limit exceeded"
    );
    ensure!(
        (header + 4 * (count + styles)..=chunk.len()).contains(&start),
        TRUNCATED
    );
    let data = &chunk[start..];
    let mut pool = Vec::with_capacity(count);
    // Multiple offsets are allowed to refer to the same bytes. Bound decoded
    // size independently of the encoded size, including such aliases.
    let mut total = 0;
    for index in 0..count {
        let offset = dword(chunk, header + 4 * index)? as usize;
        let s = decode_string(data.get(offset..).context(TRUNCATED)?, utf8)?;
        total += s.len();
        ensure!(
            total <= 4 * 1024 * 1024,
            "manifest string data limit exceeded"
        );
        pool.push(s);
    }
    Ok(pool)
}

fn string(pool: &[String], index: u32) -> Result<&str> {
    pool.get(index as usize)
        .map(String::as_str)
        .context("invalid manifest string index")
}

fn namespace(pool: &[String], index: u32) -> Result<&str> {
    if index == NO_INDEX {
        Ok("")
    } else {
        string(pool, index)
    }
}

fn attributes(pool: &[String], ext: &[u8]) -> Result<Attributes> {
    let offset = word(ext, 8)? as usize;
    let width = word(ext, 10)? as usize;
    let count = word(ext, 12)? as usize;
    ensure!(
        offset >= 20 && width >= 20 && count <= 512,
        "invalid manifest attribute layout or count"
    );
    let bytes = ext.get(offset..offset + count * width).context(TRUNCATED)?;
    let mut attributes = Attributes::default();
    for attr in bytes.chunks_exact(width) {
        let ns = namespace(pool, dword(attr, 0)?)?;
        let name = string(pool, dword(attr, 4)?)?;
        let raw = dword(attr, 8)?;
        ensure!(word(attr, 12)? == 8, "invalid manifest attribute type");
        let payload = dword(attr, 16)?;
        let number;
        let value = match attr[15] {
            3 => string(pool, payload)?,
            0x10 | 0x11 => {
                number = payload.to_string();
                &number
            }
            0x12 if payload == 0 => "false",
            0x12 => "true",
            _ if raw != NO_INDEX => string(pool, raw)?,
            _ => {
                number = format!("@0x{payload:08x}");
                &number
            }
        };
        attributes.add(ns, name, value)?;
    }
    Ok(attributes)
}

pub(super) fn parse(data: &[u8]) -> Result<Manifest> {
    ensure!(
        word(data, 0)? == 3 && word(data, 2)? == 8 && dword(data, 4)? as usize == data.len(),
        "APK requires a compiled Android binary XML manifest"
    );
    let mut remaining = &data[8..];
    let mut pool = None;
    let mut stack = Vec::new();
    let mut manifest = Manifest::default();
    let mut has_root = false;
    while !remaining.is_empty() {
        let tag = word(remaining, 0)?;
        let header = word(remaining, 2)? as usize;
        let length = dword(remaining, 4)? as usize;
        ensure!(
            (8..=length).contains(&header) && length <= remaining.len(),
            TRUNCATED
        );
        let chunk = &remaining[..length];
        remaining = &remaining[length..];
        let ext = &chunk[header..];
        match tag {
            1 => {
                ensure!(pool.is_none(), "duplicate manifest string table");
                pool = Some(string_pool(chunk, header)?);
            }
            0x102 => {
                ensure!(
                    header >= 16 && stack.len() < 64,
                    "invalid manifest node depth or header"
                );
                ensure!(!has_root || !stack.is_empty(), "multiple manifest roots");
                let pool = pool.as_ref().context("missing string pool")?;
                let ns = dword(ext, 0)?;
                let name = dword(ext, 4)?;
                manifest.element(
                    stack.len(),
                    namespace(pool, ns)?,
                    string(pool, name)?,
                    attributes(pool, ext)?,
                )?;
                stack.push((ns, name));
                has_root = true;
            }
            0x103 => {
                ensure!(
                    header >= 16 && stack.pop() == Some((dword(ext, 0)?, dword(ext, 4)?)),
                    "unbalanced manifest XML"
                );
            }
            0x100 | 0x101 | 0x104 => ensure!(header >= 16 && ext.len() >= 8, TRUNCATED),
            0x180 => ensure!(ext.len().is_multiple_of(4), "invalid manifest resource map"),
            _ => bail!("unknown manifest chunk type"),
        }
    }
    ensure!(has_root && stack.is_empty(), "incomplete manifest XML");
    Ok(manifest)
}
