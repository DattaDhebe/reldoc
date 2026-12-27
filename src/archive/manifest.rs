//! Shared interpretation of the fields used by the APK and AAB readers.
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

pub(super) const ANDROID: &str = "http://schemas.android.com/apk/res/android";
const DIST: &str = "http://schemas.android.com/apk/distribution";

#[derive(Default)]
pub(super) struct Attributes(BTreeMap<String, String>);

impl Attributes {
    pub(super) fn add(&mut self, ns: &str, name: &str, value: &str) -> Result<()> {
        // Ignore application data unrelated to release identity or delivery.
        let supported = match name {
            "package" | "split" | "configForSplit" => ns.is_empty(),
            "onDemand" | "removable" => ns == DIST || ns.is_empty(),
            "value" | "requiredSplitTypes" => ns == DIST || ns == ANDROID || ns.is_empty(),
            "name" | "versionCode" | "versionCodeMajor" | "versionName" | "minSdkVersion"
            | "targetSdkVersion" | "isSplitRequired" | "isFeatureSplit" => {
                ns == ANDROID || ns.is_empty()
            }
            _ => false,
        };
        if supported {
            ensure!(value.len() <= 65_536, "manifest attribute limit exceeded");
            ensure!(
                self.0.insert(name.to_owned(), value.to_owned()).is_none(),
                "duplicate manifest attribute"
            );
        }
        Ok(())
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    fn number(&self, name: &str) -> Result<Option<u32>> {
        self.get(name)
            .map(|text| {
                if let Some(hex) = text.strip_prefix("0x") {
                    u32::from_str_radix(hex, 16)
                } else {
                    text.parse()
                }
                .with_context(|| format!("unsupported or invalid manifest {name}"))
            })
            .transpose()
    }

    fn enabled(&self, name: &str) -> bool {
        self.get(name)
            .is_some_and(|value| !matches!(value, "" | "0" | "false"))
    }
}

#[derive(Debug, Default)]
pub(super) struct Manifest {
    pub package: String,
    pub version_code: u64,
    pub version_name: Option<String>,
    pub min_sdk: u32,
    pub target_sdk: u32,
    pub variant: Option<String>,
    pub split: Option<String>,
    pub config_for_split: Option<String>,
    pub requires_splits: bool,
    pub unknown_delivery: bool,
    seen_sdk: bool,
}

impl Manifest {
    pub(super) fn element(
        &mut self,
        depth: usize,
        ns: &str,
        name: &str,
        attrs: Attributes,
    ) -> Result<()> {
        ensure!(
            name.len() <= 256 && !name.is_empty(),
            "invalid manifest element name"
        );
        if depth == 0 {
            ensure!(
                ns.is_empty() && name == "manifest",
                "expected a manifest root"
            );
            let package = attrs.get("package").context("missing manifest package")?;
            ensure!(
                (1..=255).contains(&package.len())
                    && package.split('.').all(|part| !part.is_empty()
                        && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')),
                "invalid manifest package"
            );
            self.package = package.to_owned();
            self.version_code = (u64::from(attrs.number("versionCodeMajor")?.unwrap_or(0)) << 32)
                | u64::from(attrs.number("versionCode")?.unwrap_or(0));
            if let Some(value) = attrs.get("versionName") {
                ensure!(
                    value.len() <= 512 && !value.chars().any(char::is_control),
                    "invalid version name"
                );
                self.version_name = Some(value.to_owned());
            }
            self.split = attrs
                .get("split")
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            self.config_for_split = attrs
                .get("configForSplit")
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            self.requires_splits = self.split.is_some()
                || attrs.enabled("configForSplit")
                || attrs.enabled("isFeatureSplit")
                || attrs.enabled("isSplitRequired")
                || attrs.enabled("requiredSplitTypes");
            // Android's effective default targetSdkVersion is minSdkVersion,
            // which itself defaults to API level 1.
            self.min_sdk = 1;
            self.target_sdk = 1;
        } else if ns == DIST {
            self.unknown_delivery |= matches!(name, "on-demand" | "fast-follow" | "conditions")
                || (name == "module" && attrs.enabled("onDemand"))
                || (name == "removable" && attrs.enabled("value"));
        } else if ns.is_empty() {
            match (depth, name) {
                (1, "uses-sdk") => {
                    ensure!(!self.seen_sdk, "duplicate uses-sdk");
                    self.seen_sdk = true;
                    self.min_sdk = attrs.number("minSdkVersion")?.unwrap_or(1);
                    self.target_sdk = attrs.number("targetSdkVersion")?.unwrap_or(self.min_sdk);
                    ensure!(self.min_sdk > 0 && self.target_sdk > 0, "invalid SDK level");
                }
                (1, "application") => self.requires_splits |= attrs.enabled("isSplitRequired"),
                (1, "uses-split") => self.requires_splits = true,
                (2, "meta-data") => match attrs.get("name") {
                    Some("com.android.vending.splits.required") => {
                        self.requires_splits |= attrs.enabled("value")
                    }
                    Some("io.reldoc.variant") => {
                        let variant = attrs.get("value").context("missing declared variant")?;
                        validate_variant(variant)?;
                        ensure!(
                            self.variant.replace(variant.to_owned()).is_none(),
                            "duplicate declared variant"
                        );
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        Ok(())
    }
}

pub(super) fn validate_variant(variant: &str) -> Result<()> {
    ensure!(
        (1..=128).contains(&variant.len())
            && variant
                .chars()
                .all(|c| c.is_alphanumeric() || "_.-".contains(c)),
        "invalid declared variant"
    );
    Ok(())
}
