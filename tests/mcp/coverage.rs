//! O. Keep these expectations separate from the frozen v1 benchmark.
use super::*;

const PROFILE: &str = "armv7-es";
const VOICE: &str = "lib/armeabi-v7a/libvoice.so";

fn high_sdk(root: &Path) {
    let mut zip = zip::ZipWriter::new(fs::File::create_new(root.join("high.apk")).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("AndroidManifest.xml", options).unwrap();
    zip.write_all(&reldoc::archive::demo_manifest("org.example.reldoc", 3, 35))
        .unwrap();
    for entry in [
        VOICE,
        "lib/armeabi-v7a/libcore.so",
        "assets/reldoc-simulated.txt",
    ] {
        zip.start_file(entry, options).unwrap();
        zip.write_all(b"simulated").unwrap();
    }
    zip.finish().unwrap();
}

fn compare_wire(
    client: &mut Client,
    root: &Path,
    mut cmd: Command,
    input: &Value,
    expected: i32,
) -> Value {
    let verify = input["fix"].is_string();
    cmd.current_dir(root)
        .arg(if verify { "verify" } else { "compare" })
        .arg(input["baseline"].as_str().unwrap())
        .arg(input["candidate"].as_str().unwrap());
    if let Some(fix) = input["fix"].as_str() {
        cmd.arg(fix);
    }
    for field in ["policy", "devices", "locale"] {
        if let Some(v) = input[field].as_str() {
            cmd.arg(format!("--{field}")).arg(v);
        }
    }
    let out = cmd.args(["--format", "json"]).output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(expected),
        "{input}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["exit_code"], expected);
    assert_eq!(report["schema_version"], 1);
    let (tool, rows) = if verify {
        ("verify_fix", &report["verification"]["changes"])
    } else {
        ("compare_builds", &report["comparison"]["findings"])
    };
    let wire = client.success(tool, input);
    assert_eq!(wire["items"], *rows, "{input}");
    assert_eq!(wire["exit_code"], expected);
    if !verify && input["devices"].is_string() {
        let devices = client.success("check_device_compatibility", input);
        assert_eq!(devices["items"], report["comparison"]["devices"]);
        assert_eq!(devices["device_profiles_requested"], true);
    }
    report
}

fn gap(c: &Value, name: &str) {
    let finding = c["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["profile"] == name && f["id"] == "EVIDENCE_MISSING")
        .unwrap();
    assert_eq!(finding["severity"], "unknown");
    assert!(!finding["next_step"].as_str().unwrap().is_empty());
    assert!(!c["errors"].as_array().unwrap().is_empty());
}

fn with_rules(root: &Path, names: &[&str]) {
    let mut p: Value =
        serde_json::from_slice(&fs::read(root.join("policy.json")).unwrap()).unwrap();
    p["required_profiles"] = json!(names);
    fs::write(root.join("rules.json"), p.to_string()).unwrap();
}

#[test]
fn o_named_profiles_across_cli_and_stdio() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    demo(root);
    high_sdk(root);
    fs::create_dir(root.join("devices")).unwrap();
    fs::copy(
        "examples/devices/armv7-es.json",
        root.join("devices/armv7-es.json"),
    )
    .unwrap();
    with_rules(root, &[PROFILE]);
    let mut client = Client::connect(root);
    let mut run =
        |input: &Value, code| compare_wire(&mut client, root, Command::new(BIN), input, code);
    let mut input = json!({"baseline":"good.apk", "candidate":"fixed.apk","devices":"devices","policy":"rules.json","locale":"es-MX"});
    let clean = run(&input, 0);
    assert_eq!(
        clean["comparison"]["devices"][0]["candidate"]["status"],
        "supported"
    );
    for (base, policy, code, id) in [
        ("high.apk", "rules.json", 1, "PROFILE_UNSUPPORTED"),
        ("high.apk", "policy.json", 0, ""),
        ("good.apk", "rules.json", 1, "SUPPORT_LOST"),
    ] {
        input["baseline"] = json!(base);
        input["candidate"] = json!("high.apk");
        input["policy"] = json!(policy);
        let report = run(&input, code);
        let c = &report["comparison"];
        let device = &c["devices"][0];
        assert_eq!(device["profile"], PROFILE);
        assert_eq!(device["candidate"]["status"], "unsupported");
        assert!(
            device["candidate"]["reason"]
                .as_str()
                .unwrap()
                .contains("minSdk 35")
        );
        let findings = c["findings"].as_array().unwrap();
        assert_eq!(findings.len(), usize::from(!id.is_empty()));
        if !id.is_empty() {
            assert_eq!(findings[0]["profile"], PROFILE);
            assert_eq!(findings[0]["id"], id);
            assert_eq!(findings[0]["severity"], "error");
            assert!(
                findings[0]["evidence"]
                    .as_str()
                    .unwrap()
                    .contains("minSdk 35")
            );
        }
    }
    input["candidate"] = json!("broken.apk");
    for (fix, code, state) in [("high.apk", 1, "unverified"), ("fixed.apk", 0, "resolved")] {
        input["fix"] = json!(fix);
        let report = run(&input, code);
        let v = &report["verification"];
        assert_eq!(v["changes"][0]["finding"]["path"], VOICE);
        assert_eq!(v["changes"][0]["state"], state);
        if code == 1 {
            assert_eq!(v["comparison"]["findings"][0]["id"], "SUPPORT_LOST");
            assert!(
                v["changes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|r| r["finding"]["id"] == "SUPPORT_LOST"
                        && r["state"] == "newly_introduced")
            );
        }
    }
    input.as_object_mut().unwrap().remove("fix");
    with_rules(root, &[PROFILE, "هاتف"]);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let device = root.join("devices/هاتف.json");
        fs::copy("examples/devices/arm64-ar.json", &device).unwrap();
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&device)
            .unwrap();
        let report = run(&input, 2);
        let c = &report["comparison"];
        gap(c, "هاتف");
        assert!(
            c["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["path"] == VOICE)
        );
        drop(held);
        fs::remove_file(device).unwrap();
    }
    for bad in [None, Some("{"), Some("{}")] {
        if let Some(text) = bad {
            fs::write(root.join("devices/هاتف.json"), text).unwrap();
        }
        let report = run(&input, 2);
        let c = &report["comparison"];
        gap(c, "هاتف");
        assert!(
            c["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["id"] == "NATIVE_MISSING"
                    && f["path"] == VOICE
                    && f["profile"] == PROFILE)
        );
    }
    with_rules(root, &[PROFILE]);
    input["candidate"] = json!("fixed.apk");
    input["devices"] = json!("absent.json");
    gap(&run(&input, 2)["comparison"], PROFILE);
    input.as_object_mut().unwrap().remove("devices");
    with_rules(root, &["armeabi-v7a"]);
    gap(&run(&input, 2)["comparison"], "armeabi-v7a");
    client.finish();
}

