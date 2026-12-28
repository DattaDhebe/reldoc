use super::*;
use crate::{Request, analyze, delivery, demo};
use std::{fs, sync::atomic::AtomicBool};

#[test]
fn only_renderer_supplied_isolates_survive_inline_data() {
    let name = "صوت [試験]\u{2069}\u{202e}\n<script>.apk";
    for locale in ["en", "ES_mx", "ar-EG"] {
        for md in [false, true] {
            let escaped = Display::new(locale, md).data(name);
            assert!(escaped.starts_with("\u{2066}صوت "));
            assert!(escaped.ends_with("apk\u{2069}"));
            assert_eq!(escaped.matches('\u{2069}').count(), 1);
            assert!(!escaped.contains(['\u{202e}', '\n']));
            assert!(escaped.contains(r"\u{2069}\u{202e}\u{a}"));
            if md {
                assert!(escaped.contains(r"\[試験\]"));
                assert!(escaped.contains(r"\<script\>\.apk"));
            }
        }
    }
}

#[test]
fn regional_reports_translate_evidence_and_preserve_device_preferences() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    demo::create(dir).unwrap();
    let profile = dir.join("هاتف 試験 2.json");
    fs::write(
        &profile,
        r#"{
        "sdkVersion": 30, "screenDensity": 320,
        "supportedAbis": ["armeabi-v7a", "arm64-v8a"],
        "supportedLocales": ["es-419", "ar-EG", "zh-Hant-TW"]
    }"#,
    )
    .unwrap();
    let policy = dir.join("policy.json");
    fs::write(
        &policy,
        r#"{
        "schema_version": 1, "max_download_growth_bytes": 99, "required_profiles": ["absent"],
        "libraries": [{"module":"base", "name":"libvoice.so", "required":true}]
    }"#,
    )
    .unwrap();
    for (locale, status, transition, limit) in [
        (
            "es-MX",
            "incompleto",
            "presente → ausente",
            "Límite 99 bytes",
        ),
        (
            "AR_eg",
            "غير مكتمل",
            "من موجودة إلى مفقودة",
            "حد الزيادة 99 بايت",
        ),
    ] {
        let req = Request {
            baseline: dir.join("good.apk"),
            candidate: dir.join("broken.apk"),
            devices: Some(profile.clone()),
            policy: Some(policy.clone()),
            locale: locale.into(),
            ..Default::default()
        };
        let report = analyze(&req, &delivery::Tools::default(), &AtomicBool::new(false)).unwrap();
        let before = serde_json::to_vec(&report).unwrap();
        assert_eq!(report.exit_code, 2);
        assert!(report.comparison.errors[0].contains("A download budget"));
        for output in [text(&report), markdown(&report), summary(&report)] {
            assert!(output.contains(status));
            assert!(output.contains("NATIVE_MISSING"));
            assert!(output.contains("EVIDENCE_MISSING"));
            assert!(output.contains("\u{2066}هاتف 試験 2\u{2069}"));
            assert!(!output.contains("A download budget"));
            assert_eq!(
                output.matches('\u{2066}').count(),
                output.matches('\u{2069}').count()
            );
        }
        for output in [text(&report), markdown(&report)] {
            assert!(output.contains(transition));
            assert!(output.contains(limit));
            assert!(output.contains("armeabi-v7a, arm64-v8a"));
            assert!(output.contains("es-419, ar-EG, zh-Hant-TW"));
        }
        if report.locale == "ar" {
            for output in [text(&report), markdown(&report), summary(&report)] {
                assert!(output.contains("\u{2066}--devices\u{2069}"));
            }
            assert!(text(&report).contains("\u{2066}.json\u{2069}"));
            assert!(summary(&report).contains("\u{2066}.json\u{2069}"));
            assert!(markdown(&report).contains("\u{2066}\\.json\u{2069}"));
            assert!(
                !std::str::from_utf8(&before)
                    .unwrap()
                    .contains(['\u{2066}', '\u{2069}'])
            );
        }
        assert_eq!(before, serde_json::to_vec(&report).unwrap());
    }
}

#[test]
fn split_names_and_byte_range_are_kept_in_order() {
    let observation_row = Observation {
        status: "supported".into(),
        abi: Some("arm64-v8a".into()),
        modules: vec!["base".into()],
        unknown_modules: vec![],
        splits: vec!["base-master.apk".into(), "صوت-1.apk".into()],
        download: Some(delivery::Range { min: 42, max: 500 }),
        tool_version: Some(delivery::VERSION.into()),
        reason: None,
    };
    let ar = observation(&observation_row, Display::new("ar-SA", false));
    assert!(ar.contains("\u{2066}42–500\u{2069} بايت"));
    assert!(ar.contains("\u{2066}base-master.apk, صوت-1.apk\u{2069}"));
    assert!(ar.contains(delivery::VERSION));
    assert_eq!(
        observation(&observation_row, Display::new("unknown", true)),
        observation(&observation_row, Display::new("en", true))
    );
}

#[test]
fn arabic_prose_isolates_inline_switches_and_preserves_extensions() {
    for flag in [
        "--locale",
        "--format",
        "--policy",
        "--ownership",
        "--flutter",
        "--deny-warnings",
        "--bundletool",
    ] {
        assert_eq!(
            inline_prose("ar", &format!("استخدم {flag}.")),
            format!("استخدم \u{2066}{flag}\u{2069}.")
        );
    }
    let prose = "استخدم --devices. راجع .json وملف input.json ثم reldoc doctor --mode aab-device.";
    assert_eq!(
        inline_prose("ar-EG", prose),
        "استخدم \u{2066}--devices\u{2069}. راجع \u{2066}.json\u{2069} وملف input.json ثم \u{2066}reldoc doctor --mode aab-device\u{2069}."
    );
    for locale in ["en", "es-MX"] {
        assert_eq!(inline_prose(locale, prose), prose);
    }
    assert_eq!(
        inline_prose("ar", "--devices\u{2069}"),
        "\u{2066}--devices\u{2069}\\u{2069}"
    );
}

#[test]
fn arabic_download_evidence_keeps_the_unit_outside_the_inequality() {
    let finding = crate::Finding {
        id: "DOWNLOAD_GROWTH".into(),
        severity: "error".into(),
        profile: "arm64-ar".into(),
        module: "base".into(),
        abi: "arm64-v8a".into(),
        path: String::new(),
        baseline: "5729".into(),
        candidate: "72125".into(),
        message: String::new(),
        evidence: "get-size total: 66396 bytes > 65536 bytes".into(),
        next_step: String::new(),
        test: String::new(),
    };
    assert_eq!(
        Display::new("ar", false).evidence(&finding),
        "\u{2066}get-size total: 66396 > 65536\u{2069} بايت"
    );
    assert_eq!(
        Display::new("ar", true).evidence(&finding),
        "\u{2066}get-size total: 66396 \\> 65536\u{2069} بايت"
    );
    for locale in ["en", "es"] {
        assert_eq!(
            Display::new(locale, false).evidence(&finding),
            finding.evidence
        );
    }
}
