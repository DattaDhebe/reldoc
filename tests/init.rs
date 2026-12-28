//! M. Exercise the installed CLI, then consume the generated configuration.
use serde_json::Value;
use std::{fs, path::Path, process::Command};

const BIN: &str = env!("CARGO_BIN_EXE_reldoc");

fn run(root: &Path, args: &[&str], expected: i32) -> String {
    let output = Command::new(BIN)
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(expected),
        "{args:?} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(if expected == 2 {
        output.stderr
    } else {
        output.stdout
    })
    .unwrap();
    assert!(!text.contains(root.to_str().unwrap()));
    text
}

#[test]
fn localized_help_setup_and_errors_keep_copyable_tokens() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    for (language, help, failure) in [
        ("AR_eg", "أمثلة", "تعذّر"),
        ("es-419", "ejemplo", "No se pudo"),
    ] {
        let language_args = ["--locale", language];
        for cmd in ["init", "doctor", "inspect", "verify", "compare"] {
            let text = run(root, &[cmd, "--help", "--locale", language], 0);
            assert!(
                text.contains(help) && text.contains(cmd) && text.contains("--devices"),
                "{text}"
            );
        }
        let dirname = format!("تهيئة {language} 試験");
        let first = [&language_args[..], &["init", "--out", &dirname]].concat();
        let msg = run(root, &first, 0);
        assert!(msg.contains("required_profiles") && msg.contains("libvoice.so"));
        assert!(run(root, &first, 2).contains(failure));
        let missing = run(
            root,
            &["inspect", "private-file.apk", "--locale", language],
            2,
        );
        assert!(
            !missing.contains("private-file") && missing.contains("APK") && missing.contains("AAB")
        );
        let usage = run(root, &["compare", "--locale", language], 2);
        assert!(usage.contains("BASELINE") && usage.contains("CANDIDATE"));
        let inspect = run(root, &["inspect", "--locale", language], 2);
        assert!(
            inspect.contains("<FILE>") && inspect.contains(" inspect "),
            "{inspect}"
        );
        let bad = run(
            root,
            &["doctor", "--mode", "invalid", "--locale", language],
            2,
        );
        assert!(
            bad.contains("--mode") && bad.contains("aab-device") && bad.contains("apk"),
            "{bad}"
        );
        let extra = run(
            root,
            &["--locale", language, "init", "--unknown=private"],
            2,
        );
        assert!(
            extra.contains("--unknown") && !extra.contains("private"),
            "{extra}"
        );
        let diagnostics = if language == "AR_eg" {
            ["مفقودة", "القيم المسموح بها", "غير معروف"]
        } else {
            ["obligatorios", "Valores permitidos", "desconocido"]
        };
        for (output, label) in [inspect, bad, extra].iter().zip(diagnostics) {
            assert!(
                output.contains(label) && output.contains("--help"),
                "{output}"
            );
        }
    }
    let unsupported = run(
        root,
        &["inspect", "missing.apk", "--locale", "arbitrary"],
        2,
    );
    assert_eq!(unsupported, run(root, &["inspect", "missing.apk"], 2));
}

#[test]
fn m_new_project_is_editable_localized_and_usable() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("試験 builds/نسخة ٢");
    fs::create_dir_all(&root).unwrap();
    let args = ["init", "--out", "proyecto móvil", "--locale", "es-MX"];
    let config = root.join("proyecto móvil");
    let msg = run(&root, &args, 0);
    assert!(msg.contains("ejemplos") && msg.contains("required_profiles"));
    assert_eq!(fs::read_dir(&config).unwrap().count(), 3);
    let templates = |kind: &str| {
        let schema: Value = serde_json::from_str(&run(&root, &["schema", kind], 0)).unwrap();
        jsonschema::validator_for(&schema).unwrap()
    };
    let devices = templates("device");
    let policy = templates("policy");
    let read = |path| serde_json::from_slice::<Value>(&fs::read(path).unwrap()).unwrap();
    assert_eq!(fs::read_dir(config.join("devices")).unwrap().count(), 4);
    for item in fs::read_dir(config.join("devices")).unwrap() {
        devices.validate(&read(item.unwrap().path())).unwrap();
    }
    run(&root, &["demo", "--out", "app"], 0);
    for name in ["android.json", "flutter.json"] {
        policy.validate(&read(config.join(name))).unwrap();
        let compare = |candidate, code| -> Value {
            serde_json::from_str(&run(
                &config,
                &[
                    "compare",
                    "../app/good.apk",
                    candidate,
                    "--policy",
                    name,
                    "--devices",
                    "devices",
                    "--format",
                    "json",
                    "--locale",
                    "es",
                ],
                code,
            ))
            .unwrap()
        };
        let android = name == "android.json";
        // The demo is deliberately not a Flutter APK. Enabling the preset
        // should report both absent Flutter libraries for each profile.
        let result = compare("../app/good.apk", if android { 0 } else { 1 });
        let c = &result["comparison"];
        assert_eq!(c["devices"].as_array().unwrap().len(), 4);
        assert_eq!(
            c["libraries"].as_array().unwrap().len(),
            if android { 4 } else { 8 }
        );
        if android {
            let report = compare("../app/broken.apk", 1);
            assert_eq!(report["comparison"]["findings"][0]["profile"], "armv7-es");
            assert_eq!(report["comparison"]["findings"][0]["id"], "NATIVE_MISSING");
        } else {
            assert_eq!(c["findings"].as_array().unwrap().len(), 8);
            assert!(
                c["findings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|f| f["id"] == "NATIVE_MISSING")
            );
        }
    }
    fs::write(config.join("android.json"), "edited").unwrap();
    let msg = run(&root, &args, 2);
    assert!(msg.contains("vacía"));
    assert_eq!(fs::read(config.join("android.json")).unwrap(), b"edited");
}

#[test]
fn m_no_partial_setup_in_occupied_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::write(root.join("notes"), b"keep").unwrap();
    for name in [".", "notes", ""] {
        run(root, &["init", "--out", name], 2);
    }
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    assert_eq!(fs::read(root.join("notes")).unwrap(), b"keep");
    fs::create_dir(root.join("empty")).unwrap();
    let text = run(root, &["init", "--out", "empty", "--locale", "fr"], 0);
    assert!(text.contains("examples"));
}

#[cfg(unix)]
#[test]
fn m_rejects_link_destination() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("original")).unwrap();
    std::os::unix::fs::symlink(root.join("original"), root.join("link")).unwrap();
    run(root, &["init", "--out", "link"], 2);
    assert_eq!(fs::read_dir(root.join("original")).unwrap().count(), 0);
}
