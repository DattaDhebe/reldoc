//! Bounded, read-only APK/AAB inspection. No app classes or resources are run
//! or extracted. Split readers are used only on bundletool's selected output.

mod axml;
mod demo;
mod guard;
mod manifest;
mod proto;

pub use demo::demo_manifest;

use anyhow::{Context, Result, ensure};
use manifest::Manifest;
use schemars::JsonSchema;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{BufReader, Read, Seek},
    path::Path,
};
use zip::ZipArchive;

const MANIFEST: &str = "AndroidManifest.xml";
const MODULE_MANIFEST: &str = "/manifest/AndroidManifest.xml";
const MAX_MANIFEST: u64 = 1024 * 1024;
const MAX_MODULES: usize = 128;
const CATEGORIES: [&str; 5] = ["native", "dex", "resources", "assets", "other"];

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct Identity {
    pub package: String,
    pub version_code: u64,
    pub version_name: Option<String>,
    pub min_sdk: u32,
    pub target_sdk: u32,
    pub modules: Vec<String>,
    /// Subset of modules whose initial delivery cannot be established.
    pub unknown_modules: Vec<String>,
    pub abis: Vec<String>,
    pub kind: String,
    pub variant: Option<String>,
    pub simulated: bool,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug)]
pub struct Artifact {
    pub identity: Identity,
    pub entries: BTreeMap<String, Entry>,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub compressed: u64,
    pub uncompressed: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct Sizes {
    /// Exact ZIP length difference including headers, alignment and signatures.
    pub archive_delta: i64,
    pub categories: Vec<Category>,
    /// Nonzero entry size deltas, ordered by absolute compressed change.
    pub entries: Vec<Delta>,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct Category {
    pub category: String,
    pub compressed_delta: i64,
    pub uncompressed_delta: i64,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct Delta {
    pub path: String,
    pub category: String,
    pub compressed_delta: i64,
    pub uncompressed_delta: i64,
}

/// Return the ABI only for files directly in the Android native layout.
fn native(path: &str) -> Option<&str> {
    let (abi, name) = path.strip_prefix("lib/")?.split_once('/')?;
    (!abi.is_empty() && !name.contains('/') && name.ends_with(".so")).then_some(abi)
}

fn category(path: &str, bundle: bool) -> usize {
    let path = if bundle {
        path.split_once('/').map_or("", |(_, p)| p)
    } else {
        path
    };
    if native(path).is_some() {
        0
    } else if path.ends_with(".dex") && (path.starts_with("dex/") || !path.contains('/')) {
        1
    } else if path.starts_with("res/") || matches!(path, "resources.arsc" | "resources.pb") {
        2
    } else if path.starts_with("assets/") {
        3
    } else {
        4
    }
}

pub fn changes(old: &Artifact, new: &Artifact) -> Sizes {
    let mut categories: Vec<_> = CATEGORIES
        .into_iter()
        .map(|name| Category {
            category: name.to_owned(),
            compressed_delta: 0,
            uncompressed_delta: 0,
        })
        .collect();
    let paths: BTreeSet<_> = old.entries.keys().chain(new.entries.keys()).collect();
    let mut entries = Vec::new();
    for path in paths {
        let before = old.entries.get(path);
        let after = new.entries.get(path);
        let compressed_delta =
            after.map_or(0, |v| v.compressed as i64) - before.map_or(0, |v| v.compressed as i64);
        let uncompressed_delta = after.map_or(0, |v| v.uncompressed as i64)
            - before.map_or(0, |v| v.uncompressed as i64);
        if compressed_delta == 0 && uncompressed_delta == 0 {
            continue;
        }
        let group = &mut categories[category(path, old.identity.kind == "aab")];
        group.compressed_delta += compressed_delta;
        group.uncompressed_delta += uncompressed_delta;
        entries.push(Delta {
            path: path.clone(),
            category: group.category.clone(),
            compressed_delta,
            uncompressed_delta,
        });
    }
    // Stable sorting preserves the deterministic lexical tie-break from paths.
    entries
        .sort_by_key(|d| std::cmp::Reverse((d.compressed_delta.abs(), d.uncompressed_delta.abs())));
    Sizes {
        archive_delta: new.identity.bytes as i64 - old.identity.bytes as i64,
        categories,
        entries,
    }
}

/// Stream exactly the advertised size, reading one more byte to detect
/// underreported deflate output and trigger the decoder's CRC check.
fn hash(
    mut input: impl Read,
    expected: u64,
    capture: bool,
    check: &impl Fn() -> Result<()>,
) -> Result<(String, Vec<u8>)> {
    let mut state = Sha256::new();
    let mut bytes = Vec::new();
    let mut remaining = expected;
    let mut buf = [0; 65_536];
    loop {
        check()?;
        let size = remaining.min(65_535) as usize + 1;
        let n = input
            .read(&mut buf[..size])
            .context("cannot read or validate ZIP data")?;
        ensure!(n as u64 <= remaining, "ZIP output exceeds declared size");
        if n == 0 {
            break;
        }
        remaining -= n as u64;
        state.update(&buf[..n]);
        if capture {
            bytes.extend_from_slice(&buf[..n]);
        }
    }
    ensure!(remaining == 0, "truncated ZIP data");
    Ok((format!("{:x}", state.finalize()), bytes))
}

fn valid_module(name: &str) -> bool {
    (1..=128).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        && !matches!(name, "." | "..")
}

struct CheckedZip {
    files: ZipArchive<BufReader<File>>,
    bytes: u64,
    sha256: String,
}

fn open_archive(path: &Path, check: &impl Fn() -> Result<()>) -> Result<CheckedZip> {
    // Avoid opening named pipes and other devices, even for CLI inputs.
    ensure!(path.is_file(), "expected a readable Android artifact file");
    let mut file = File::open(path).context("cannot open Android artifact")?;
    let metadata = file.metadata()?;
    ensure!(
        metadata.is_file(),
        "expected a regular Android artifact file"
    );
    let bytes = metadata.len();
    let count = guard::check(&mut file, bytes, check)?;
    let (sha256, _) = hash(&mut file, bytes, false, check)?;
    file.rewind()?;
    let files = ZipArchive::new(BufReader::new(file)).context("invalid ZIP archive")?;
    ensure!(files.len() == count, "duplicate or missing ZIP entry");
    Ok(CheckedZip {
        files,
        bytes,
        sha256,
    })
}

/// Hash the JNI libraries in one Gradle-resolved Android library. The caller
/// supplies the original AAR digest and a shared byte budget across AARs.
pub fn aar_libraries(
    path: &Path,
    expected_sha256: &str,
    remaining: &mut u64,
) -> Result<BTreeMap<String, String>> {
    let CheckedZip {
        mut files,
        bytes,
        sha256,
    } = open_archive(path, &|| Ok(()))?;
    ensure!(
        sha256.eq_ignore_ascii_case(expected_sha256),
        "AAR digest differs from the Gradle report"
    );
    *remaining = remaining
        .checked_sub(bytes)
        .context("AAR input byte limit exceeded")?;
    let mut libraries = BTreeMap::new();
    for i in 0..files.len() {
        let mut entry = files.by_index(i).context("invalid AAR entry")?;
        ensure!(!entry.is_symlink(), "AAR symbolic links are unsupported");
        let name = std::str::from_utf8(entry.name_raw())?;
        guard::validate_path(name)?;
        let Some(local) = name.strip_prefix("jni/") else {
            continue;
        };
        let path = format!("lib/{local}");
        if native(&path).is_none() {
            continue;
        }
        let size = entry.size();
        *remaining = remaining
            .checked_sub(size)
            .context("AAR expanded byte limit exceeded")?;
        let (digest, _) = hash(&mut entry, size, false, &|| Ok(()))?;
        ensure!(
            libraries.insert(path, digest).is_none(),
            "duplicate JNI entry in AAR"
        );
    }
    Ok(libraries)
}

fn read_internal(
    path: &Path,
    split: bool,
    check: impl Fn() -> Result<()>,
) -> Result<(Artifact, String)> {
    check()?;
    let kind = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    ensure!(
        matches!(kind.as_str(), "apk" | "aab"),
        "expected a standalone .apk or Android .aab"
    );
    let bundle = kind == "aab";
    ensure!(!split || !bundle, "expected an extracted .apk split");
    let CheckedZip {
        files: mut archive,
        bytes,
        sha256,
    } = open_archive(path, &check)?;
    let mut entries = BTreeMap::new();
    let mut manifests: BTreeMap<String, Manifest> = BTreeMap::new();
    let mut variant = None;
    let mut decoded = 0;
    let mut native_modules = BTreeSet::new();
    let mut abis = BTreeSet::new();
    for index in 0..archive.len() {
        check()?;
        let mut file = archive
            .by_index(index)
            .context("invalid or encrypted ZIP entry")?;
        let path = std::str::from_utf8(file.name_raw())
            .context("invalid UTF-8 ZIP name")?
            .to_owned();
        guard::validate_path(&path)?;
        ensure!(!file.is_symlink(), "ZIP symbolic links are unsupported");
        let uncompressed = file.size();
        let compressed = file.compressed_size();
        ensure!(
            uncompressed <= guard::MAX_DECODED - decoded && compressed <= bytes,
            "ZIP size limit exceeded"
        );
        decoded += uncompressed;
        if file.is_dir() {
            ensure!(uncompressed == 0, "directory contains unexpected ZIP data");
            hash(&mut file, 0, false, &check)?;
            continue;
        }
        let module_manifest = path
            .strip_suffix(MODULE_MANIFEST)
            .filter(|s| !s.contains('/'));
        ensure!(
            if bundle {
                path != MANIFEST
            } else {
                module_manifest != Some("base")
            },
            "artifact extension and manifest layout disagree"
        );
        let module = if bundle {
            module_manifest
        } else {
            (path == MANIFEST).then_some("base")
        };
        let variant_file =
            path == "reldoc-variant.txt" || (bundle && path == "base/root/reldoc-variant.txt");
        if let Some(name) = module {
            ensure!(
                valid_module(name) && manifests.len() < MAX_MODULES && uncompressed <= MAX_MANIFEST,
                "invalid module or manifest size/count limit exceeded"
            );
        }
        if variant_file {
            ensure!(uncompressed <= 132, "oversized variant declaration");
        }
        let (digest, data) = hash(
            &mut file,
            uncompressed,
            module.is_some() || variant_file,
            &check,
        )?;
        if let Some(name) = module {
            let manifest = if bundle {
                proto::parse(&data)?
            } else {
                axml::parse(&data)?
            };
            ensure!(
                manifests.insert(name.to_owned(), manifest).is_none(),
                "duplicate module manifest"
            );
        } else if variant_file {
            let name = std::str::from_utf8(&data)?.trim();
            manifest::validate_variant(name)?;
            ensure!(
                variant.replace(name.to_owned()).is_none(),
                "duplicate variant file"
            );
        }
        let (module, local) = if bundle {
            path.split_once('/').unwrap_or(("", ""))
        } else {
            ("base", path.as_str())
        };
        if let Some(abi) = native(local) {
            ensure!(
                valid_module(abi) && uncompressed > 0,
                "invalid ABI or empty native library"
            );
            native_modules.insert(module.to_owned());
            abis.insert(abi.to_owned());
            ensure!(abis.len() <= 64, "native architecture limit exceeded");
        }
        ensure!(
            entries
                .insert(
                    path,
                    Entry {
                        compressed,
                        uncompressed,
                        sha256: digest
                    }
                )
                .is_none(),
            "duplicate ZIP path"
        );
    }
    ensure!(
        !bundle || entries.contains_key("BundleConfig.pb"),
        "missing AAB BundleConfig.pb"
    );
    ensure!(
        native_modules
            .iter()
            .all(|name| manifests.contains_key(name)),
        "native files lack a module manifest"
    );
    let base = manifests
        .get("base")
        .context("missing base Android manifest")?;
    ensure!(
        bundle || split || !base.requires_splits,
        "incomplete split APK input. Use a standalone APK or the original AAB"
    );
    ensure!(
        !bundle || base.split.is_none(),
        "unexpected split ID on base bundle module"
    );
    for (name, manifest) in &manifests {
        ensure!(
            manifest.package == base.package,
            "module application IDs do not match"
        );
        if bundle && name != "base" {
            ensure!(
                manifest.split.as_ref() == Some(name),
                "module name disagrees with its manifest split"
            );
        }
    }
    if let Some(value) = &base.variant {
        ensure!(
            variant.as_ref().is_none_or(|v| v == value),
            "conflicting build variants"
        );
        variant = Some(value.clone());
    }
    let split_module = base
        .config_for_split
        .as_deref()
        .or_else(|| base.split.as_deref().filter(|s| !s.starts_with("config.")))
        .unwrap_or("base");
    ensure!(valid_module(split_module), "invalid split module name");
    let simulated = entries.contains_key(if bundle {
        "base/assets/reldoc-simulated.txt"
    } else {
        "assets/reldoc-simulated.txt"
    });
    let identity = Identity {
        package: base.package.clone(),
        version_code: base.version_code,
        version_name: base.version_name.clone(),
        min_sdk: base.min_sdk,
        target_sdk: base.target_sdk,
        modules: manifests.keys().cloned().collect(),
        unknown_modules: manifests
            .iter()
            .filter(|(_, m)| m.unknown_delivery)
            .map(|(name, _)| name.clone())
            .collect(),
        abis: abis.into_iter().collect(),
        kind,
        variant,
        simulated,
        bytes,
        sha256,
    };
    Ok((Artifact { identity, entries }, split_module.to_owned()))
}

pub fn read(path: &Path) -> Result<Artifact> {
    read_cancellable(path, || Ok(()))
}

pub fn read_cancellable(path: &Path, check: impl Fn() -> Result<()>) -> Result<Artifact> {
    read_internal(path, false, check).map(|(artifact, _)| artifact)
}

/// Inspect a selected split without treating its presence as standalone
/// support. Config splits inherit their target module, defaulting to base.
pub fn split_entries(path: &Path) -> Result<(String, Vec<String>)> {
    split_entries_cancellable(path, || Ok(()))
}

pub fn split_entries_cancellable(
    path: &Path,
    check: impl Fn() -> Result<()>,
) -> Result<(String, Vec<String>)> {
    let (artifact, module) = read_internal(path, true, check)?;
    let files = artifact
        .entries
        .into_keys()
        .filter(|p| native(p).is_some())
        .collect();
    Ok((module, files))
}

#[cfg(test)]
mod tests;
