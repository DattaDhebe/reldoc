//! Produce a small, original binary XML manifest for offline examples.
//! The archives containing this fixture are explicitly simulated and unsigned.
use super::manifest::ANDROID;

const NONE: u32 = u32::MAX;
const NS: u32 = 7;

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn chunk(tag: u16, header: u16, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(tag.to_le_bytes());
    out.extend(header.to_le_bytes());
    out.extend(((data.len() + 8) as u32).to_le_bytes());
    out.extend(data);
    out
}

fn strings(values: &[&str]) -> Vec<u8> {
    let count = values.len() as u32;
    let mut indices = words(&[count, 0, 0, 28 + count * 4, 0]);
    let mut text = Vec::new();
    for value in values {
        indices.extend((text.len() as u32).to_le_bytes());
        let units = value.encode_utf16();
        text.extend((units.clone().count() as u16).to_le_bytes());
        for code in units.chain([0]) {
            text.extend(code.to_le_bytes());
        }
    }
    text.resize(text.len().next_multiple_of(4), 0);
    indices.extend(text);
    chunk(1, 28, &indices)
}

fn start(name: u32, attrs: &[[u32; 5]]) -> Vec<u8> {
    let mut data = words(&[1, NONE, NONE, name, 20 | (20 << 16), attrs.len() as u32, 0]);
    for attr in attrs {
        data.extend(words(attr));
    }
    chunk(0x102, 16, &data)
}

fn end(name: u32) -> Vec<u8> {
    chunk(0x103, 16, &words(&[1, NONE, NONE, name]))
}

fn string(ns: u32, name: u32, value: u32) -> [u32; 5] {
    [ns, name, value, (3 << 24) | 8, value]
}
fn int(name: u32, value: u32) -> [u32; 5] {
    [NS, name, NONE, (0x10 << 24) | 8, value]
}

pub fn demo_manifest(package: &str, version: u32, min_sdk: u32) -> Vec<u8> {
    let mut content = strings(&[
        "versionCode",
        "versionName",
        "minSdkVersion",
        "targetSdkVersion",
        "name",
        "value",
        "android",
        ANDROID,
        "manifest",
        "package",
        package,
        &format!("{version}.0"),
        "uses-sdk",
        "application",
        "meta-data",
        "io.reldoc.variant",
        "release",
    ]);
    content.extend(chunk(
        0x180,
        8,
        &words(&[
            0x0101021b, 0x0101021c, 0x0101020c, 0x01010270, 0x01010003, 0x01010024,
        ]),
    ));
    content.extend(chunk(0x100, 16, &words(&[1, NONE, 6, NS])));
    content.extend(start(
        8,
        &[int(0, version), string(NS, 1, 11), string(NONE, 9, 10)],
    ));
    content.extend(start(12, &[int(2, min_sdk), int(3, 35)]));
    content.extend(end(12));
    content.extend(start(13, &[]));
    content.extend(start(14, &[string(NS, 4, 15), string(NS, 5, 16)]));
    content.extend(end(14));
    content.extend(end(13));
    content.extend(end(8));
    content.extend(chunk(0x101, 16, &words(&[1, NONE, 6, NS])));
    chunk(3, 8, &content)
}

#[cfg(test)]
pub(super) fn split_manifest(split: &str, config_for: &str) -> Vec<u8> {
    let mut body = strings(&[
        "manifest",
        "package",
        "org.example.app",
        "split",
        split,
        "configForSplit",
        config_for,
        "requiredSplitTypes",
        "base__abi",
    ]);
    body.extend(start(
        0,
        &[
            string(NONE, 1, 2),
            string(NONE, 3, 4),
            string(NONE, 5, 6),
            string(NONE, 7, 8),
        ],
    ));
    body.extend(end(0));
    chunk(3, 8, &body)
}
