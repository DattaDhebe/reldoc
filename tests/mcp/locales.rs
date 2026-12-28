//! The CLI and a single live MCP session must agree even as the display
//! language changes between requests. Device languages are independent.
use super::*;

const PHONE: &str = "ARM هاتف ١";
const TABLET: &str = "جهاز ARM ٢";
const CONTROL: &str = "試験 arm64";
const VOICE: &str = "lib/armeabi-v7a/libvoice.so";
const FIRST: &str = "assets/Audio نسخة ٢.txt";
const LAST: &str = "assets/صوت español.txt";

fn fixture(root: &Path) -> Value {
    demo(root);
    let mut input = args();
    input["candidate"] = json!("نسخة beta ٢.apk");
    input["devices"] = json!("أجهزة Android");
    let dir = root.join(input["devices"].as_str().unwrap());
    fs::create_dir(&dir).unwrap();
    // Create peers out of order. Both ABIs exist, so sorting either preference
    // list would silently change which devices lose the library.
    for name in [CONTROL, TABLET, PHONE] {
        let abis = if name == CONTROL {
            ["arm64-v8a", "armeabi-v7a"]
        } else {
            ["armeabi-v7a", "arm64-v8a"]
        };
        let profile = json!({
            "supportedAbis": abis, "supportedLocales": ["zh-Hant-TW","es-419","ar-EG"],
            "screenDensity": 320, "sdkVersion": 28
        });
        fs::write(dir.join(format!("{name}.json")), profile.to_string()).unwrap();
    }
    // Force an exact tie in the size ranking, in reverse filename order.
    let bytes = fs::read(root.join("broken.apk")).unwrap();
    let mut zip = zip::ZipWriter::new_append(std::io::Cursor::new(bytes)).unwrap();
    for path in [LAST, FIRST] {
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file(path, options).unwrap();
        zip.write_all(b"1234567").unwrap();
    }
    fs::write(
        root.join(input["candidate"].as_str().unwrap()),
        zip.finish().unwrap().into_inner(),
    )
    .unwrap();
    input
}

// Compare the entire ordered report. Only replace human copy in actual
// findings. In particular, preserve the exact evidence, paths and numbers.
pub(super) fn assert_translation(en: &Value, mut translated: Value, language: &str) {
    assert_eq!(en["locale"], "en");
    assert_eq!(translated["locale"], language);
    translated["locale"] = json!("en");
    for path in [
        "/comparison/findings",
        "/verification/comparison/findings",
        "/verification/changes",
    ] {
        let Some(rows) = translated.pointer_mut(path) else {
            continue;
        };
        for (i, row) in rows.as_array_mut().unwrap().iter_mut().enumerate() {
            let original = &en.pointer(path).unwrap()[i];
            let (source, finding) = if path == "/verification/changes" {
                (&original["finding"], &mut row["finding"])
            } else {
                (original, row)
            };
            for key in ["message", "next_step", "test"] {
                let mut text = finding[key].as_str().unwrap();
                let mut original = source[key].as_str().unwrap();
                if key == "test" {
                    let (target, copy) = text.rsplit_once(" — ").unwrap();
                    let (en_target, en_copy) = original.rsplit_once(" — ").unwrap();
                    assert_eq!(target, en_target);
                    (text, original) = (copy, en_copy);
                }
                assert!(!text.trim().is_empty());
                assert_ne!(text, original, "{language} {path} {key}");
                if language == "ar" {
                    assert!(text.chars().any(|c| ('ا'..='ي').contains(&c)), "{text}");
                }
                finding[key] = source[key].clone();
            }
        }
    }
    assert_eq!(translated, *en, "{language}");
}

