//! Exercise the Gradle report converter with independent AAR files, then
//! invoke the real CLI on the resulting evidence.
#[path = "../examples/ownership/convert.rs"]
mod convert;

use anyhow::Result;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    process::Command,
};
use zip::{ZipWriter, write::SimpleFileOptions};

const SHIPPED: &[u8] = b"simulated armeabi-v7a libvoice.so\n";

fn digest(path: &Path) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(fs::read(path)?)))
}

fn aar(dir: &Path, index: usize, bytes: &[u8]) -> Result<Value> {
    let name = format!("{index}.aar");
    let path = dir.join(&name);
    let mut archive = ZipWriter::new(File::create(&path)?);
    archive.start_file("jni/armeabi-v7a/libvoice.so", SimpleFileOptions::default())?;
    archive.write_all(bytes)?;
    archive.start_file("assets/libvoice.so", SimpleFileOptions::default())?;
    archive.write_all(b"ignore misleading name")?;
    archive.finish()?;
    Ok(
        json!({"component":format!("org.example:voice{index}"),"version":"1.2.3","file":name,"aar_sha256":digest(&path)?}),
    )
}

fn compare(dir: &Path, aar_bytes: &[&[u8]]) -> Result<Value> {
    let components = aar_bytes
        .iter()
        .enumerate()
        .map(|(i, b)| aar(dir, i, b))
        .collect::<Result<Vec<_>>>()?;
    let app = dir.join("good.apk");
    let report = dir.join("report.json");
    fs::write(
        &report,
        serde_json::to_vec(&json!({
            "schema_version":1,"module":"base","artifact_sha256":digest(&app)?,"components":components
        }))?,
    )?;
    compare_report(dir, &report)
}

fn compare_report(dir: &Path, report: &Path) -> Result<Value> {
    let map = dir.join("ownership.json");
    let input = [dir.join("good.apk"), report.to_path_buf()];
    let evidence = convert::convert(&input)?;
    assert_eq!(convert::convert(&input)?, evidence);
    fs::write(&map, evidence)?;
    let cmd = Command::new(env!("CARGO_BIN_EXE_reldoc"))
        .current_dir(dir)
        .args([
            "compare",
            "good.apk",
            "broken.apk",
            "--policy",
            "policy.json",
            "--ownership",
            "ownership.json",
            "--format",
            "json",
        ])
        .output()?;
    assert_eq!(
        cmd.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&cmd.stderr)
    );
    let report: Value = serde_json::from_slice(&cmd.stdout)?;
    let owner = report["comparison"]["ownership"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["path"] == "lib/armeabi-v7a/libvoice.so")
        .unwrap();
    Ok(owner.clone())
}

#[test]
#[ignore = "Requires JDK 17 and a Gradle 8.14.3 installation. See docs/ownership.md"]
fn real_gradle() -> Result<()> {
    let gradle = std::path::PathBuf::from(
        std::env::var_os("RELDOC_GRADLE").expect("Set RELDOC_GRADLE to Gradle 8.14.3 home"),
    );
    assert!(gradle.is_absolute());
    let java = std::env::var_os("RELDOC_JAVA").unwrap_or_else(|| "java".into());
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    reldoc::demo::create(root)?;
    let fixture = root.join("fixture");
    fs::create_dir(&fixture)?;
    for name in [
        "export.gradle",
        "fixture/build.gradle",
        "fixture/settings.gradle",
    ] {
        fs::copy(Path::new("examples/ownership").join(name), root.join(name))?;
    }
    let status = Command::new(java)
        .current_dir(&fixture)
        .env("GRADLE_USER_HOME", root.join("gradle-home"))
        .arg("-jar")
        .arg(gradle.join("lib/gradle-gradle-cli-main-8.14.3.jar"))
        .args([
            "--offline",
            "--no-daemon",
            "--max-workers=2",
            "--warning-mode=fail",
            "-PreldocApp=../good.apk",
            "exportRelDoc",
        ])
        .status()?;
    assert!(status.success());
    let row = compare_report(root, &fixture.join("build/reldoc/report.json"))?;
    assert_eq!(row["status"], "verified");
    assert_eq!(row["component"], "org.example:voice");
    assert_eq!(row["version"], "1.2.3");
    println!("F {row}");
    Ok(())
}

#[test]
fn resolved_aar_evidence_and_ambiguity_reach_cli() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    reldoc::demo::create(dir)?;
    let row = compare(dir, &[SHIPPED])?;
    assert_eq!(row["status"], "verified");
    assert_eq!(row["component"], "org.example:voice0");
    assert_eq!(row["version"], "1.2.3");
    assert_eq!(row["build"], "baseline");
    assert_eq!(
        row["entry_sha256"],
        format!("{:x}", Sha256::digest(SHIPPED))
    );
    assert_eq!(row["artifact_sha256"], digest(&dir.join("good.apk"))?);
    let ambiguous = compare(dir, &[SHIPPED, SHIPPED])?;
    assert_eq!(ambiguous["status"], "possible");
    assert!(ambiguous["component"].is_null());
    assert_eq!(ambiguous["candidates"].as_array().unwrap().len(), 2);
    assert_eq!(compare(dir, &[b"contents differ"])?["status"], "possible");
    assert_eq!(compare(dir, &[])?["status"], "unknown");
    Ok(())
}

#[test]
fn stale_build_missing_aar_and_outside_paths_fail_closed() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    reldoc::demo::create(dir)?;
    let app = dir.join("good.apk");
    let report = dir.join("report.json");
    let source = aar(dir, 0, SHIPPED)?;
    let mut value = json!({"schema_version":1,"module":"base","artifact_sha256":digest(&app)?,"components":[source]});
    fs::write(&report, serde_json::to_vec(&value)?)?;
    assert!(convert::convert(&[dir.join("fixed.apk"), report.clone()]).is_err());
    fs::write(dir.join("0.aar"), b"changed after export")?;
    assert!(convert::convert(&[app.clone(), report.clone()]).is_err());
    value["components"][0]["file"] = json!("../0.aar");
    fs::write(&report, serde_json::to_vec(&value)?)?;
    assert!(
        convert::convert(&[app, report])
            .unwrap_err()
            .to_string()
            .contains("numbered AAR")
    );
    Ok(())
}