// Runs against source-built AABs in the provisioned integration suite.
pub(super) fn required_aab(root: &Path) {
    let missing = || {
        let mut cmd = Command::new(BIN);
        cmd.env("RELDOC_BUNDLETOOL", root.join("absent.jar"));
        cmd
    };
    with_rules(root, &[PROFILE]);
    let mut input = json!({"baseline":"good.aab","candidate":"broken.aab","policy":"rules.json","devices":"armv7-es.json"});
    let mut unavailable = Client::start(root, missing());
    let report = compare_wire(&mut unavailable, root, missing(), &input, 2);
    gap(&report["comparison"], PROFILE);
    unavailable.finish();
    // ARM64 makes this profile eligible. The pinned bundletool rejects the
    // unknown first ABI during extract-apks, while ARMv7 still gets real splits.
    fs::create_dir(root.join("devices")).unwrap();
    fs::copy(
        root.join("armv7-es.json"),
        root.join("devices/armv7-es.json"),
    )
    .unwrap();
    let tablet = json!({
        "supportedAbis":["custom-device","arm64-v8a"], "supportedLocales":["ar"],
        "screenDensity":420,"sdkVersion":34
    });
    fs::write(root.join("devices/tablet.json"), tablet.to_string()).unwrap();
    input["devices"] = json!("devices");
    with_rules(root, &[PROFILE, "tablet"]);
    let mut client = Client::connect(root);
    client.response_timeout = Duration::from_secs(610);
    let report = compare_wire(&mut client, root, Command::new(BIN), &input, 2);
    let c = &report["comparison"];
    gap(c, "tablet");
    let rejected = &c["devices"][1];
    assert_eq!(rejected["profile"], "tablet");
    assert_eq!(rejected["sdk_version"], 34);
    assert_eq!(rejected["candidate"]["tool_version"], "1.18.3");
    assert_eq!(rejected["candidate"]["status"], "unknown");
    assert_eq!(rejected["candidate"]["splits"], json!([]));
    assert!(
        c["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["id"] == "NATIVE_MISSING" && f["path"] == VOICE && f["profile"] == PROFILE)
    );
    assert_eq!(c["devices"][0]["candidate"]["tool_version"], "1.18.3");
    client.finish();
}
