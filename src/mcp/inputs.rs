//! Keep the project capability separate from all analysis and Java code. Snapshot
//! each requested file from its open handle so later path changes can't redirect a
//! reader. No project path is ever used as a write destination.
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use anyhow::{Context, Result, ensure};
use cap_std::fs::Dir;
use tempfile::{Builder, TempDir};

use crate::Request;

use super::Arguments;

const MAX_BUILD: u64 = 1 << 30;
const MAX_CONFIG: u64 = 1 << 20;
const MAX_DEVICE: u64 = 1 << 16;
const MAX_PROFILES: usize = 64;
const MAX_DIR_ENTRIES: usize = 1024;

pub(super) struct Inputs<'a> {
    root: &'a Dir,
    temp: TempDir,
    cancelled: &'a AtomicBool,
}

impl<'a> Inputs<'a> {
    pub(super) fn new(root: &'a Dir, cancelled: &'a AtomicBool) -> Result<Self> {
        let mut builder = Builder::new();
        builder.prefix("reldoc-");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(fs::Permissions::from_mode(0o700));
        }
        Ok(Self {
            root,
            temp: builder
                .tempdir()
                .context("Cannot create private analysis directory")?,
            cancelled,
        })
    }

    pub(super) fn snapshot(&self, args: &Arguments) -> Result<Request> {
        let build = |name: &str, path: &str| self.file(name, path, &["apk", "aab"], MAX_BUILD);
        let config = |name: &str, path: &str| self.file(name, path, &["json"], MAX_CONFIG);
        Ok(Request {
            baseline: build("baseline", &args.baseline)?,
            candidate: build("candidate", &args.candidate)?,
            fix: args.fix.as_deref().map(|p| build("fix", p)).transpose()?,
            policy: args
                .policy
                .as_deref()
                .map(|p| config("policy", p))
                .transpose()?,
            ownership: args
                .ownership
                .as_deref()
                .map(|p| config("ownership", p))
                .transpose()?,
            devices: args
                .devices
                .as_deref()
                .map(|p| self.devices(p))
                .transpose()?,
            locale: args.locale.clone(),
            flutter: args.flutter,
            deny_warnings: args.deny_warnings,
        })
    }

    fn file(&self, field: &str, input: &str, types: &[&str], bound: u64) -> Result<PathBuf> {
        let input = relative(input)?;
        let extension = input
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        ensure!(
            types.iter().any(|e| e.eq_ignore_ascii_case(extension)),
            "Invalid {field} extension"
        );
        let dir = self.temp.path().join(field);
        fs::create_dir(&dir).context("Cannot prepare analysis directory")?;
        self.copy(&input, &dir, bound)
            .with_context(|| format!("Check {field} path, type, permissions and size under --root"))
    }

    fn devices(&self, input: &str) -> Result<PathBuf> {
        let path = relative(input)?;
        let dir = self.temp.path().join("devices");
        let message = "Use a device JSON file or directory under --root without links";
        if !self.metadata(&path).context(message)?.is_dir() {
            return self.file("devices", input, &["json"], MAX_DEVICE);
        }
        fs::create_dir(&dir).context("Cannot prepare devices directory")?;
        let entries = self.root.read_dir(&path).context(message)?;
        let mut profiles = 0;
        for (index, entry) in entries.enumerate() {
            ensure!(
                index < MAX_DIR_ENTRIES,
                "Device directory has over {MAX_DIR_ENTRIES} entries"
            );
            let name = PathBuf::from(entry.context(message)?.file_name());
            if !name
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("json"))
            {
                continue;
            }
            profiles += 1;
            ensure!(
                profiles <= MAX_PROFILES,
                "At most {MAX_PROFILES} device profiles are allowed"
            );
            let name = relative(name.to_str().context("Device filenames must be UTF-8")?)?;
            self.copy(&path.join(name), &dir, MAX_DEVICE)
                .context(message)?;
        }
        ensure!(profiles > 0, "No device JSON files under this directory");
        Ok(dir)
    }

    fn metadata(&self, path: &Path) -> Result<cap_std::fs::Metadata> {
        // Reject links even when they would stay inside the root. The capability
        // check at open time remains authoritative if a parent changes meanwhile.
        let mut prefix = PathBuf::new();
        for part in path {
            prefix.push(part);
            let meta = self.root.symlink_metadata(&prefix)?;
            #[cfg(windows)]
            {
                use cap_std::fs::MetadataExt;
                const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
                ensure!(
                    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0,
                    "Unexpected link or junction"
                );
            }
            if prefix == path {
                return Ok(meta);
            }
            ensure!(meta.is_dir(), "Invalid parent directory");
        }
        anyhow::bail!("Missing path")
    }

    fn copy(&self, input: &Path, dir: &Path, max: u64) -> Result<PathBuf> {
        ensure!(self.metadata(input)?.is_file(), "Expected a regular file");
        let mut reader = self.root.open(input)?;
        let meta = reader.metadata()?;
        ensure!(
            meta.is_file() && meta.len() <= max,
            "Invalid input type or size"
        );
        let output = dir.join(input.file_name().context("Missing filename")?);
        let mut file = File::create_new(&output)?;
        let mut buf = vec![0_u8; 64 * 1024];
        let mut remaining = meta.len();
        loop {
            ensure!(!self.cancelled.load(Ordering::Relaxed), "Request cancelled");
            let n = reader.read(&mut buf)?;
            if n == 0 {
                ensure!(remaining == 0, "Input changed during analysis");
                break;
            }
            remaining = remaining
                .checked_sub(n as u64)
                .context("Input changed during analysis")?;
            file.write_all(&buf[..n])?;
        }
        Ok(output)
    }
}

fn relative(input: &str) -> Result<PathBuf> {
    const INVALID: &str = "Expected a relative path under --root with no parent traversal";
    ensure!(!input.is_empty() && input.len() <= 4096, "{INVALID}");
    ensure!(
        !input.contains(':') && !input.chars().any(char::is_control),
        "{INVALID}"
    );
    #[cfg(not(windows))]
    ensure!(!input.contains('\\'), "{INVALID}");
    let mut result = PathBuf::new();
    for part in Path::new(input).components() {
        match part {
            Component::CurDir => {}
            Component::Normal(part) => {
                #[cfg(windows)]
                {
                    let text = part.to_string_lossy();
                    let stem = text
                        .split('.')
                        .next()
                        .unwrap_or_default()
                        .trim_end()
                        .to_ascii_uppercase();
                    ensure!(
                        !text.ends_with(['.', ' '])
                            && !matches!(
                                stem.as_str(),
                                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
                            )
                            && !["COM", "LPT"].iter().any(|prefix| stem
                                .strip_prefix(prefix)
                                .is_some_and(
                                    |n| n.chars().count() == 1 && n.chars().any(char::is_numeric)
                                )),
                        "{INVALID}"
                    );
                }
                result.push(part);
            }
            _ => anyhow::bail!(INVALID),
        }
    }
    ensure!(
        result.file_name().is_some() && result.components().count() <= 32,
        "{INVALID}"
    );
    Ok(result)
}
