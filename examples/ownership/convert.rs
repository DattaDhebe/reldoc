use anyhow::{Context, Result, ensure};
use reldoc::{Mapping, Ownership, archive};
use serde::Deserialize;
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

const MAX_JSON: usize = 1 << 20;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    schema_version: u32,
    artifact_sha256: String,
    module: String,
    components: Vec<Component>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Component {
    component: String,
    version: String,
    file: String,
    aar_sha256: String,
}

fn token(s: &str) -> bool {
    (1..=256).contains(&s.len())
        && !matches!(s, "." | "..")
        && s.chars().all(|c| c.is_alphanumeric() || "._+-".contains(c))
}

fn read_report(path: &Path) -> Result<Report> {
    ensure!(path.is_file(), "Expected a regular build report");
    let mut data = Vec::new();
    File::open(path)?
        .take(MAX_JSON as u64 + 1)
        .read_to_end(&mut data)?;
    ensure!(data.len() <= MAX_JSON, "Build report exceeds 1 MiB");
    let report: Report = serde_json::from_slice(&data).context("Invalid Gradle report")?;
    ensure!(
        report.schema_version == 1 && report.components.len() <= 512,
        "Expected a version 1 Gradle report with at most 512 AARs"
    );
    Ok(report)
}

pub fn convert(inputs: &[PathBuf]) -> Result<Vec<u8>> {
    let (pairs, remainder) = inputs.as_chunks::<2>();
    ensure!(
        remainder.is_empty() && (1..=3).contains(&pairs.len()),
        "Supply one to three artifact and report pairs"
    );
    let mut mappings = Vec::new();
    let mut remaining = 4u64 << 30;
    for [artifact, report] in pairs {
        let app = archive::read(artifact)?;
        let dir = report.parent().context("Expected a report file")?;
        let report = read_report(report)?;
        ensure!(
            report
                .artifact_sha256
                .eq_ignore_ascii_case(&app.identity.sha256),
            "Gradle report refers to a different app build"
        );
        ensure!(
            app.identity.modules.contains(&report.module),
            "Reported module absent from artifact"
        );
        for source in report.components {
            ensure!(
                source.component.len() <= 256
                    && source
                        .component
                        .split_once(':')
                        .is_some_and(|(group, name)| token(group) && token(name))
                    && token(&source.version),
                "Invalid component coordinates"
            );
            // A report may only name numbered sibling AARs, never a path.
            ensure!(
                source.file.strip_suffix(".aar").is_some_and(
                    |n| (1..=6).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit())
                ),
                "Expected a numbered AAR filename"
            );
            let file = dir.join(source.file);
            ensure!(
                file.symlink_metadata()?.file_type().is_file(),
                "Expected a regular sibling AAR"
            );
            for (native, entry_sha256) in
                archive::aar_libraries(&file, &source.aar_sha256, &mut remaining)?
            {
                let path = if app.identity.kind == "aab" {
                    format!("{}/{native}", report.module)
                } else {
                    native
                };
                if app.entries.contains_key(&path) {
                    ensure!(
                        path.split('/').all(|part| part.len() <= 256),
                        "Mapping path segment too long"
                    );
                    ensure!(mappings.len() < 4096, "Too many mappings");
                    // Keep the source digest even on mismatch. RelDoc treats
                    // mismatches (e.g. stripped binaries) as possible owners.
                    mappings.push(Mapping {
                        path,
                        component: source.component.clone(),
                        version: source.version.clone(),
                        artifact_sha256: Some(app.identity.sha256.clone()),
                        entry_sha256: Some(entry_sha256),
                    });
                }
            }
        }
    }
    mappings.sort_by(|a, b| {
        a.path
            .cmp(&b.path)
            .then(a.component.cmp(&b.component))
            .then(a.version.cmp(&b.version))
            .then(a.artifact_sha256.cmp(&b.artifact_sha256))
            .then(a.entry_sha256.cmp(&b.entry_sha256))
    });
    let output = serde_json::to_vec(&Ownership {
        schema_version: 1,
        mappings,
    })?;
    ensure!(output.len() <= MAX_JSON, "Ownership map exceeds 1 MiB");
    Ok(output)
}
