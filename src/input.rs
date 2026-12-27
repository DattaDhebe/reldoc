use anyhow::{Context, Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::Read,
    path::Path,
};

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Device {
    #[serde(skip)]
    pub name: String,
    #[schemars(length(min = 1, max = 16))]
    pub supported_abis: Vec<String>,
    #[schemars(length(min = 1, max = 64))]
    pub supported_locales: Vec<String>,
    #[schemars(range(min = 1, max = 10000))]
    pub screen_density: u32,
    #[schemars(range(min = 1, max = 1000))]
    pub sdk_version: u32,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    #[schemars(range(min = 1, max = 1))]
    pub schema_version: u32,
    #[serde(default)]
    #[schemars(length(max = 128))]
    pub libraries: Vec<Requirement>,
    /// Case-sensitive device JSON filename stems that the release must support.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(
        length(max = 64),
        extend("uniqueItems" = true, "default" = []),
        inner(
            length(min = 1, max = 256),
            regex(pattern = r"^(?!\.{1,2}$)(?!\s*$)[^/\\:\u0000-\u001f\u007f-\u009f\u061c\u200e\u200f\u2028-\u202e\u2066-\u2069]+$")
        )
    )]
    pub required_profiles: Vec<String>,
    #[serde(default)]
    pub max_download_growth_bytes: Option<u64>,
    #[serde(default)]
    pub flutter: bool,
    #[serde(default)]
    pub deny_warnings: bool,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Requirement {
    #[schemars(length(min = 1, max = 128))]
    pub module: String,
    #[schemars(
        length(min = 1, max = 128),
        regex(pattern = "^[A-Za-z0-9_+.\\-]+[.]so$")
    )]
    pub name: String,
    /// Empty applies to all selected architectures.
    #[serde(default)]
    #[schemars(length(max = 16))]
    pub abis: Vec<String>,
    pub required: bool,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ownership {
    #[schemars(range(min = 1, max = 1))]
    pub schema_version: u32,
    #[schemars(length(max = 4096))]
    pub mappings: Vec<Mapping>,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub path: String,
    pub component: String,
    pub version: String,
    pub artifact_sha256: Option<String>,
    pub entry_sha256: Option<String>,
}

fn json<T: DeserializeOwned>(path: &Path, limit: u64) -> Result<T> {
    ensure!(path.is_file(), "expected a regular file");
    let mut bytes = Vec::new();
    File::open(path)?.take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "file too large");
    Ok(serde_json::from_slice(
        bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes),
    )?)
}

fn simple(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && !matches!(value, "." | "..")
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
}
pub(crate) fn displayable(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 256
        && !s.chars().any(|c| {
            c.is_control()
                || matches!(c,'\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' |'/'|'\\')
        })
}
fn valid_abis(values: &[String]) -> bool {
    values.len() <= 16
        && values.iter().all(|v| simple(v))
        && values.iter().collect::<BTreeSet<_>>().len() == values.len()
}
fn language(tag: &str) -> bool {
    // Check subtag syntax without translating, reordering or consulting
    // a registry. Keep private-use tags and grandfathered i-* forms.
    let mut parts = tag.split('-');
    let primary = parts.next().unwrap_or_default();
    let special = primary.eq_ignore_ascii_case("x") || primary.eq_ignore_ascii_case("i");
    tag.len() <= 128
        && (if special {
            tag.contains('-')
        } else {
            (2..=8).contains(&primary.len())
        })
        && primary.bytes().all(|b| b.is_ascii_alphabetic())
        && parts.all(|v| (1..=8).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric()))
}
fn device(path: &Path) -> Result<Device> {
    let d: Device = json(path, 65536).context(
        "Invalid device JSON. Supply supportedAbis, supportedLocales, screenDensity and sdkVersion (64 KiB maximum)",
    )?;
    ensure!(
        valid_abis(&d.supported_abis)
            && !d.supported_abis.is_empty()
            && (1..=64).contains(&d.supported_locales.len())
            && d.supported_locales.iter().all(|s| language(s))
            && (1..=10000).contains(&d.screen_density)
            && (1..=1000).contains(&d.sdk_version),
        "Invalid device values. Check ordered ABI and BCP 47 lists, SDK and density"
    );
    Ok(d)
}

