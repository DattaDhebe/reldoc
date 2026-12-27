use super::*;
use std::{cell::Cell, fs, io::Write, path::PathBuf};
use tempfile::{TempDir, tempdir};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

fn build(dir: &TempDir, name: &str, files: &[(&str, &[u8])]) -> Result<PathBuf> {
    let path = dir.path().join(name);
    let mut zip = ZipWriter::new(File::create(&path)?);
    for (file, bytes) in files {
        let compression = if file.starts_with("assets/") {
            CompressionMethod::Deflated
        } else {
            CompressionMethod::Stored
        };
        zip.start_file(
            *file,
            SimpleFileOptions::default().compression_method(compression),
        )?;
        zip.write_all(bytes)?;
    }
    zip.finish()?;
    Ok(path)
}

#[test]
fn binary_xml_and_distinct_size_categories() -> Result<()> {
    let dir = tempdir()?;
    let xml = demo_manifest("org.example.app", 13, 24);
    let old = read(&build(
        &dir,
        "a.apk",
        &[
            (MANIFEST, &xml),
            ("classes.dex", b"old"),
            ("assets/reldoc-simulated.txt", b"synthetic"),
        ],
    )?)?;
    assert_eq!(old.identity.package, "org.example.app");
    assert_eq!(old.identity.version_name.as_deref(), Some("13.0"));
    assert_eq!(old.identity.version_code, 13);
    assert_eq!(old.identity.min_sdk, 24);
    assert_eq!(old.identity.target_sdk, 35);
    assert_eq!(old.identity.variant.as_deref(), Some("release"));
    assert!(old.identity.simulated);
    assert!(old.identity.abis.is_empty());
    let assets = [7u8; 8192];
    let new = read(&build(
        &dir,
        "b.apk",
        &[
            (MANIFEST, &xml),
            ("lib/arm64-v8a/libx.so", b"native"),
            ("assets/試験/نسخة.dex", &assets),
            ("resources.arsc", b"table"),
            ("META-INF/CERT.RSA", b"test"),
        ],
    )?)?;
    assert_eq!(new.identity.abis, ["arm64-v8a"]);
    assert_eq!(
        new.entries["assets/試験/نسخة.dex"].sha256,
        format!("{:x}", Sha256::digest(assets))
    );
    let diff = changes(&old, &new);
    assert_eq!(
        diff.categories
            .iter()
            .map(|c| c.uncompressed_delta)
            .collect::<Vec<_>>(),
        [6, -3, 5, 8183, 4]
    );
    assert!(diff.categories[3].compressed_delta < diff.categories[3].uncompressed_delta);
    assert_eq!(diff.entries.len(), 6);
    assert_eq!(diff.entries[0].category, "assets");
    assert_eq!(
        diff.categories
            .iter()
            .map(|d| d.compressed_delta)
            .sum::<i64>(),
        diff.entries.iter().map(|d| d.compressed_delta).sum::<i64>()
    );
    assert!(changes(&old, &old).entries.is_empty());
    Ok(())
}

#[test]
fn protobuf_bundle_preserves_qualified_module_delivery() -> Result<()> {
    let dir = tempdir()?;
    let path = build(
        &dir,
        "v1.aab",
        &[
            ("BundleConfig.pb", b""),
            ("base/manifest/AndroidManifest.xml", &proto::example("", "")),
            (
                "chat/manifest/AndroidManifest.xml",
                &proto::example("chat", "install-time"),
            ),
            (
                "video/manifest/AndroidManifest.xml",
                &proto::example("video", "on-demand"),
            ),
            ("chat/lib/arm64-v8a/libchat.so", b"test"),
            ("base/root/reldoc-variant.txt", b"prodRelease"),
        ],
    )?;
    let app = read(&path)?;
    assert_eq!(app.identity.modules, ["base", "chat", "video"]);
    assert_eq!(app.identity.unknown_modules, ["video"]);
    assert_eq!(app.identity.abis, ["arm64-v8a"]);
    assert_eq!(app.identity.version_name.as_deref(), Some("نسخة ٢"));
    assert_eq!(app.identity.variant.as_deref(), Some("prodRelease"));
    assert_eq!(app.identity.min_sdk, 24);
    assert_eq!(app.identity.target_sdk, 35);
    assert_eq!(app.identity.version_code, 12);
    for mode in ["conditions", "fast-follow", "on-demand", "legacy-on-demand"] {
        assert!(proto::parse(&proto::example("optional", mode))?.unknown_delivery);
    }
    Ok(())
}

#[test]
fn selected_splits_never_pass_as_standalone() -> Result<()> {
    let dir = tempdir()?;
    for (split, config_for, expected) in [
        ("", "", "base"),
        ("config.arm64_v8a", "", "base"),
        ("audio", "", "audio"),
        ("audio.config.arm64_v8a", "audio", "audio"),
    ] {
        let path = build(
            &dir,
            "split.apk",
            &[
                (MANIFEST, &demo::split_manifest(split, config_for)),
                ("lib/arm64-v8a/libvoice.so", b"fixture"),
            ],
        )?;
        assert!(
            read(&path)
                .unwrap_err()
                .to_string()
                .contains("incomplete split")
        );
        let (module, libs) = split_entries(&path)?;
        assert_eq!(module, expected);
        assert_eq!(libs, ["lib/arm64-v8a/libvoice.so"]);
    }
    Ok(())
}

