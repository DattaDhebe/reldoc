//! Project the shared report before serialization. Page both by row count
//! and by encoded size, including the JSON escaping required by the MCP client.
use anyhow::{Context, Result, ensure};
use rmcp::model::JsonObject;
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{self, BufWriter, Write};

use super::Arguments;
use crate::{
    Attribution, DeviceResult, Finding, Library, Report, Resolution,
    archive::{Category, Delta},
};

const PAGE_BYTES: usize = 18 * 1024;
const RESULT_BYTES: usize = 21 * 1024;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum View {
    Compare,
    Devices,
    Libraries,
    Sizes,
    Ownership,
    Tests,
    Verify,
    Report,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum Format {
    #[default]
    Json,
    Markdown,
}

#[derive(Serialize, JsonSchema)]
struct Summary<'a> {
    schema_version: u32,
    /// 0 pass, 1 confirmed policy failure, 2 incomplete evidence.
    exit_code: u8,
    status: &'a str,
    locale: &'a str,
    simulated: bool,
    /// False means the rows are archive-only ABI checks.
    device_profiles_requested: bool,
    /// Candidate archive length minus baseline archive length in bytes.
    archive_delta: i64,
    profile_count: usize,
    library_count: usize,
    finding_count: usize,
    error_count: usize,
    /// Retrieve generate_release_report for all evidence gaps.
    first_error: Option<&'a str>,
    offset: usize,
    total: usize,
    /// Repeat with offset set to this value. Null marks the final page.
    next_offset: Option<usize>,
}

impl<'a> Summary<'a> {
    fn new(report: &'a Report, start: usize, end: usize, total: usize) -> Self {
        let comparison = &report.comparison;
        let mut errors = comparison.errors.iter().chain(
            report
                .verification
                .iter()
                .flat_map(|v| &v.comparison.errors),
        );
        Self {
            schema_version: report.schema_version,
            exit_code: report.exit_code,
            status: &report.status,
            locale: &report.locale,
            simulated: report.baseline.simulated
                || report.candidate.simulated
                || report.fix.as_ref().is_some_and(|id| id.simulated),
            // Missing required profiles have no spec. Synthetic archive rows
            // always have exactly one ABI and never have an SDK.
            device_profiles_requested: comparison
                .devices
                .iter()
                .any(|d| d.sdk_version.is_some() || d.supported_abis.is_empty()),
            archive_delta: comparison.sizes.archive_delta,
            profile_count: comparison.devices.len(),
            library_count: comparison.libraries.len(),
            finding_count: comparison.findings.len(),
            error_count: errors.clone().count(),
            first_error: errors.next().map(String::as_str),
            offset: start,
            total,
            next_offset: (end < total).then_some(end),
        }
    }
}

#[derive(Serialize, JsonSchema)]
struct Page<'a, T> {
    #[serde(flatten)]
    summary: Summary<'a>,
    items: Vec<T>,
}