pub(crate) fn devices(path: &Path, required: &[String]) -> Result<Vec<Device>> {
    let mut paths = Vec::new();
    if path.is_dir() {
        let entries = match fs::read_dir(path) {
            Err(_) if !required.is_empty() => return Ok(Vec::new()),
            result => result.context("Cannot read device directory")?,
        };
        for entry in entries {
            let p = entry.context("Cannot read device profile")?.path();
            if p.extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("json"))
            {
                ensure!(paths.len() < 64, "Use at most 64 device profiles");
                paths.push(p);
            }
        }
        paths.sort();
    } else if required.is_empty() || path.exists() {
        paths.push(path.to_owned())
    }
    ensure!(
        !paths.is_empty() || !required.is_empty(),
        "No JSON device profiles found"
    );
    let mut names = BTreeSet::new();
    let mut profiles = Vec::new();
    for p in paths {
        let name = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_owned();
        ensure!(
            displayable(&name) && names.insert(name.clone()),
            "Invalid or duplicate device profile name"
        );
        // The engine reports each missing required name as incomplete. Keep
        // checking its peers so a bad profile cannot hide a confirmed blocker.
        let mut d = match device(&p) {
            Err(_) if required.contains(&name) => continue,
            result => result?,
        };
        d.name = name;
        profiles.push(d);
    }
    Ok(profiles)
}

impl Policy {
    pub(crate) fn load(path: Option<&Path>, flutter: bool) -> Result<Self> {
        let mut p: Self = match path {
            Some(path) => json(path, 1048576)
                .context("Invalid policy JSON. See reldoc schema policy (1 MiB maximum)")?,
            None => Self {
                schema_version: 1,
                libraries: Vec::new(),
                required_profiles: Vec::new(),
                max_download_growth_bytes: None,
                flutter: false,
                deny_warnings: false,
            },
        };
        ensure!(
            p.schema_version == 1 && p.libraries.len() <= 128,
            "Use policy schema_version 1 with at most 128 libraries"
        );
        let mut names = BTreeSet::new();
        ensure!(
            p.required_profiles.len() <= 64
                && p.required_profiles.iter().all(|name| {
                    displayable(name)
                        && !name.trim().is_empty()
                        && !matches!(name.as_str(), "." | "..")
                        && !name.contains([
                            ':', '\u{061c}', '\u{200e}', '\u{200f}', '\u{2028}', '\u{2029}',
                        ])
                        && names.insert(name)
                }),
            "Use at most 64 unique device filename stems in required_profiles (1–256 UTF-8 bytes each)"
        );
        ensure!(
            p.max_download_growth_bytes
                .is_none_or(|n| n <= i64::MAX as u64),
            "Budget exceeds i64 range"
        );
        if p.flutter || flutter {
            for name in ["libapp.so", "libflutter.so"] {
                if let Some(r) = p
                    .libraries
                    .iter()
                    .find(|r| r.name == name && r.module == "base")
                {
                    ensure!(
                        r.required && r.abis.is_empty(),
                        "Conflicting Flutter preset. Remove the preset for per-ABI overrides"
                    );
                } else {
                    p.libraries.push(Requirement {
                        module: "base".into(),
                        name: name.into(),
                        abis: vec![],
                        required: true,
                    });
                }
            }
        }
        for (i, r) in p.libraries.iter().enumerate() {
            ensure!(
                simple(&r.module)
                    && simple(&r.name)
                    && r.name.len() > 3
                    && r.name.ends_with(".so")
                    && valid_abis(&r.abis),
                "Invalid library name, module or ABI in policy"
            );
            ensure!(
                !p.libraries[..i].iter().any(|q| q.module == r.module
                    && q.name == r.name
                    && (q.abis.is_empty()
                        || r.abis.is_empty()
                        || r.abis.iter().any(|abi| q.abis.contains(abi)))),
                "Overlapping library requirements"
            );
        }
        Ok(p)
    }
}