#[test]
fn all_eight_tools_match_cli_across_display_languages() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("試験 builds/نسخة ٢");
    let mut pair = fixture(&root);
    let mut client = Client::connect(&root);
    let listed = client.request("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 8);
    let mut run = |tag: &str| {
        pair["locale"] = json!(tag);
        let (compare, verify) = assert_demo_tools(&mut client, &root, tools, &pair, "fixed.apk");
        assert_eq!(compare["status"], "fail");
        assert_eq!(verify["status"], "pass");
        assert_eq!(compare["comparison"], verify["comparison"]);
        let c = &compare["comparison"];
        for (i, name) in [PHONE, TABLET, CONTROL].iter().enumerate() {
            let d = &c["devices"][i];
            assert_eq!(d["profile"], *name);
            assert_eq!(
                d["supported_locales"],
                json!(["zh-Hant-TW", "es-419", "ar-EG"])
            );
            let abis = if *name == CONTROL {
                json!(["arm64-v8a", "armeabi-v7a"])
            } else {
                json!(["armeabi-v7a", "arm64-v8a"])
            };
            assert_eq!(d["supported_abis"], abis);
            for side in ["baseline", "candidate"] {
                assert_eq!(d[side]["abi"], abis[0]);
                assert_eq!(d[side]["splits"], json!(["standalone.apk"]));
            }
        }
        assert_eq!(c["findings"].as_array().unwrap().len(), 2);
        let changes = verify["verification"]["changes"].as_array().unwrap();
        assert_eq!(changes.len(), 2);
        for (i, name) in [PHONE, TABLET].iter().enumerate() {
            let f = &c["findings"][i];
            assert_eq!(f["profile"], *name);
            assert_eq!(f["id"], "NATIVE_MISSING");
            assert_eq!(f["path"], VOICE);
            assert_eq!(f["evidence"], format!("base / {VOICE} | standalone.apk"));
            assert!(f["test"].as_str().unwrap().contains(VOICE));
            assert_eq!(changes[i]["finding"], *f);
            assert_eq!(changes[i]["state"], "resolved");
        }
        for (side, file) in [
            ("baseline", "good.apk"),
            ("candidate", pair["candidate"].as_str().unwrap()),
            ("fix", "fixed.apk"),
        ] {
            assert_eq!(
                verify[side]["bytes"],
                fs::metadata(root.join(file)).unwrap().len()
            );
        }
        let sizes = &c["sizes"];
        assert_eq!(
            sizes["archive_delta"],
            compare["candidate"]["bytes"].as_i64().unwrap()
                - compare["baseline"]["bytes"].as_i64().unwrap()
        );
        let entries = sizes["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0]["path"], VOICE);
        for (entry, path) in entries[1..].iter().zip([FIRST, LAST]) {
            assert_eq!(entry["path"], path);
            assert_eq!(entry["compressed_delta"], 7);
            assert_eq!(entry["uncompressed_delta"], 7);
        }
        (compare, verify)
    };
    let (compare, verify) = run("en");
    let spanish = run("es-MX");
    let arabic = run("ar-EG");
    assert_eq!(run("AR_SA"), arabic);
    let fallback = run("ja-JP");
    assert_eq!(fallback.0, compare);
    assert_eq!(fallback.1, verify);
    for (language, (pair, triple)) in [("es", spanish), ("ar", arabic)] {
        assert_translation(&compare, pair, language);
        assert_translation(&verify, triple, language);
    }
    client.finish();
}

#[test]
fn missing_profile_keeps_confirmed_failure_and_unverified_state() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let mut input = fixture(root);
    let mut policy: Value =
        serde_json::from_slice(&fs::read(root.join("policy.json")).unwrap()).unwrap();
    policy["required_profiles"] = json!([PHONE, "هاتف ٣ missing"]);
    fs::write(root.join("policy.json"), policy.to_string()).unwrap();
    input["fix"] = json!("fixed.apk");
    let mut client = Client::connect(root);
    let mut run = |tag: &str| {
        input["locale"] = json!(tag);
        coverage::compare_wire(&mut client, root, Command::new(BIN), &input, 2)
    };
    let en = run("en");
    assert_eq!(en["status"], "incomplete");
    let changes = &en["verification"]["changes"];
    assert_eq!(changes[0]["finding"]["path"], VOICE);
    assert_eq!(changes[0]["state"], "resolved");
    assert_eq!(changes[2]["finding"]["profile"], "هاتف ٣ missing");
    assert_eq!(changes[2]["finding"]["id"], "EVIDENCE_MISSING");
    assert_eq!(changes[2]["state"], "unverified");
    assert_translation(&en, run("es-MX"), "es");
    assert_translation(&en, run("ar-EG"), "ar");
    assert_eq!(run("ja-JP"), en);
    client.finish();
}

#[test]
fn invalid_policy_is_localized_on_both_interfaces() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    demo(root);
    fs::write(root.join("policy.json"), "{").unwrap();
    let mut client = Client::connect(root);
    let mut run = |tag: &str| {
        let mut input = args();
        input["locale"] = json!(tag);
        let out = analysis_command(root, Command::new(BIN), &input)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        let cli = String::from_utf8(out.stderr).unwrap();
        let response = client.call("compare_builds", &input);
        assert_eq!(response["result"]["isError"], true);
        let mcp = response["result"]["content"][0]["text"].as_str().unwrap();
        for text in [cli.as_str(), mcp] {
            assert!(
                text.contains("JSON") && text.contains("reldoc schema policy"),
                "{text}"
            );
            assert!(!text.contains(root.to_str().unwrap()));
            if tag == "ar-EG" {
                assert!(text.chars().any(|c| ('ا'..='ي').contains(&c)), "{text}");
            }
        }
        [cli, mcp.to_owned()]
    };
    let en = run("en");
    let es = run("es-MX");
    let ar = run("ar-EG");
    assert_eq!(run("ja-JP"), en);
    for i in 0..2 {
        assert_ne!(es[i], en[i]);
        assert_ne!(ar[i], en[i]);
        assert_ne!(es[i], ar[i]);
    }
    client.finish();
}
