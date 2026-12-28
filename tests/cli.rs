//! Acceptance checks against the installed interface, including exit statuses.
use reldoc::archive::demo_manifest;
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
use zip::{ZipWriter, write::SimpleFileOptions};

const BIN: &str = env!("CARGO_BIN_EXE_reldoc");
const PAIR: &[&str] = &[
    "compare",
    "good.apk",
    "broken.apk",
    "--policy",
    "policy.json",
];
const VOICE: &str = "lib/armeabi-v7a/libvoice.so";

struct Demo {
    _temp: tempfile::TempDir,
    dir: PathBuf,
}
impl Demo {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("試験 builds/نسخة ٢");
        let d = Self { _temp: tmp, dir };
        d.run(&["demo", "--out", "."], 0);
        d
    }
    fn run(&self, args: &[&str], expected: i32) -> String {
        fs::create_dir_all(&self.dir).unwrap();
        let out = Command::new(BIN)
            .current_dir(&self.dir)
            .args(args)
            .env("NO_COLOR", "1")
            .env_remove("RELDOC_JAVA")
            .env_remove("RELDOC_BUNDLETOOL")
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(expected),
            "{args:?} {} {}",
            String::from_utf8_lossy(&out.stderr),
            String::from_utf8_lossy(&out.stdout)
        );
        let s = String::from_utf8(out.stdout).unwrap();
        assert!(!s.contains('\u{1b}') && !s.contains(self.dir.to_str().unwrap()));
        s
    }
    fn json(&self, args: &[&str], expected: i32) -> Value {
        serde_json::from_str(&self.run(&[args, &["--format", "json"]].concat(), expected)).unwrap()
    }
    fn write(&self, name: &str, v: &Value) {
        fs::write(self.dir.join(name), v.to_string()).unwrap()
    }
    fn apk(&self, name: &str, sdk: u32, files: &[&str]) {
        package(&self.dir.join(name), "org.example.reldoc", sdk, files);
    }
    fn profile(&self) {
        self.write("España.json",&json!({"sdkVersion":28,"screenDensity":320,
            "supportedAbis":["armeabi-v7a","arm64-v8a"],"supportedLocales":["es-419","ar-EG","zh-Hant-TW"]}));
    }
}

