//! Mandatory Linux CI job. Invoke explicitly on hosts with the Android prerequisites.
use reldoc::delivery::{JAR_SHA256, VERSION};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{env, fs, io::Write, path::Path, process::Command};

fn build(dir: &Path) {
    let jar = env::var_os("RELDOC_BUNDLETOOL").expect("Set RELDOC_BUNDLETOOL. See docs/android.md");
    let hash = Sha256::digest(fs::read(&jar).expect("Cannot read bundletool"));
    assert_eq!(format!("{hash:x}"), JAR_SHA256);
    let java = env::var_os("RELDOC_JAVA").unwrap_or_else(|| "java".into());
    assert!(
        Command::new(java)
            .arg("-cp")
            .arg(jar)
            .arg("examples/android/Build.java")
            .env("RELDOC_SAMPLE_DIR", dir)
            .status()
            .expect("JDK 17 is required")
            .success()
    );
}

fn review(dir: &Path, new: &str, verify: bool, devices: &str, code: i32) -> Value {
    review_with_policy(
        dir,
        new,
        verify,
        devices,
        code,
        Path::new("examples/android/policy.json"),
    )
}

fn review_with_policy(
    dir: &Path,
    new: &str,
    verify: bool,
    devices: &str,
    code: i32,
    policy: &Path,
) -> Value {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_reldoc"));
    cmd.arg(if verify { "verify" } else { "compare" })
        .arg(dir.join("good.aab"))
        .arg(dir.join(new));
    if verify {
        cmd.arg(dir.join("fixed.aab"));
    }
    let out = cmd
        .arg("--policy")
        .arg(policy)
        .args(["--devices", devices, "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(code),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["exit_code"], code);
    report
}

fn device<'a>(comparison: &'a Value, name: &str) -> &'a Value {
    comparison["devices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["profile"] == name)
        .unwrap()
}

// The ZIP, protobuf manifests and libraries are intact. Only bundletool can
// reject the malformed build configuration in this fixture.
fn corrupt_config(dir: &Path) {
    let mut src = zip::ZipArchive::new(fs::File::open(dir.join("good.aab")).unwrap()).unwrap();
    let mut dest = zip::ZipWriter::new(fs::File::create(dir.join("invalid.aab")).unwrap());
    for i in 0..src.len() {
        let entry = src.by_index(i).unwrap();
        if entry.name() == "BundleConfig.pb" {
            dest.start_file(entry.name(), zip::write::SimpleFileOptions::default())
                .unwrap();
            dest.write_all(&[255]).unwrap();
        } else {
            dest.raw_copy_file(entry).unwrap();
        }
    }
    dest.finish().unwrap();
}

#[test]
#[ignore = "requires JDK 17, pinned bundletool and Rust Android targets. Required in Android CI"]
fn real_android_delivery() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("試験 builds").join("نسخة ٢");
    let repeated = root.path().join("second");
    build(&dir);
    build(&repeated);
    for name in ["good.aab", "broken.aab", "fixed.aab", "growth.aab"] {
        let data = fs::read(dir.join(name)).unwrap();
        let hash = Sha256::digest(&data);
        println!("{name} {hash:x}");
        assert_eq!(hash, Sha256::digest(fs::read(repeated.join(name)).unwrap()));
    }
    let inspect = |file: &str| {
        Command::new(env!("CARGO_BIN_EXE_reldoc"))
            .arg("inspect")
            .arg(dir.join(file))
            .args(["--format", "json"])
            .output()
            .unwrap()
    };
    let apk = inspect("universal.apk");
    assert!(
        apk.status.success(),
        "{}",
        String::from_utf8_lossy(&apk.stderr)
    );
    let inspected: Value = serde_json::from_slice(&apk.stdout).unwrap();
    assert_eq!(inspected["identity"]["package"], "org.reldoc.sample");
    assert_eq!(inspected["identity"]["version_code"], 1);
    assert_eq!(inspected["identity"]["min_sdk"], 23);
    let partial = inspect("partial.apk");
    assert_eq!(partial.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&partial.stderr).contains("split"));

    let profile = "examples/devices/armv7-es.json";
    for no_java in [true, false] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_reldoc"));
        cmd.arg("compare")
            .arg(dir.join("good.aab"))
            .arg(dir.join("broken.aab"))
            .args(["--devices", profile, "--format", "json"]);
        if no_java {
            cmd.arg("--java").arg(dir.join("missing-java"));
        } else {
            cmd.env_remove("RELDOC_BUNDLETOOL");
        }
        let out = cmd.output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        let failed: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(failed["status"], "incomplete");
        let remedy = if no_java {
            "RELDOC_JAVA"
        } else {
            "RELDOC_BUNDLETOOL"
        };
        assert!(failed["comparison"]["errors"].to_string().contains(remedy));
    }
    let identical = review(&dir, "good.aab", false, profile, 0);
    assert_eq!(identical["comparison"]["devices"][0]["download_delta"], 0);
    assert_eq!(identical, review(&repeated, "good.aab", false, profile, 0));
    println!("A matching runs on independently rebuilt bundles");

    let report = review(&dir, "broken.aab", false, "examples/devices", 1);
    assert_eq!(report["baseline"]["package"], "org.reldoc.sample");
    assert_eq!(report["baseline"]["min_sdk"], 23);
    assert_eq!(report["baseline"]["target_sdk"], 35);
    let comparison = &report["comparison"];
    assert_eq!(comparison["devices"].as_array().unwrap().len(), 4);
    let findings = comparison["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    let missing = &findings[0];
    println!("B {missing}");
    assert_eq!(missing["id"], "NATIVE_MISSING");
    assert_eq!(missing["profile"], "armv7-es");
    assert_eq!(missing["module"], "base");
    assert_eq!(missing["abi"], "armeabi-v7a");
    assert_eq!(missing["path"], "lib/armeabi-v7a/libvoice.so");
    assert!(missing["evidence"].as_str().unwrap().contains(".apk"));
    for (name, abi) in [
        ("armv7-es", "armeabi-v7a"),
        ("arm64-en-fr", "arm64-v8a"),
        ("arm64-ar", "arm64-v8a"),
        ("x86_64-ja", "x86_64"),
    ] {
        let d = device(comparison, name);
        for which in ["baseline", "candidate"] {
            let obs = &d[which];
            assert_eq!(obs["tool_version"], VERSION);
            assert_eq!(obs["abi"], abi);
            assert_eq!(obs["modules"], serde_json::json!(["base"]));
            let splits = obs["splits"].as_array().unwrap();
            assert!(
                splits
                    .iter()
                    .any(|s| s.as_str().unwrap().starts_with("base-master")),
                "{splits:?}"
            );
            let expected = format!("base-{}", abi.replace('-', "_"));
            assert!(
                splits
                    .iter()
                    .any(|s| s.as_str().unwrap().starts_with(&expected)),
                "{splits:?}"
            );
            assert!(splits.len() >= 2, "{splits:?}");
            assert!(obs["download"]["min"].as_u64().unwrap() > 0);
        }
    }

    let verified = review(&dir, "broken.aab", true, "examples/devices", 0);
    let change = &verified["verification"]["changes"][0];
    assert_eq!(change["state"], "resolved");
    assert_eq!(change["finding"]["profile"], "armv7-es");
    assert!(
        verified["verification"]["comparison"]["findings"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    println!("L resolved ARMv7 packaging regression");

    let growth = review(&dir, "growth.aab", false, "examples/devices", 0);
    let size = &growth["comparison"];
    for name in ["arm64-en-fr", "arm64-ar", "armv7-es", "x86_64-ja"] {
        let d = device(size, name);
        let delta = d["download_delta"].as_i64().unwrap();
        println!(
            "E {name} {} -> {} ({delta:+} bytes)",
            d["baseline"]["download"], d["candidate"]["download"]
        );
        assert_eq!(
            delta,
            d["candidate"]["download"]["max"].as_i64().unwrap()
                - d["baseline"]["download"]["max"].as_i64().unwrap()
        );
        if name.starts_with("arm64") {
            assert!(delta > 60000);
        } else {
            assert!(delta.abs() <= 128);
        }
    }
    let delta = device(size, "arm64-en-fr")["download_delta"]
        .as_u64()
        .unwrap();
    for (limit, verdict, code) in [(delta, "pass", 0), (delta - 1, "fail", 1)] {
        let policy = dir.join("budget.json");
        fs::write(
            &policy,
            serde_json::json!({"schema_version": 1, "max_download_growth_bytes": limit})
                .to_string(),
        )
        .unwrap();
        let checked = review_with_policy(
            &dir,
            "growth.aab",
            false,
            "examples/devices/arm64-en-fr.json",
            code,
            &policy,
        );
        let d = device(&checked["comparison"], "arm64-en-fr");
        assert_eq!(d["download_delta"], delta);
        assert_eq!(d["budget"], verdict);
        println!("E {delta} bytes growth against {limit} bytes budget => {verdict}");
    }

    corrupt_config(&dir);
    let invalid = review(
        &dir,
        "invalid.aab",
        false,
        "examples/devices/armv7-es.json",
        2,
    );
    assert!(invalid.to_string().contains("build-apks"), "{invalid}");
    println!("H genuine bundletool error returned exit 2");
}
