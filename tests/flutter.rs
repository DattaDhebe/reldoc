//! Extra release validation with a publicly distributed Flutter release.
//! The file is supplied by the operator and never installed or executed.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::{self, File},
    path::Path,
    process::Command,
};
use zip::{ZipArchive, ZipWriter};

#[test]
#[ignore = "requires the pinned LocalSend ARM64 release APK. See docs/verification.md"]
fn flutter_release_preset_real_app_and_missing_aot() {
    let file = env::var_os("RELDOC_FLUTTER_APK").expect("Set RELDOC_FLUTTER_APK");
    let source = Path::new(&file);
    assert_eq!(fs::metadata(source).unwrap().len(), 17491108);
    let digest = Sha256::digest(fs::read(source).unwrap());
    assert_eq!(
        format!("{digest:x}"),
        "2c7f5fd4872da25115bb8e5e62f92de94dda47b0f249ff387ac667b13871dc3e"
    );
    let review = |candidate: &Path, expected: i32| {
        let output = Command::new(env!("CARGO_BIN_EXE_reldoc"))
            .arg("compare")
            .arg(source)
            .arg(candidate)
            .args([
                "--flutter",
                "--devices",
                "examples/devices/arm64-en-fr.json",
                "--format",
                "json",
            ])
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(expected),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["baseline"]["package"], "org.localsend.localsend_app");
        report
    };
    let report = review(source, 0);
    let rows = report["comparison"]["libraries"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|l| l["candidate"] == "present"));
    let tmp = tempfile::tempdir().unwrap();
    // The generated Flutter policy requires arm64-ar. Other device examples
    // need not be supported by a standalone, ARM64-only release.
    let config = tmp.path().join("profiles");
    let cli = || Command::new(env!("CARGO_BIN_EXE_reldoc"));
    assert!(
        cli()
            .args(["init", "--out"])
            .arg(&config)
            .output()
            .unwrap()
            .status
            .success()
    );
    let configured = cli()
        .arg("compare")
        .arg(source)
        .arg(source)
        .arg("--policy")
        .arg(config.join("flutter.json"))
        .arg("--devices")
        .arg(config.join("devices"))
        .args(["--format", "json"])
        .output()
        .unwrap();
    assert!(
        configured.status.success(),
        "{}",
        String::from_utf8_lossy(&configured.stderr)
    );
    let configured: Value = serde_json::from_slice(&configured.stdout).unwrap();
    assert!(
        configured["comparison"]["devices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["profile"] == "arm64-ar" && d["candidate"]["status"] == "supported")
    );
    let path = tmp.path().join("missing.apk");
    let mut old = ZipArchive::new(File::open(source).unwrap()).unwrap();
    let mut new = ZipWriter::new(File::create(&path).unwrap());
    for i in 0..old.len() {
        let f = old.by_index(i).unwrap();
        if f.name() != "lib/arm64-v8a/libapp.so" {
            new.raw_copy_file(f).unwrap();
        }
    }
    new.finish().unwrap();
    let broken = review(&path, 1);
    let findings = broken["comparison"]["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["id"], "NATIVE_MISSING");
    assert_eq!(findings[0]["path"], "lib/arm64-v8a/libapp.so");
}
