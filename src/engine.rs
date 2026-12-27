use crate::{
    archive::Artifact,
    delivery::{Selection, Tools},
    *,
};
use anyhow::{Result, ensure};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::{AtomicBool, Ordering},
};

/// A profile is a real device specification or one synthetic ABI row in
/// archive-only mode. Never substitute the latter for selection from an AAB.
struct Plan {
    devices: Vec<Device>,
    real: bool,
    policy: Policy,
    ownership: Ownership,
    locale: &'static str,
    selections: Vec<Vec<Selection>>,
    failure: Option<String>,
}
struct Build<'a> {
    artifact: &'a Artifact,
    selection: Option<&'a Selection>,
    observation: Observation,
}

impl Plan {
    fn observe<'a>(&'a self, artifact: &'a Artifact, index: usize, row: usize) -> Build<'a> {
        let device = &self.devices[row];
        let id = &artifact.identity;
        let selection = self.selections.get(index).map(|s| &s[row]);
        let split_required = self.real && id.kind == "aab";
        // Ordered preferences apply to the install-time set. An on-demand
        // module can contain an unrelated architecture.
        let delivered: BTreeSet<_> = selection
            .into_iter()
            .flat_map(|s| s.files.iter())
            .filter(|(module, _)| !id.unknown_modules.contains(module))
            .flat_map(|(_, paths)| paths)
            .filter_map(|p| p.strip_prefix("lib/")?.split_once('/').map(|v| v.0))
            .collect();
        let abi = device
            .supported_abis
            .iter()
            .find(|a| {
                if delivered.is_empty() {
                    id.abis.is_empty() || id.abis.contains(a)
                } else {
                    delivered.contains(a.as_str())
                }
            })
            .cloned();
        let incompatible = if self.real && device.sdk_version < id.min_sdk {
            Some(format!(
                "minSdk {} > SDK {}",
                id.min_sdk, device.sdk_version
            ))
        } else if abi.is_none() {
            Some("No matching native ABI".into())
        } else {
            None
        };
        let mut obs = Observation {
            status: if self.real {
                "supported"
            } else {
                "archive_only"
            }
            .into(),
            abi,
            modules: id
                .modules
                .iter()
                .filter(|m| !id.unknown_modules.contains(m))
                .cloned()
                .collect(),
            unknown_modules: id.unknown_modules.clone(),
            splits: vec![],
            download: None,
            tool_version: None,
            reason: None,
        };
        if let Some(reason) = incompatible {
            obs.status = "unsupported".into();
            obs.reason = Some(reason);
            obs.modules.clear();
        } else if let Some(sel) = selection {
            obs.splits = sel.splits.clone();
            obs.download = sel.download.clone();
            obs.reason = sel.error.clone();
            obs.tool_version = Some(sel.tool_version.clone());
            obs.modules.retain(|m| sel.files.contains_key(m));
            if sel.splits.is_empty() {
                obs.status = "unknown".into();
            }
        } else if split_required {
            obs.status = "unknown".into();
            obs.reason = self.failure.clone();
            obs.modules.clear();
        } else if id.kind == "apk" {
            obs.splits.push("standalone.apk".into());
        }
        Build {
            artifact,
            selection,
            observation: obs,
        }
    }
    fn compare(
        &self,
        artifacts: &[Artifact],
        index: usize,
        previous: Option<&Comparison>,
    ) -> Comparison {
        let old = &artifacts[0];
        let new = &artifacts[index];
        let sizes = archive::changes(old, new);
        let ownership = attribute(
            old,
            new,
            &self.ownership,
            if index == 1 { "candidate" } else { "fix" },
        );
        let mut result = Comparison {
            findings: vec![],
            libraries: vec![],
            errors: vec![],
            devices: vec![],
            sizes,
            ownership,
        };
        let limit = self.policy.max_download_growth_bytes;
        for (row, device) in self.devices.iter().enumerate() {
            let from = self.observe(old, 0, row);
            let to = self.observe(new, index, row);
            let a = &from.observation;
            let b = &to.observation;
            let (delta, verdict) = budget(a, b, limit);
            let scope = Scope {
                profile: &device.name,
                abi: b.abi.as_deref().or(a.abi.as_deref()).unwrap_or(""),
                locale: self.locale,
            };
            let mut problem = |s: String| {
                result.errors.push(format!("{}: {s}", device.name));
                result.findings.push(scope.finding(
                    "EVIDENCE_MISSING",
                    "base",
                    "",
                    &a.status,
                    &b.status,
                    s,
                ));
            };
            let supported =
                |o: &Observation| matches!(o.status.as_str(), "supported" | "archive_only");
            let former = previous.map(|p| &p.devices[row].candidate);
            if let Some(e) = &self.failure {
                problem(e.clone());
            } else {
                for (label, build) in [("baseline", &from), ("candidate", &to)] {
                    if build.observation.status == "unsupported"
                        && let Some(error) = build.selection.and_then(|s| s.error.as_ref())
                        && error.starts_with("build-apks")
                    {
                        problem(format!("{label}: {error}"));
                    }
                }
                for (label, obs) in [("baseline", a), ("candidate", b)] {
                    if obs.status != "unsupported"
                        && let Some(reason) = &obs.reason
                    {
                        problem(format!("{label}: {reason}"));
                    }
                }
            }
            if limit.is_some() && (!self.real || new.identity.kind != "aab") {
                problem(
                    "A download budget needs two bundles, --devices and local bundletool".into(),
                );
            }
            if b.status == "unsupported" && (supported(a) || former.is_some_and(supported)) {
                let before = if supported(a) { a } else { former.unwrap() };
                result.findings.push(scope.finding(
                    "SUPPORT_LOST",
                    "base",
                    "",
                    &before.status,
                    &b.status,
                    b.reason.clone().unwrap_or_default(),
                ));
            }
            if verdict == "fail" {
                result.findings.push(scope.finding(
                    "DOWNLOAD_GROWTH",
                    "base",
                    "",
                    &a.download.as_ref().unwrap().max.to_string(),
                    &b.download.as_ref().unwrap().max.to_string(),
                    format!(
                        "get-size total: {} bytes > {} bytes",
                        delta.unwrap(),
                        limit.unwrap()
                    ),
                ));
            }
            if supported(b) {
                self.check_libraries(&scope, &from, &to, &mut result);
            }
            result.devices.push(DeviceResult {
                profile: device.name.clone(),
                sdk_version: self.real.then_some(device.sdk_version),
                screen_density: self.real.then_some(device.screen_density),
                supported_abis: device.supported_abis.clone(),
                supported_locales: device.supported_locales.clone(),
                baseline: from.observation,
                candidate: to.observation,
                download_delta: delta,
                max_download_growth_bytes: limit,
                budget: verdict.into(),
            });
        }
        result
    }

