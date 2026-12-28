//! Setup checks exercise the installed CLI, independently of any release.
use serde_json::Value;
use std::{fs, path::Path, process::Command, sync::LazyLock};

const BIN: &str = env!("CARGO_BIN_EXE_reldoc");
const PRIVATE: &str = "private-path-試験-نسخة";

static SCHEMA: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    let out = Command::new(BIN)
        .args(["schema", "doctor"])
        .output()
        .unwrap();
    assert!(out.status.success());
    jsonschema::validator_for(&serde_json::from_slice(&out.stdout).unwrap()).unwrap()
});

fn doctor(work: &Path, mode: &str) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.current_dir(work)
        .args(["doctor", "--mode", mode])
        .env("NO_COLOR", "1")
        .env_remove("RELDOC_BUNDLETOOL")
        .env_remove("RELDOC_JAVA");
    cmd
}

fn run(cmd: &mut Command, code: i32) -> String {
    let out = cmd.output().unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(code), "{stdout}");
    assert!(out.stderr.is_empty());
    for hidden in [PRIVATE, "\u{1b}", ".p12", "--ks-pass", "--key-pass"] {
        assert!(!stdout.contains(hidden));
    }
    stdout
}

fn json(cmd: &mut Command, code: i32) -> Value {
    let result: Value = serde_json::from_str(&run(cmd.args(["--format", "json"]), code)).unwrap();
    SCHEMA.validate(&result).unwrap();
    assert_eq!(result["schema_version"], 1);
    assert_eq!(result["exit_code"], code);
    assert_eq!(result["ready"], code == 0);
    for key in ["status", "verdict", "comparison", "verification"] {
        assert!(result.get(key).is_none());
    }
    for row in result["checks"].as_array().unwrap() {
        for field in ["id", "message", "next_step"] {
            assert!(!row[field].as_str().unwrap().is_empty());
        }
        if code == 0 {
            assert_eq!(row["status"], "ok");
        }
    }
    result
}

fn check<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .unwrap()
}

#[test]
fn mode_is_required_and_signing_inputs_are_rejected() {
    for args in [
        &["doctor"][..],
        &["doctor", "--mode", "aab"],
        &["doctor", "--mode", "apk", "input.apk"],
        &["doctor", "--mode", "aab-device", "--ks", "unknown.p12"],
    ] {
        let out = Command::new(BIN).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
    for command in ["init", "doctor", "compare", "verify", "mcp"] {
        let help = run(Command::new(BIN).args([command, "--help"]), 0);
        for option in ["--keystore", "--ks", "--key-pass", "--signing-key"] {
            assert!(!help.contains(option));
        }
    }
}

#[test]
fn standalone_needs_no_java_jar_or_scratch_space() {
    let tmp = tempfile::tempdir().unwrap();
    let command = || {
        let mut cli = doctor(tmp.path(), "apk");
        cli.args([
            "--java",
            PRIVATE,
            "--bundletool",
            PRIVATE,
            "--temp-dir",
            PRIVATE,
        ]);
        cli
    };
    let report = json(&mut command(), 0);
    assert_eq!(report["mode"], "apk");
    assert_eq!(report["checks"].as_array().unwrap().len(), 1);
    assert_eq!(check(&report, "APK_READER")["status"], "ok");
    assert!(run(&mut command(), 0).contains("No build was analyzed"));
    let mut invalid = report;
    invalid["exit_code"] = Value::from(1);
    assert!(!SCHEMA.is_valid(&invalid));
    assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
}

#[test]
fn missing_tools_and_changed_jar_are_private_and_localized() {
    let tmp = tempfile::tempdir().unwrap();
    let jar = tmp.path().join(PRIVATE);
    fs::write(&jar, b"wrong digest").unwrap();
    let command = |locale: &str| {
        let mut cli = doctor(tmp.path(), "aab-device");
        cli.args([
            "--java",
            "./missing-java",
            "--bundletool",
            PRIVATE,
            "--temp-dir",
            ".",
            "--locale",
            locale,
        ]);
        cli
    };
    let en = json(&mut command("en"), 2);
    assert_eq!(en["mode"], "aab-device");
    assert_eq!(en, json(&mut command("ja-JP"), 2));
    let es = json(&mut command("es-MX"), 2);
    assert_eq!(es["locale"], "es");
    let ar = json(&mut command("AR_eg"), 2);
    assert_eq!(ar["locale"], "ar");
    let arabic = run(&mut command("ar-SA"), 2);
    assert!(arabic.contains("الإعداد غير مكتمل"));
    let text = run(&mut command("es-419"), 2);
    assert!(text.contains("Configuración incompleta"));
    for (i, (id, status)) in [
        ("TEMP_DIR", "ok"),
        ("JAVA", "error"),
        ("BUNDLETOOL_JAR", "error"),
        ("BUNDLETOOL_VERSION", "skipped"),
        ("AAPT2", "skipped"),
        ("SIGNING_FIXTURE", "ok"),
    ]
    .into_iter()
    .enumerate()
    {
        for report in [&en, &es, &ar] {
            assert_eq!(report["checks"][i]["id"], id);
            assert_eq!(report["checks"][i]["status"], status);
        }
        assert!(text.contains(id));
        for field in ["message", "next_step"] {
            let translated = check(&ar, id)[field].as_str().unwrap();
            assert!(translated.chars().any(|ch| ('ا'..='ي').contains(&ch)));
            assert!(arabic.contains(id));
            if status == "error" {
                assert!(!translated.contains(['\u{2066}', '\u{2069}']));
                assert!(
                    arabic
                        .replace(['\u{2066}', '\u{2069}'], "")
                        .contains(translated)
                );
            }
            assert_ne!(check(&en, id)[field], check(&es, id)[field]);
            if status == "error" {
                assert!(text.contains(check(&es, id)[field].as_str().unwrap()));
            }
        }
    }
    assert!(text.contains("SHA-256"));
    assert!(text.contains("RELDOC_JAVA"));
    assert!(text.contains("RELDOC_BUNDLETOOL"));
    assert_eq!(fs::read(jar).unwrap(), b"wrong digest");
    assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
}

#[test]
fn incompatible_executable_missing_jar_and_invalid_temp_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join(PRIVATE);
    fs::write(&file, b"unchanged").unwrap();
    // Launch our own CLI as a known, trusted executable that is not Java.
    let mut cmd = doctor(tmp.path(), "aab-device");
    let report = json(cmd.args(["--java", BIN]), 2);
    assert_eq!(check(&report, "JAVA")["status"], "error");
    assert!(
        check(&report, "JAVA")["message"]
            .as_str()
            .unwrap()
            .contains("17")
    );
    assert_eq!(check(&report, "BUNDLETOOL_JAR")["status"], "error");
    assert!(
        check(&report, "BUNDLETOOL_JAR")["message"]
            .as_str()
            .unwrap()
            .contains("not found")
    );
    let mut cmd = doctor(tmp.path(), "aab-device");
    let report = json(cmd.args(["--java", BIN, "--temp-dir", PRIVATE]), 2);
    assert_eq!(check(&report, "TEMP_DIR")["status"], "error");
    assert_eq!(check(&report, "JAVA")["status"], "skipped");
    assert_eq!(check(&report, "SIGNING_FIXTURE")["status"], "ok");
    assert_eq!(fs::read(file).unwrap(), b"unchanged");
}