#[derive(Serialize, JsonSchema)]
struct ReportPage<'a> {
    #[serde(flatten)]
    summary: Summary<'a>,
    format: Format,
    /// UTF-8 fragment. Concatenate in offset order. Discard pages if sha256 changes.
    text: &'a str,
    sha256: String,
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
enum SizeItem<'a> {
    Device(&'a DeviceResult),
    Category(&'a Category),
    Entry(&'a Delta),
}

#[derive(Serialize, JsonSchema)]
struct Regression<'a> {
    id: &'a str,
    profile: &'a str,
    module: &'a str,
    abi: &'a str,
    path: &'a str,
    test: &'a str,
}

impl View {
    pub(super) const ALL: [(Self, &'static str, &'static str); 8] = [
        (
            Self::Compare,
            "compare_builds",
            "Compare release coverage, archive growth and findings. Page by finding.",
        ),
        (
            Self::Devices,
            "check_device_compatibility",
            "Review profile support and selected APK evidence. Supply devices for AAB delivery.",
        ),
        (
            Self::Libraries,
            "check_native_libraries",
            "Check required and optional native libraries by profile, ABI and module.",
        ),
        (
            Self::Sizes,
            "explain_size_growth",
            "Review device download ranges and budgets, then archive categories and largest entry changes in bytes.",
        ),
        (
            Self::Ownership,
            "trace_dependency_change",
            "Trace changed files to verified build evidence or unresolved ownership candidates.",
        ),
        (
            Self::Tests,
            "suggest_regression_tests",
            "Get one targeted regression test per finding.",
        ),
        (
            Self::Verify,
            "verify_fix",
            "Check a rebuilt fix for resolved, persistent, new or unverified findings.",
        ),
        (
            Self::Report,
            "generate_release_report",
            "Return a JSON or Markdown report in memory. Concatenate text by next_offset. Report offsets and limits are UTF-8 bytes.",
        ),
    ];

    pub(super) fn max_limit(self) -> usize {
        if self == Self::Report { 8192 } else { 100 }
    }

    pub(super) fn default_limit(self) -> usize {
        if self == Self::Report { 8192 } else { 25 }
    }

    pub(super) fn schema(self) -> JsonObject {
        let schema = match self {
            Self::Compare => schema_for!(Page<'_, Finding>),
            Self::Devices => schema_for!(Page<'_, DeviceResult>),
            Self::Libraries => schema_for!(Page<'_, Library>),
            Self::Sizes => schema_for!(Page<'_, SizeItem<'_>>),
            Self::Ownership => schema_for!(Page<'_, Attribution>),
            Self::Tests => schema_for!(Page<'_, Regression<'_>>),
            Self::Verify => schema_for!(Page<'_, Resolution>),
            Self::Report => schema_for!(ReportPage<'_>),
        };
        schema.as_object().unwrap().clone()
    }

    pub(super) fn render(self, report: &Report, args: &Arguments) -> Result<Value> {
        let c = &report.comparison;
        let limit = args.limit.unwrap_or(self.default_limit());
        let offset = args.offset;
        let data = match self {
            Self::Compare => page(report, offset, limit, c.findings.iter(), c.findings.len()),
            Self::Devices => page(report, offset, limit, c.devices.iter(), c.devices.len()),
            Self::Libraries => page(report, offset, limit, c.libraries.iter(), c.libraries.len()),
            Self::Sizes => {
                let s = &c.sizes;
                let rows = c
                    .devices
                    .iter()
                    .map(SizeItem::Device)
                    .chain(s.categories.iter().map(SizeItem::Category))
                    .chain(s.entries.iter().map(SizeItem::Entry));
                page(
                    report,
                    offset,
                    limit,
                    rows,
                    c.devices.len() + s.categories.len() + s.entries.len(),
                )
            }
            Self::Ownership => page(report, offset, limit, c.ownership.iter(), c.ownership.len()),
            Self::Tests => {
                let rows = c.findings.iter().map(|f| Regression {
                    id: &f.id,
                    profile: &f.profile,
                    module: &f.module,
                    abi: &f.abi,
                    path: &f.path,
                    test: &f.test,
                });
                page(report, offset, limit, rows, c.findings.len())
            }
            Self::Verify => {
                let v = report
                    .verification
                    .as_ref()
                    .context("Missing verification evidence")?;
                page(report, offset, limit, v.changes.iter(), v.changes.len())
            }
            Self::Report => report_page(report, args.format.unwrap_or_default(), offset, limit),
        }?;
        ensure!(
            serde_json::to_vec(&data)?.len() <= RESULT_BYTES,
            "Result too large. Use a smaller page"
        );
        Ok(data)
    }
}

fn page<T: Serialize>(
    report: &Report,
    offset: usize,
    limit: usize,
    rows: impl Iterator<Item = T>,
    total: usize,
) -> Result<Value> {
    ensure!(offset <= total, "Offset exceeds the result length");
    let mut remaining = PAGE_BYTES;
    let mut items = Vec::new();
    for item in rows.skip(offset).take(limit) {
        let size = serde_json::to_vec(&item)?.len() + 1;
        if size > remaining {
            ensure!(
                !items.is_empty(),
                "Record exceeds the page cap. Use generate_release_report"
            );
            break;
        }
        items.push(item);
        remaining -= size;
    }
    Ok(serde_json::to_value(Page {
        summary: Summary::new(report, offset, offset + items.len(), total),
        items,
    })?)
}

// Compute the digest over the whole report, keeping only one requested window.
// In particular a large JSON report never needs a second full copy in RAM.
struct Window {
    offset: usize,
    limit: usize,
    total: usize,
    bytes: Vec<u8>,
    hash: Sha256,
}

impl Write for Window {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let start = self.offset.saturating_sub(self.total).min(bytes.len());
        let len = (bytes.len() - start).min(self.limit - self.bytes.len());
        self.bytes.extend_from_slice(&bytes[start..start + len]);
        self.hash.update(bytes);
        self.total += bytes.len();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Window {
    fn text(&self) -> Result<&str> {
        ensure!(self.offset <= self.total, "Use an offset from next_offset");
        match std::str::from_utf8(&self.bytes) {
            Ok(text) => Ok(text),
            Err(e) if e.error_len().is_none() && e.valid_up_to() > 0 => {
                Ok(std::str::from_utf8(&self.bytes[..e.valid_up_to()])?)
            }
            Err(_) => anyhow::bail!("Use next_offset and allow at least four bytes per page"),
        }
    }
}

fn report_page(report: &Report, format: Format, offset: usize, limit: usize) -> Result<Value> {
    let mut page = Window {
        offset,
        limit,
        total: 0,
        bytes: Vec::with_capacity(limit),
        hash: Sha256::new(),
    };
    match format {
        Format::Json => {
            let mut writer = BufWriter::new(&mut page);
            serde_json::to_writer(&mut writer, report)?;
            writer.flush()?;
        }
        Format::Markdown => page.write_all(crate::markdown(report).as_bytes())?,
    }
    let text = page.text()?;
    Ok(serde_json::to_value(ReportPage {
        summary: Summary::new(report, offset, offset + text.len(), page.total),
        format,
        text,
        sha256: format!("{:x}", page.hash.clone().finalize()),
    })?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_windows_do_not_split_utf8() {
        let sample = "📱試験 / هاتف";
        let mut offset = 0;
        while offset < sample.len() {
            let mut page = Window {
                offset,
                limit: 5,
                total: 0,
                bytes: vec![],
                hash: Sha256::new(),
            };
            for chunk in sample.as_bytes().chunks(3) {
                page.write_all(chunk).unwrap();
            }
            let part = page.text().unwrap();
            assert!(!part.is_empty() && part.len() <= 5);
            assert!(sample[offset..].starts_with(part));
            offset += part.len();
            assert_eq!(page.hash.finalize(), Sha256::digest(sample.as_bytes()));
        }
        assert_eq!(offset, sample.len());
    }
}
