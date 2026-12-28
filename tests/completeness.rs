//! CLI regressions for the distinction between unknown delivery, known
//! incompatibility and a confirmed missing file. No Android SDK is needed.
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    process::Command,
};
use zip::{ZipWriter, write::SimpleFileOptions};

// Encode just the length-delimited AAPT2 fields needed for these manifests.
fn field(tag: u8, bytes: impl AsRef<[u8]>) -> Vec<u8> {
    let bytes = bytes.as_ref();
    let mut out = vec![tag << 3 | 2];
    prost::encoding::encode_varint(bytes.len() as u64, &mut out);
    out.extend(bytes);
    out
}

fn manifest(delivery: Option<&str>) -> Vec<u8> {
    let attr = |name: &str, value: &str| field(4, [field(2, name), field(3, value)].concat());
    let mut root = [field(3, "manifest"), attr("package", "org.example.app")].concat();
    if let Some(mode) = delivery {
        root.extend(attr("split", "voice"));
        let mut child = Vec::new();
        for tag in [mode, "delivery", "module"] {
            let ns = field(2, "http://schemas.android.com/apk/distribution");
            child = field(5, field(1, [ns, field(3, tag), child].concat()));
        }
        root.extend(child);
    }
    field(1, root)
}

fn bundle(dir: &Path, name: &str, delivery: &str, library: bool) {
    let mut zip = ZipWriter::new(File::create(dir.join(name)).unwrap());
    let mut add = |path: &str, bytes: &[u8]| {
        zip.start_file(path, SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    };
    add("BundleConfig.pb", &[]);
    add("base/manifest/AndroidManifest.xml", &manifest(None));
    add(
        "voice/manifest/AndroidManifest.xml",
        &manifest(Some(delivery)),
    );
    if library {
        add("voice/lib/arm64-v8a/libvoice.so", b"example");
    }
    zip.finish().unwrap();
}

fn policy(dir: &Path, module: &str, abi: &str, required: bool, deny: bool) {
    let rules = json!({
        "schema_version": 1,
        "libraries": [{"name":"libvoice.so","module":module,"abis":[abi],"required":required}],
        "deny_warnings": deny,
    });
    fs::write(dir.join("rules.json"), rules.to_string()).unwrap();
}

fn run(dir: &Path, args: &[&str], expected: i32) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_reldoc"))
        .current_dir(dir)
        .args(args)
        .args(["--policy", "rules.json", "--format", "json"])
        .output()
        .unwrap();
    let report: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&output.stderr)));
    assert_eq!(output.status.code(), Some(expected), "{report}");
    assert_eq!(report["exit_code"], expected);
    assert_eq!(
        report["status"],
        ["pass", "fail", "incomplete"][expected as usize]
    );
    report
}

#[test]
fn only_install_time_libraries_restrict_abi_eligibility() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    bundle(dir, "lazy.aab", "on-demand", true);
    bundle(dir, "always.aab", "install-time", true);
    policy(dir, "base", "x86_64", true, false);
    let stable = run(dir, &["compare", "always.aab", "always.aab"], 0);
    assert_eq!(
        stable["comparison"]["devices"][1]["candidate"]["status"],
        "unsupported"
    );
    let args = ["compare", "lazy.aab", "lazy.aab"];
    let missing = run(dir, &args, 1);
    let finding = &missing["comparison"]["findings"][0];
    assert_eq!(finding["id"], "NATIVE_MISSING");
    assert_eq!(finding["abi"], "x86_64");
    policy(dir, "voice", "x86_64", true, false);
    let unresolved = run(dir, &args, 2);
    assert_eq!(
        unresolved["comparison"]["findings"][0]["id"],
        "EVIDENCE_MISSING"
    );
}

#[test]
fn explicit_optional_checks_need_delivery_evidence_even_without_promotion() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    bundle(dir, "old.aab", "install-time", true);
    bundle(dir, "new.aab", "on-demand", true);
    policy(dir, "voice", "arm64-v8a", false, false);
    let args = ["compare", "old.aab", "new.aab"];
    let normal = run(dir, &args, 2);
    assert_eq!(normal["deny_warnings"], false);
    let via_cli = run(
        dir,
        &["compare", "old.aab", "new.aab", "--deny-warnings"],
        2,
    );
    policy(dir, "voice", "arm64-v8a", false, true);
    let via_policy = run(dir, &args, 2);
    assert_eq!(via_cli, via_policy);
    assert_eq!(normal["comparison"], via_policy["comparison"]);
    assert_eq!(
        via_cli["comparison"]["libraries"][0]["candidate"],
        "unknown"
    );
    assert_eq!(
        via_cli["comparison"]["findings"][0]["id"],
        "EVIDENCE_MISSING"
    );
}