impl Ownership {
    pub(crate) fn load(path: Option<&Path>) -> Result<Self> {
        let Some(path) = path else {
            return Ok(Self {
                schema_version: 1,
                mappings: vec![],
            });
        };
        let map: Self = json(path, 1048576)
            .context("Invalid ownership JSON. See reldoc schema ownership (1 MiB maximum)")?;
        ensure!(
            map.schema_version == 1 && map.mappings.len() <= 4096,
            "Use ownership schema_version 1 with at most 4096 mappings"
        );
        for m in &map.mappings {
            ensure!(
                displayable(&m.component)
                    && displayable(&m.version)
                    && m.path.len() <= 1024
                    && m.path
                        .split('/')
                        .all(|p| displayable(p) && !matches!(p, "." | "..") && !p.contains(':')),
                "Invalid ownership path, component or version"
            );
            for hash in [&m.entry_sha256, &m.artifact_sha256].into_iter().flatten() {
                ensure!(
                    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
                    "Expected a 64-digit SHA-256"
                );
            }
        }
        Ok(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn required_profile_names_are_optional_unique_and_case_sensitive() {
        let schema = serde_json::to_value(schemars::schema_for!(Policy)).unwrap();
        let validator = jsonschema::validator_for(&schema).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("policy.json");
        let load = |value: serde_json::Value, valid: bool| {
            assert_eq!(validator.is_valid(&value), valid, "{value}");
            fs::write(&path, value.to_string()).unwrap();
            let policy = Policy::load(Some(&path), false);
            assert_eq!(policy.is_ok(), valid, "{value}");
            policy.ok()
        };
        let empty = load(json!({"schema_version":1}), true).unwrap();
        assert!(empty.required_profiles.is_empty());
        assert!(
            serde_json::to_value(empty)
                .unwrap()
                .get("required_profiles")
                .is_none()
        );
        let check = |names: serde_json::Value, valid: bool| {
            load(json!({"schema_version":1,"required_profiles":names}), valid)
        };
        check(json!([]), true);
        check(json!(["Phone", "phone", "試験 هاتف", "es.28"]), true);
        let mut names: Vec<_> = (1..=64).map(|i| i.to_string()).collect();
        check(json!(names), true);
        names.push("65".into());
        check(json!(names), false);
        for names in [
            json!(null),
            json!("phone"),
            json!(["phone", "phone"]),
            json!([""]),
            json!([" "]),
            json!(["."]),
            json!([".."]),
            json!(["./phone"]),
            json!(["folder\\phone"]),
            json!(["c:phone"]),
            json!(["line\nbreak"]),
            json!(["a\u{202e}b"]),
            json!(["x".repeat(257)]),
        ] {
            check(names, false);
        }
        // Schema lengths count code points. The engine also bounds UTF-8 bytes.
        fs::write(
            &path,
            json!({"schema_version":1,"required_profiles":["試".repeat(86)]}).to_string(),
        )
        .unwrap();
        assert!(Policy::load(Some(&path), false).is_err());
    }

    #[test]
    fn unavailable_required_file_does_not_hide_other_profiles() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let required = ["arm".to_owned(), "other".to_owned()];
        assert!(devices(path, &[]).is_err());
        assert!(devices(path, &required).unwrap().is_empty());
        fs::write(
            path.join("arm.json"),
            include_bytes!("../examples/devices/armv7-es.json"),
        )
        .unwrap();
        for invalid in [
            "{",
            r#"{"sdkVersion":0,"screenDensity":10,"supportedAbis":["x86"],"supportedLocales":["en"]}"#,
        ] {
            fs::write(path.join("other.json"), invalid).unwrap();
            let profiles = devices(path, &required).unwrap();
            assert_eq!(profiles.len(), 1);
            assert_eq!(profiles[0].name, "arm");
            assert!(devices(path, &[]).is_err());
        }
    }
}