    fn check_libraries(&self, scope: &Scope, from: &Build, to: &Build, result: &mut Comparison) {
        for rule in &self.policy.libraries {
            if !rule.abis.is_empty() && !rule.abis.iter().any(|v| v == scope.abi) {
                continue;
            }
            let path = format!("lib/{}/{}", scope.abi, rule.name);
            let before = from.presence(&rule.module, scope.abi, &path);
            let after = to.presence(&rule.module, scope.abi, &path);
            let mut evidence = format!("{} / {path} | ", rule.module);
            if to.selection.is_some() {
                let splits = &to.observation.splits;
                // The full list occurs once per device, even for very large sets.
                evidence.push_str(
                    &splits
                        .iter()
                        .take(8)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", "),
                );
                if splits.len() > 8 {
                    evidence.push_str(" … (see device splits)");
                }
            } else if to.artifact.identity.kind == "aab" {
                evidence.push_str("AAB archive only");
            } else {
                evidence.push_str("standalone.apk");
            }
            if rule.required
                && before == "unknown"
                && after == "missing"
                && from.observation.status != "unknown"
            {
                result.errors.push(format!(
                    "{}: unresolved baseline delivery of {}",
                    scope.profile, rule.module
                ));
                result.findings.push(scope.finding(
                    "EVIDENCE_MISSING",
                    &rule.module,
                    &path,
                    before,
                    after,
                    evidence.clone(),
                ));
            }
            let id = match (after, rule.required, before) {
                ("missing", true, _) => Some("NATIVE_MISSING"),
                ("missing", false, "present") => Some("NATIVE_OPTIONAL"),
                ("unknown", true, _) | (_, true, "unknown")
                    if from.observation.status != "unknown" =>
                {
                    result.errors.push(format!(
                        "{}: unresolved delivery of {}",
                        scope.profile, rule.module
                    ));
                    Some("EVIDENCE_MISSING")
                }
                _ => None,
            };
            if let Some(id) = id {
                result.findings.push(scope.finding(
                    id,
                    &rule.module,
                    &path,
                    before,
                    after,
                    evidence.clone(),
                ));
            }
            result.libraries.push(Library {
                profile: scope.profile.into(),
                module: rule.module.clone(),
                abi: scope.abi.into(),
                path,
                required: rule.required,
                baseline: before.into(),
                candidate: after.into(),
                evidence,
            });
        }
    }
}