#[test]
fn verification_requires_both_comparisons_to_be_complete() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    bundle(dir, "good.aab", "install-time", true);
    bundle(dir, "broken.aab", "install-time", false);
    bundle(dir, "lazy.aab", "on-demand", true);
    policy(dir, "voice", "arm64-v8a", true, false);
    let fix = run(dir, &["verify", "good.aab", "broken.aab", "lazy.aab"], 2);
    let change = &fix["verification"]["changes"][0];
    assert_eq!(change["finding"]["id"], "NATIVE_MISSING");
    assert_eq!(change["state"], "unverified");
    assert_eq!(
        fix["verification"]["comparison"]["errors"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let initial = run(dir, &["verify", "good.aab", "lazy.aab", "good.aab"], 2);
    assert_eq!(initial["verification"]["changes"][0]["state"], "unverified");
    assert_eq!(initial["verification"]["comparison"]["findings"], json!([]));
}

fn multi_abi_profile(dir: &Path) {
    let apk = |name: &str, file: &str| {
        let mut zip = ZipWriter::new(File::create(dir.join(name)).unwrap());
        zip.start_file("AndroidManifest.xml", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(&reldoc::archive::demo_manifest("org.example.app", 1, 24))
            .unwrap();
        zip.start_file(file, SimpleFileOptions::default()).unwrap();
        zip.write_all(b"example").unwrap();
        zip.finish().unwrap();
    };
    apk("good.apk", "lib/arm64-v8a/libvoice.so");
    apk("broken.apk", "lib/arm64-v8a/libcore.so");
    apk("changed.apk", "lib/armeabi-v7a/libvoice.so");
    apk("excluded.apk", "lib/x86_64/libcore.so");
    let device = json!({
        "sdkVersion": 35, "screenDensity": 320,
        "supportedAbis": ["arm64-v8a", "armeabi-v7a"], "supportedLocales":["fr"]
    });
    fs::write(dir.join("phone.json"), device.to_string()).unwrap();
}

#[test]
fn switching_abis_explains_unverified_required_and_optional_files() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    multi_abi_profile(dir);
    for (required, id) in [(false, "NATIVE_OPTIONAL"), (true, "NATIVE_MISSING")] {
        policy(dir, "base", "arm64-v8a", required, false);
        for (locale, action) in [
            ("en", "Repeat verify"),
            ("es-MX", "Repite verify"),
            ("ar-EG", "أعد تشغيل verify"),
        ] {
            let report = run(
                dir,
                &[
                    "verify",
                    "good.apk",
                    "broken.apk",
                    "changed.apk",
                    "--devices",
                    "phone.json",
                    "--locale",
                    locale,
                ],
                2,
            );
            assert_eq!(report["comparison"]["errors"], json!([]));
            let verify = &report["verification"];
            let change = &verify["changes"][0];
            assert_eq!(change["finding"]["id"], id);
            assert_eq!(change["state"], "unverified");
            assert_eq!(verify["comparison"]["findings"], json!([]));
            let errors = verify["comparison"]["errors"].as_array().unwrap();
            assert_eq!(errors.len(), 1);
            let message = errors[0].as_str().unwrap();
            for token in [
                "phone",
                "base",
                "lib/arm64-v8a/libvoice.so",
                "armeabi-v7a",
                action,
            ] {
                assert!(message.contains(token), "{message}");
            }
        }
    }
}

#[test]
fn rebuild_can_lose_support_introduced_by_the_candidate() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    multi_abi_profile(dir);
    policy(dir, "base", "arm64-v8a", true, false);
    for (baseline, status) in [("excluded.apk", "unsupported"), ("good.apk", "supported")] {
        let report = run(
            dir,
            &[
                "verify",
                baseline,
                "broken.apk",
                "excluded.apk",
                "--devices",
                "phone.json",
            ],
            1,
        );
        let verify = &report["verification"];
        assert_eq!(verify["changes"][0]["finding"]["id"], "NATIVE_MISSING");
        assert_eq!(verify["changes"][0]["state"], "unverified");
        let rebuilt = &verify["comparison"];
        assert_eq!(rebuilt["errors"], json!([]));
        assert_eq!(rebuilt["devices"][0]["baseline"]["status"], status);
        let findings = rebuilt["findings"].as_array().unwrap();
        assert_eq!(findings.len(), 1);
        let loss = &findings[0];
        assert_eq!(loss["id"], "SUPPORT_LOST");
        assert_eq!(loss["baseline"], status);
        assert_eq!(loss["candidate"], "unsupported");
        assert_eq!(loss["abi"], "arm64-v8a");
        let evidence = loss["evidence"].as_str().unwrap();
        assert!(evidence.contains("No matching native ABI"));
        assert_eq!(
            evidence.contains("candidate supported arm64-v8a"),
            status == "unsupported"
        );
    }
}