fn package(path: &Path, app: &str, sdk: u32, files: &[&str]) {
    let mut zip = ZipWriter::new(File::create(path).unwrap());
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("AndroidManifest.xml", opts).unwrap();
    zip.write_all(&demo_manifest(app, 4, sdk)).unwrap();
    for file in files {
        zip.start_file(*file, opts).unwrap();
        zip.write_all(b"simulated").unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn summary_names_the_current_build_and_prioritizes_confirmed_findings() {
    let d = Demo::new();
    let failure = d.run(&[PAIR, &["--format", "summary"]].concat(), 1);
    for word in [
        "Candidate · fail · exit 1",
        "SIMULATED",
        "Blockers 1",
        "Archive only",
        "NATIVE_MISSING",
        VOICE,
    ] {
        assert!(failure.contains(word), "{failure}");
    }
    let verify = [
        "verify",
        "good.apk",
        "broken.apk",
        "fixed.apk",
        "--policy",
        "policy.json",
        "--locale",
        "es_MX",
    ];
    let summary = d.run(&[&verify[..], &["--format", "summary"]].concat(), 0);
    assert!(summary.contains("Versión corregida · aprobado · salida 0"));
    assert!(summary.contains("Bloqueos 0") && summary.contains("Resueltas 1"));
    assert!(summary.contains("[resuelta] NATIVE_MISSING") && summary.contains(VOICE));
    assert!(!summary.contains("Restaura") && !summary.contains("SHA-256"));
    let markdown = d.run(&[&verify[..], &["--format", "markdown"]].concat(), 0);
    assert!(markdown.starts_with(&format!("# {}", summary.lines().next().unwrap())));
    assert!(markdown.contains("presente → ausente") && markdown.contains("solo archivo"));
    let mut policy = json!({"schema_version":1, "libraries":[{"module":"base","name":"libvoice.so","required":false}]});
    d.write("policy.json", &policy);
    let warning = d.run(&[PAIR, &["--format", "summary"]].concat(), 0);
    assert!(warning.contains("Blockers 0 · Warnings 1"));
    let denied = d.run(
        &[PAIR, &["--format", "summary", "--deny-warnings"]].concat(),
        1,
    );
    assert!(denied.contains("Blockers 1 · Warnings 1 (included in blockers)"));
    assert_eq!(denied.matches("NATIVE_OPTIONAL").count(), 1);
    d.profile();
    policy["libraries"][0]["required"] = json!(true);
    policy["required_profiles"] = json!((0..10).map(|i| format!("perfil-{i}")).collect::<Vec<_>>());
    d.write("policy.json", &policy);
    let mixed = d.run(
        &[PAIR, &["--devices", "España.json", "--format", "summary"]].concat(),
        2,
    );
    assert!(mixed.contains("Blockers 1") && mixed.contains("Unknown 10"));
    assert_eq!(mixed.matches("EVIDENCE_MISSING").count(), 7);
    assert!(mixed.find("NATIVE_MISSING").unwrap() < mixed.find("EVIDENCE_MISSING").unwrap());
    assert!(mixed.contains("3 more") && mixed.contains("--format text"));
}

#[test]
fn localized_demo_and_inspection_preserve_machine_identity() {
    let d = Demo::new();
    let generated = d.run(&["demo", "--out", "ejemplo", "--locale", "es-MX"], 0);
    assert!(generated.contains("APK simulados"));
    let inspect = ["inspect", "ejemplo/good.apk"];
    let localized = d.run(&[&inspect[..], &["--locale", "es"]].concat(), 0);
    assert!(localized.contains("SIMULACIÓN") && localized.contains("módulos base"));
    assert_eq!(
        d.json(&inspect, 0),
        d.json(&[&inspect[..], &["--locale", "es"]].concat(), 0)
    );
    d.apk("old.apk", 35, &[VOICE]);
    d.profile();
    let unsupported = d.run(
        &[
            "compare",
            "old.apk",
            "old.apk",
            "--devices",
            "España.json",
            "--format",
            "summary",
        ],
        0,
    );
    assert!(unsupported.contains("Unsupported 1") && unsupported.contains("required_profiles"));
}

#[test]
fn a_identical_and_repeatable_demo() {
    let d = Demo::new();
    let args = [
        "compare",
        "good.apk",
        "good.apk",
        "--policy",
        "policy.json",
        "--format",
        "json",
    ];
    let out = d.run(&args, 0);
    assert_eq!(out, d.run(&args, 0));
    let r: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(r["baseline"]["simulated"], true);
    let c = &r["comparison"];
    assert_eq!(c["sizes"]["archive_delta"], 0);
    for section in [&c["findings"], &c["sizes"]["entries"], &c["ownership"]] {
        assert_eq!(section, &json!([]));
    }
    for item in c["sizes"]["categories"].as_array().unwrap() {
        assert_eq!(item["compressed_delta"], 0);
        assert_eq!(item["uncompressed_delta"], 0);
    }
    let second = Demo::new();
    assert_eq!(out, second.run(&args, 0));
    d.run(&["demo", "--out", "."], 2);
}

#[test]
fn b_i_native_per_abi_unicode_and_locale_fallback() {
    let d = Demo::new();
    let en = d.json(PAIR, 1);
    let f = &en["comparison"]["findings"][0];
    assert_eq!(f["id"], "NATIVE_MISSING");
    assert_eq!(f["path"], VOICE);
    assert!(f["evidence"].as_str().unwrap().contains("standalone.apk"));
    assert_eq!(en["comparison"]["findings"].as_array().unwrap().len(), 1);
    assert!(
        en["comparison"]["libraries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["abi"] == "arm64-v8a" && v["candidate"] == "present")
    );
    for locale in ["es-MX", "ES", "es-419", "ja-JP"] {
        let mut translated = d.json(&[PAIR, &["--locale", locale]].concat(), 1);
        if locale == "ja-JP" {
            assert_eq!(en, translated);
            continue;
        }
        assert_eq!(translated["locale"], "es");
        translated["locale"] = json!("en");
        for key in ["message", "next_step", "test"] {
            let v = &mut translated["comparison"]["findings"][0][key];
            assert_ne!(*v, f[key]);
            *v = f[key].clone();
        }
        assert_eq!(translated, en);
    }
    d.profile();
    let args = [PAIR, &["--devices", "España.json"]].concat();
    let row = &d.json(&args, 1)["comparison"]["devices"][0];
    assert_eq!(row["profile"], "España");
    assert_eq!(row["candidate"]["abi"], "armeabi-v7a");
    assert_eq!(
        row["supported_locales"],
        json!(["es-419", "ar-EG", "zh-Hant-TW"])
    );
    assert!(d.run(&args, 1).contains("playback"));
    assert!(
        d.run(
            &[&args[..], &["--format", "markdown", "--locale", "es"]].concat(),
            1
        )
        .contains("reproducción")
    );
}

#[test]
fn c_optional_pure_java_flutter_and_specific_abi() {
    let d = Demo::new();
    d.apk("plain.apk", 23, &[]);
    let plain = d.json(&["compare", "plain.apk", "plain.apk"], 0);
    assert_eq!(plain["comparison"]["libraries"], json!([]));
    let mut policy = json!({"schema_version":1,"libraries":[{"module":"base","name":"libvoice.so","required":false}]});
    d.write("policy.json", &policy);
    let optional = d.json(PAIR, 0);
    assert_eq!(optional["comparison"]["findings"][0]["severity"], "warning");
    d.json(&[PAIR, &["--deny-warnings"]].concat(), 1);
    policy["libraries"][0]["required"] = json!(true);
    policy["libraries"][0]["abis"] = json!(["arm64-v8a"]);
    d.write("policy.json", &policy);
    assert_eq!(
        d.json(PAIR, 0)["comparison"]["libraries"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    d.apk(
        "flutter.apk",
        23,
        &["lib/armeabi-v7a/libflutter.so", "lib/armeabi-v7a/libapp.so"],
    );
    d.apk("partial.apk", 23, &["lib/armeabi-v7a/libflutter.so"]);
    d.json(&["compare", "flutter.apk", "partial.apk"], 0);
    let flutter = d.json(&["compare", "flutter.apk", "partial.apk", "--flutter"], 1);
    assert_eq!(
        flutter["comparison"]["findings"][0]["path"],
        "lib/armeabi-v7a/libapp.so"
    );
    d.json(&["compare", "flutter.apk", "flutter.apk", "--flutter"], 0);
}

#[test]
fn d_minimum_sdk_and_prior_coverage() {
    let d = Demo::new();
    d.profile();
    d.apk("raised.apk", 29, &[VOICE]);
    let r = d.json(
        &[
            "compare",
            "good.apk",
            "raised.apk",
            "--policy",
            "policy.json",
            "--devices",
            "España.json",
        ],
        1,
    );
    let c = &r["comparison"];
    assert_eq!(c["findings"][0]["id"], "SUPPORT_LOST");
    assert!(
        c["findings"][0]["evidence"]
            .as_str()
            .unwrap()
            .contains("minSdk")
    );
    assert_eq!(c["libraries"], json!([]));
    let both = d.json(
        &[
            "compare",
            "raised.apk",
            "raised.apk",
            "--devices",
            "España.json",
        ],
        0,
    );
    assert_eq!(
        both["comparison"]["devices"][0]["candidate"]["status"],
        "unsupported"
    );
    let verify = d.json(
        &[
            "verify",
            "raised.apk",
            "good.apk",
            "raised.apk",
            "--devices",
            "España.json",
        ],
        1,
    );
    assert_eq!(
        verify["verification"]["changes"][0]["state"],
        "newly_introduced"
    );
}

#[test]
fn e_archive_categories_are_disjoint_and_download_is_never_guessed() {
    let d = Demo::new();
    d.apk("old.apk", 23, &[]);
    d.apk(
        "new.apk",
        23,
        &[
            VOICE,
            "classes.dex",
            "res/values/foo",
            "assets/موسيقى",
            "META-INF/meta",
        ],
    );
    let r = d.json(&["compare", "old.apk", "new.apk"], 0);
    let c = &r["comparison"];
    assert_eq!(c["devices"][0]["download_delta"], Value::Null);
    assert_eq!(c["sizes"]["entries"].as_array().unwrap().len(), 5);
    for cat in c["sizes"]["categories"].as_array().unwrap() {
        assert_eq!(cat["compressed_delta"], 9);
        assert_eq!(cat["uncompressed_delta"], 9);
    }
    assert_eq!(
        c["sizes"]["archive_delta"].as_i64().unwrap(),
        r["candidate"]["bytes"].as_i64().unwrap() - r["baseline"]["bytes"].as_i64().unwrap()
    );
    assert!(
        d.run(
            &["compare", "old.apk", "new.apk", "--format", "markdown"],
            0
        )
        .contains("موسيقى")
    );
}

#[test]
fn f_ownership_needs_both_digests_and_unique_evidence() {
    let d = Demo::new();
    let unknown = d.json(PAIR, 1);
    let row = unknown["comparison"]["ownership"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["path"] == VOICE)
        .unwrap();
    assert_eq!(row["status"], "unknown");
    assert_eq!(row["build"], "baseline");
    let mut map = json!({"schema_version":1,"mappings":[{"path":VOICE,"component":"org.test:voice","version":"1.0"}]});
    let check = |m: &Value, status: &str| {
        d.write("map.json", m);
        let r = d.json(&[PAIR, &["--ownership", "map.json"]].concat(), 1);
        let own = r["comparison"]["ownership"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["path"] == VOICE)
            .unwrap();
        assert_eq!(own["status"], status);
        if status == "verified" {
            assert_eq!(own["component"], "org.test:voice")
        } else {
            assert!(own["component"].is_null())
        }
    };
    check(&map, "possible");
    map["mappings"][0]["entry_sha256"] = row["entry_sha256"].clone();
    map["mappings"][0]["artifact_sha256"] = json!("0".repeat(64));
    check(&map, "possible");
    map["mappings"][0]["artifact_sha256"] = row["artifact_sha256"].clone();
    check(&map, "verified");
    let mut other = map["mappings"][0].clone();
    other["component"] = json!("org.test:other");
    map["mappings"].as_array_mut().unwrap().push(other);
    check(&map, "possible");
}

#[test]
fn g_fix_classification_does_not_hide_regressions() {
    let d = Demo::new();
    let verify = |fix: &str, exit: i32| {
        d.json(
            &[
                "verify",
                "good.apk",
                "broken.apk",
                fix,
                "--policy",
                "policy.json",
            ],
            exit,
        )
    };
    assert_eq!(
        verify("fixed.apk", 0)["verification"]["changes"][0]["state"],
        "resolved"
    );
    assert_eq!(
        verify("broken.apk", 1)["verification"]["changes"][0]["state"],
        "persistent"
    );
    d.apk(
        "new.apk",
        23,
        &[VOICE, "lib/arm64-v8a/libcore.so", "lib/x86_64/libvoice.so"],
    );
    let r = verify("new.apk", 1);
    let states = &r["verification"]["changes"];
    assert_eq!(states[0]["state"], "resolved");
    assert_eq!(states[1]["state"], "newly_introduced");
    assert_eq!(states[1]["finding"]["abi"], "arm64-v8a");
    d.apk(
        "dropped.apk",
        23,
        &["lib/arm64-v8a/libvoice.so", "lib/x86_64/libvoice.so"],
    );
    let dropped = verify("dropped.apk", 1);
    assert_eq!(dropped["verification"]["changes"][0]["state"], "unverified");
    assert_eq!(
        dropped["verification"]["changes"][1]["finding"]["id"],
        "SUPPORT_LOST"
    );
}

#[test]
fn h_k_fail_closed_and_preserve_confirmed_findings() {
    let d = Demo::new();
    let path = d.dir.join("invalid.apk");
    for entry in [
        "../unsafe",
        "assets//file",
        "/absolute",
        "assets/\u{202e}txt",
    ] {
        d.apk("invalid.apk", 23, &[entry]);
        let bytes = fs::read(&path).unwrap();
        d.run(&["inspect", "invalid.apk"], 2);
        assert_eq!(bytes, fs::read(&path).unwrap());
    }
    fs::write(&path, b"not an APK").unwrap();
    d.run(&["compare", "good.apk", "invalid.apk"], 2);
    package(&path, "other.example", 23, &[]);
    d.run(&["compare", "good.apk", "invalid.apk"], 2);
    for invalid in [
        json!({"schema_version":2}),
        json!({"schema_version":1,"libaries":[]}),
        json!({"schema_version":1,"max_download_growth_bytes":-1}),
    ] {
        d.write("policy.json", &invalid);
        d.run(PAIR, 2);
    }
    d.write(
        "policy.json",
        &json!({"schema_version":1,"max_download_growth_bytes":10,
        "libraries":[{"name":"libvoice.so","module":"base","required":true}]}),
    );
    let incomplete = d.json(PAIR, 2);
    assert_eq!(incomplete["status"], "incomplete");
    for rule in ["EVIDENCE_MISSING", "NATIVE_MISSING"] {
        assert!(
            incomplete["comparison"]["findings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v["id"] == rule)
        );
    }
}

#[test]
fn schemas_validate_live_outputs_and_examples() {
    let d = Demo::new();
    let validate = |name: &str, v: &Value| {
        let schema: Value = serde_json::from_str(&d.run(&["schema", name], 0)).unwrap();
        jsonschema::validator_for(&schema)
            .unwrap()
            .validate(v)
            .unwrap();
    };
    validate("report", &d.json(PAIR, 1));
    validate(
        "report",
        &d.json(
            &[
                "verify",
                "good.apk",
                "broken.apk",
                "fixed.apk",
                "--policy",
                "policy.json",
            ],
            0,
        ),
    );
    validate("inspect", &d.json(&["inspect", "good.apk"], 0));
    validate(
        "policy",
        &serde_json::from_slice(&fs::read(d.dir.join("policy.json")).unwrap()).unwrap(),
    );
    validate("ownership", &json!({"schema_version":1,"mappings":[]}));
    for item in fs::read_dir("examples/devices").unwrap() {
        validate(
            "device",
            &serde_json::from_slice(&fs::read(item.unwrap().path()).unwrap()).unwrap(),
        );
    }
    validate(
        "policy",
        &serde_json::from_slice(&fs::read("examples/android/policy.json").unwrap()).unwrap(),
    );
}