impl Build<'_> {
    fn presence(&self, module: &str, abi: &str, path: &str) -> &'static str {
        let o = &self.observation;
        if o.status == "unsupported" {
            return "unsupported";
        }
        if o.status == "unknown" || o.unknown_modules.iter().any(|m| m == module) {
            return "unknown";
        }
        if o.abi.as_deref() != Some(abi) {
            return "different_abi";
        }
        let exists = if let Some(sel) = self.selection {
            sel.files
                .get(module)
                .is_some_and(|entries| entries.iter().any(|p| p == path))
        } else if self.artifact.identity.kind == "aab" {
            self.artifact
                .entries
                .contains_key(&format!("{module}/{path}"))
        } else {
            module == "base" && self.artifact.entries.contains_key(path)
        };
        if exists { "present" } else { "missing" }
    }
}

struct Scope<'a> {
    profile: &'a str,
    abi: &'a str,
    locale: &'a str,
}
impl Scope<'_> {
    fn finding(
        &self,
        id: &str,
        module: &str,
        path: &str,
        before: &str,
        after: &str,
        evidence: String,
    ) -> Finding {
        let m = messages::lookup(self.locale, id);
        let severity = match id {
            "NATIVE_OPTIONAL" => "warning",
            "EVIDENCE_MISSING" => "unknown",
            _ => "error",
        };
        let test = if path.ends_with("/libvoice.so") {
            m.playback.as_ref().unwrap_or(&m.test)
        } else {
            &m.test
        };
        let mut target = self.profile.to_string();
        if self.abi != self.profile && !self.abi.is_empty() {
            target.push_str(&format!(" / {}", self.abi));
        }
        target.push_str(&format!(" / {module}"));
        if !path.is_empty() {
            target.push_str(&format!(" / {path}"));
        }
        Finding {
            id: id.into(),
            severity: severity.into(),
            profile: self.profile.into(),
            module: module.into(),
            abi: self.abi.into(),
            path: path.into(),
            baseline: before.into(),
            candidate: after.into(),
            message: m.message.clone(),
            evidence,
            next_step: m.next_step.clone(),
            test: format!("{target} — {test}"),
        }
    }
}

fn budget(a: &Observation, b: &Observation, limit: Option<u64>) -> (Option<i64>, &'static str) {
    let change = a
        .download
        .as_ref()
        .zip(b.download.as_ref())
        .map(|(x, y)| y.max as i64 - x.max as i64);
    let verdict = match (limit, change) {
        (None, _) => "not_configured",
        (Some(max), Some(change)) if change > max as i64 => "fail",
        (_, Some(_)) => "pass",
        _ if a.status == "unsupported" || b.status == "unsupported" => "not_applicable",
        _ => "unknown",
    };
    (change, verdict)
}

#[test]
fn e_growth_uses_upper_bounds_and_allows_equality() {
    let observed = |min, max| Observation {
        status: "supported".into(),
        abi: Some("arm64-v8a".into()),
        modules: vec!["base".into()],
        unknown_modules: vec![],
        splits: vec!["base-master.apk".into()],
        download: Some(delivery::Range { min, max }),
        tool_version: Some(delivery::VERSION.into()),
        reason: None,
    };
    let old = observed(100, 500);
    let new = observed(99, 532);
    assert_eq!(budget(&old, &new, Some(32)), (Some(32), "pass"));
    assert_eq!(budget(&old, &new, Some(31)), (Some(32), "fail"));
    assert_eq!(budget(&new, &old, Some(0)), (Some(-32), "pass"));
}