#[test]
#[ignore = "requires JDK 17 and the pinned bundletool JAR. Required in Android CI"]
fn provisioned_aab_setup() {
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join(PRIVATE);
    fs::create_dir(&work).unwrap();
    let command = || {
        let mut cmd = Command::new(BIN);
        cmd.args(["doctor", "--mode", "aab-device", "--temp-dir"])
            .arg(&work);
        cmd
    };
    let ready = json(&mut command(), 0);
    assert_eq!(ready["checks"].as_array().unwrap().len(), 6);
    assert_eq!(check(&ready, "BUNDLETOOL_VERSION")["status"], "ok");
    assert_eq!(check(&ready, "AAPT2")["status"], "ok");
    assert_eq!(fs::read_dir(&work).unwrap().count(), 0);

    let no_java = json(command().arg("--java").arg(work.join("missing")), 2);
    assert_eq!(check(&no_java, "JAVA")["status"], "error");
    assert_eq!(check(&no_java, "BUNDLETOOL_JAR")["status"], "ok");
    assert_eq!(check(&no_java, "BUNDLETOOL_VERSION")["status"], "skipped");

    let wrong_java = json(command().args(["--java", BIN]), 2);
    assert_eq!(check(&wrong_java, "JAVA")["status"], "error");
    assert_eq!(check(&wrong_java, "BUNDLETOOL_JAR")["status"], "ok");
    assert_eq!(
        check(&wrong_java, "BUNDLETOOL_VERSION")["status"],
        "skipped"
    );

    let changed = work.join("changed.jar");
    fs::write(&changed, b"different").unwrap();
    let bad_jar = json(command().arg("--bundletool").arg(&changed), 2);
    assert_eq!(check(&bad_jar, "JAVA")["status"], "ok");
    assert_eq!(check(&bad_jar, "BUNDLETOOL_JAR")["status"], "error");
    assert_eq!(check(&bad_jar, "AAPT2")["status"], "skipped");
    let bad_temp = json(
        Command::new(BIN)
            .args(["doctor", "--mode", "aab-device", "--temp-dir"])
            .arg(&changed),
        2,
    );
    assert_eq!(check(&bad_temp, "TEMP_DIR")["status"], "error");
    assert_eq!(fs::read(changed).unwrap(), b"different");
    assert_eq!(fs::read_dir(work).unwrap().count(), 1);
}