#[test]
fn split_metadata_and_variant_declarations() -> Result<()> {
    use manifest::{ANDROID, Attributes};
    let mut manifest = Manifest::default();
    let mut attrs = Attributes::default();
    attrs.add(ANDROID, "name", "com.android.vending.splits.required")?;
    attrs.add(ANDROID, "value", "true")?;
    manifest.element(2, "", "meta-data", attrs)?;
    assert!(manifest.requires_splits);
    let mut manifest = Manifest::default();
    let mut attrs = Attributes::default();
    attrs.add(ANDROID, "isSplitRequired", "true")?;
    manifest.element(1, "", "application", attrs)?;
    assert!(manifest.requires_splits);
    let dir = tempdir()?;
    let xml = demo_manifest("org.example.app", 1, 21);
    let mismatch = build(
        &dir,
        "conflict.apk",
        &[(MANIFEST, &xml), ("reldoc-variant.txt", b"debug")],
    )?;
    assert!(
        read(&mismatch)
            .unwrap_err()
            .to_string()
            .contains("conflicting build variants")
    );
    Ok(())
}

#[test]
fn reject_invalid_paths_size_overruns_and_corruption_read_only() -> Result<()> {
    let dir = tempdir()?;
    for path in [
        "../escape",
        "/abs",
        "C:/sys",
        "dir\\x",
        "a/./b",
        "assets//x",
        "a\0b",
        "assets/a\u{202e}txt",
    ] {
        assert!(guard::validate_path(path).is_err());
    }
    let xml = demo_manifest("org.example.app", 1, 21);
    let invalid = build(&dir, "bad.apk", &[(MANIFEST, &xml), ("../escape", b"test")])?;
    let before = fs::read(&invalid)?;
    assert!(read(&invalid).is_err());
    assert_eq!(fs::read(&invalid)?, before);
    let large = vec![1; MAX_MANIFEST as usize + 1];
    let large = build(&dir, "large.apk", &[(MANIFEST, &large)])?;
    assert!(read(&large).unwrap_err().to_string().contains("limit"));
    let path = build(
        &dir,
        "crc.apk",
        &[(MANIFEST, &xml), ("classes.dex", b"change me")],
    )?;
    let mut data = fs::read(&path)?;
    let pos = data.windows(9).position(|b| b == b"change me").unwrap();
    data[pos] ^= 1;
    fs::write(&path, data)?;
    assert!(read(&path).is_err());
    Ok(())
}

#[test]
fn zip_limit_checks_run_before_decompression() -> Result<()> {
    let dir = tempdir()?;
    let xml = demo_manifest("org.example.app", 1, 21);
    let path = build(
        &dir,
        "index.apk",
        &[(MANIFEST, &xml), ("assets/file", b"test data")],
    )?;
    let zip = fs::read(&path)?;
    let index = zip.windows(4).rposition(|p| p == b"PK\x01\x02").unwrap();
    let end = zip.len() - 22;
    let mut mutated = zip.clone();
    mutated[end + 8..end + 12].fill(0xff);
    fs::write(&path, mutated)?;
    assert!(
        read(&path)
            .unwrap_err()
            .to_string()
            .contains("entry or index limit")
    );
    let mut mutated = zip.clone();
    mutated[index + 24..index + 28].copy_from_slice(&0x80000000u32.to_le_bytes());
    fs::write(&path, mutated)?;
    assert!(
        read(&path)
            .unwrap_err()
            .to_string()
            .contains("exceeds 2 GiB")
    );
    let mut mutated = zip.clone();
    mutated[index + 24..index + 28].copy_from_slice(&2u32.to_le_bytes());
    fs::write(&path, mutated)?;
    assert!(read(&path).is_err());
    let mut mutated = zip;
    mutated[30] = b'X';
    fs::write(&path, mutated)?;
    assert!(
        read(&path)
            .unwrap_err()
            .to_string()
            .contains("inconsistent ZIP headers")
    );
    Ok(())
}

#[test]
fn cancellable_stream_and_malformed_manifest() -> Result<()> {
    let dir = tempdir()?;
    let xml = demo_manifest("org.example.app", 1, 21);
    let path = build(
        &dir,
        "cancel.apk",
        &[(MANIFEST, &xml), ("assets/bulk", &vec![1; 1024 * 1024])],
    )?;
    let calls = Cell::new(0);
    let result = read_cancellable(&path, || {
        calls.set(calls.get() + 1);
        ensure!(calls.get() < 10, "cancelled");
        Ok(())
    });
    assert_eq!(result.unwrap_err().to_string(), "cancelled");
    for n in 0..xml.len() {
        assert!(axml::parse(&xml[..n]).is_err());
    }
    for n in 8..xml.len() {
        let mut changed = xml.clone();
        changed[n] = 0xff;
        let _ = axml::parse(&changed);
    }
    assert!(proto::parse(&[10, 1, 0xff]).is_err());
    Ok(())
}