/// Never infer causation from a shared name. A verified row binds the exact
/// artifact and exact uncompressed entry bytes to a unique versioned owner.
fn attribute(old: &Artifact, new: &Artifact, owners: &Ownership, build: &str) -> Vec<Attribution> {
    let mut index = BTreeMap::new();
    for m in &owners.mappings {
        index.entry(&m.path).or_insert_with(Vec::new).push(m);
    }
    let mut out = vec![];
    for path in old
        .entries
        .keys()
        .chain(new.entries.keys())
        .collect::<BTreeSet<_>>()
    {
        let a = old.entries.get(path);
        let b = new.entries.get(path);
        if a.zip(b)
            .is_some_and(|(x, y)| x.sha256 == y.sha256 && x.compressed == y.compressed)
        {
            continue;
        }
        let (source, entry, label) = if let Some(e) = b {
            (new, e, build)
        } else {
            (old, a.unwrap(), "baseline")
        };
        let digest = &source.identity.sha256;
        let mut verified = BTreeSet::new();
        let mut possible = BTreeSet::new();
        for m in index.get(path).into_iter().flatten() {
            possible.insert(format!("{}@{}", m.component, m.version));
            if m.artifact_sha256
                .as_ref()
                .is_some_and(|v| v.eq_ignore_ascii_case(digest))
                && m.entry_sha256
                    .as_ref()
                    .is_some_and(|v| v.eq_ignore_ascii_case(&entry.sha256))
            {
                verified.insert((&m.component, &m.version));
            }
        }
        let owner = (verified.len() == 1).then(|| *verified.first().unwrap());
        let status = if owner.is_some() {
            "verified"
        } else if possible.is_empty() {
            "unknown"
        } else {
            "possible"
        };
        out.push(Attribution {
            path: path.clone(),
            build: label.into(),
            status: status.into(),
            component: owner.map(|(c, _)| c.clone()),
            version: owner.map(|(_, v)| v.clone()),
            candidates: possible.into_iter().collect(),
            artifact_sha256: digest.clone(),
            entry_sha256: entry.sha256.clone(),
        });
    }
    out
}

fn key(f: &Finding) -> (&str, &str, &str, &str) {
    (&f.id, &f.profile, &f.module, &f.path)
}
fn classify(first: &Comparison, second: &Comparison) -> Vec<Resolution> {
    let mut changes = vec![];
    let keys: BTreeSet<_> = second.findings.iter().map(key).collect();
    let initial: BTreeSet<_> = first.findings.iter().map(key).collect();
    for finding in &first.findings {
        let covered = second
            .devices
            .iter()
            .find(|d| d.profile == finding.profile)
            .is_some_and(|d| matches!(d.candidate.status.as_str(), "supported" | "archive_only"));
        let checked = match finding.id.as_str() {
            "NATIVE_MISSING" | "NATIVE_OPTIONAL" => second.libraries.iter().any(|l| {
                l.profile == finding.profile
                    && l.module == finding.module
                    && l.path == finding.path
                    && l.candidate == "present"
            }),
            "DOWNLOAD_GROWTH" => second
                .devices
                .iter()
                .any(|d| d.profile == finding.profile && d.budget == "pass"),
            "EVIDENCE_MISSING" => false,
            _ => covered,
        };
        let state = if finding.severity == "unknown" {
            "unverified"
        } else if keys.contains(&key(finding)) {
            "persistent"
        } else if checked {
            "resolved"
        } else {
            "unverified"
        };
        changes.push(Resolution {
            state: state.into(),
            finding: finding.clone(),
        });
    }
    for finding in &second.findings {
        if !initial.contains(&key(finding)) {
            let state = if finding.severity == "unknown" {
                "unverified"
            } else {
                "newly_introduced"
            };
            changes.push(Resolution {
                state: state.into(),
                finding: finding.clone(),
            });
        }
    }
    changes
}

fn profiles(artifacts: &[Artifact], policy: &Policy) -> Result<Vec<Device>> {
    let mut abis: BTreeSet<_> = artifacts
        .iter()
        .flat_map(|a| a.identity.abis.iter().cloned())
        .collect();
    abis.extend(policy.libraries.iter().flat_map(|r| r.abis.iter().cloned()));
    if abis.is_empty() {
        abis.insert("any".into());
    }
    ensure!(
        abis.len() <= 64,
        "Too many architectures. Select specific devices"
    );
    Ok(abis
        .into_iter()
        .map(|abi| Device {
            name: abi.clone(),
            supported_abis: vec![abi],
            supported_locales: vec![],
            sdk_version: 0,
            screen_density: 0,
        })
        .collect())
}

pub fn analyze(req: &Request, tools: &Tools, cancel: &AtomicBool) -> Result<Report> {
    let check = || {
        ensure!(!cancel.load(Ordering::Relaxed), "Analysis cancelled");
        Ok(())
    };
    check()?;
    let policy = Policy::load(req.policy.as_deref(), req.flutter)?;
    let deny_warnings = req.deny_warnings || policy.deny_warnings;
    let ownership = Ownership::load(req.ownership.as_deref())?;
    let paths: Vec<_> = [&req.baseline, &req.candidate]
        .into_iter()
        .chain(req.fix.iter())
        .cloned()
        .collect();
    let artifacts = paths
        .iter()
        .map(|path| archive::read_cancellable(path, check))
        .collect::<Result<Vec<_>>>()?;
    let id = &artifacts[0].identity;
    for artifact in &artifacts[1..] {
        let other = &artifact.identity;
        ensure!(
            id.package == other.package,
            "Different application IDs. Supply builds of the same app"
        );
        ensure!(
            id.kind == other.kind,
            "Incomparable artifact kinds. Use only standalone APKs or only AABs"
        );
        ensure!(
            id.variant == other.variant,
            "Inconsistent declared build variants. Use matching declarations"
        );
    }
    let real = req.devices.is_some();
    let devices = match &req.devices {
        Some(p) => input::devices(p)?,
        None => profiles(&artifacts, &policy)?,
    };
    let mut plan = Plan {
        devices,
        real,
        policy,
        ownership,
        locale: messages::language(&req.locale),
        selections: vec![],
        failure: None,
    };
    if real && id.kind == "aab" {
        let hashes = artifacts
            .iter()
            .map(|a| a.identity.sha256.clone())
            .collect::<Vec<_>>();
        match delivery::select(tools, &paths, &hashes, &plan.devices, cancel) {
            Ok(selections) => plan.selections = selections,
            Err(e) => plan.failure = Some(e.to_string()),
        }
    }
    check()?;
    let comparison = plan.compare(&artifacts, 1, None);
    let verification = req.fix.as_ref().map(|_| {
        let next = plan.compare(&artifacts, 2, Some(&comparison));
        let changes = classify(&comparison, &next);
        Verification {
            comparison: next,
            changes,
        }
    });
    let final_run = verification.as_ref().map_or(&comparison, |v| &v.comparison);
    let blocks = |f: &Finding| f.severity == "error" || (deny_warnings && f.severity == "warning");
    let failure = final_run.findings.iter().any(blocks);
    let incomplete = !comparison.errors.is_empty()
        || !final_run.errors.is_empty()
        || verification.as_ref().is_some_and(|v| {
            v.changes.iter().any(|r| {
                r.state == "unverified"
                    && blocks(&r.finding)
                    && !final_run
                        .findings
                        .iter()
                        .any(|f| f.profile == r.finding.profile && f.id == "SUPPORT_LOST")
            })
        });
    let (exit_code, status) = if incomplete {
        (2, "incomplete")
    } else if failure {
        (1, "fail")
    } else {
        (0, "pass")
    };
    check()?;
    Ok(Report {
        schema_version: 1,
        status: status.into(),
        exit_code,
        locale: plan.locale.into(),
        baseline: id.clone(),
        candidate: artifacts[1].identity.clone(),
        fix: artifacts.get(2).map(|a| a.identity.clone()),
        comparison,
        verification,
        deny_warnings,
    })
}
