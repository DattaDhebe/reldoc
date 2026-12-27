//! Keep the project capability separate from all analysis and Java code. Snapshot
//! each requested file from its open handle so later path changes can't redirect a
//! reader. No project path is ever used as a write destination.
use std::{
    cell::LazyCell,
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use anyhow::{Context, Result, ensure};
use cap_std::fs::Dir;
use tempfile::{Builder, TempDir};

use crate::{Policy, Request};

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
        let policy = args
            .policy
            .as_deref()
            .map(|p| config("policy", p))
            .transpose()?;
        Ok(Request {
            baseline: build("baseline", &args.baseline)?,
            candidate: build("candidate", &args.candidate)?,
            fix: args.fix.as_deref().map(|p| build("fix", p)).transpose()?,
            ownership: args
                .ownership
                .as_deref()
                .map(|p| config("ownership", p))
                .transpose()?,
            devices: args
                .devices
                .as_deref()
                .map(|p| self.devices(p, policy.as_deref()))
                .transpose()?,
            policy,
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

    fn devices(&self, input: &str, policy: Option<&Path>) -> Result<PathBuf> {
        let path = relative(input)?;
        let dir = self.temp.path().join("devices");
        let message = "Use a device JSON file or directory under --root without links";
        fs::create_dir(&dir).context("Cannot prepare devices directory")?;
        // Only a named requirement can turn an unavailable input into a
        // structured coverage gap. Keep links, unsafe paths, resource limits
        // and partial snapshots as invocation errors.
        let required = LazyCell::new(|| {
            Policy::load(policy, false)
                .map(|p| p.required_profiles)
                .unwrap_or_default()
        });
        let unavailable = |e: &anyhow::Error| {
            e.downcast_ref::<std::io::Error>().is_some_and(|e| {
                matches!(e.kind(), ErrorKind::NotFound | ErrorKind::PermissionDenied)
                    // Windows sharing and lock violations may have no portable kind.
                    || cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33))
            })
        };
        let copy = |p: &Path| -> Result<()> {
            if let Err(error) = self.copy(p, &dir, MAX_DEVICE) {
                let stem = p.file_stem().and_then(|s| s.to_str()).context(message)?;
                let output = dir.join(p.file_name().context(message)?);
                if !unavailable(&error)
                    || !required.iter().any(|name| name == stem)
                    || output.try_exists().context(message)?
                {
                    return Err(error).context(message);
                }
            }
            Ok(())
        };
        let metadata = match self.metadata(&path) {
            Err(e) if unavailable(&e) && !required.is_empty() => return Ok(dir),
            result => result.context(message)?,
        };
        if !metadata.is_dir() {
            ensure!(
                path.extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("json")),
                message
            );
            copy(&path)?;
            return Ok(dir);
        }
        let entries = match self.root.read_dir(&path) {
            Err(e) if e.kind() == ErrorKind::PermissionDenied && !required.is_empty() => {
                return Ok(dir);
            }
            result => result.context(message)?,
        };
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
            copy(&path.join(name))?;
        }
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

#[cfg(all(test, windows))]
#[test]
fn a_locked_required_device_does_not_hide_a_readable_peer() {
    use std::os::windows::fs::OpenOptionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let profiles = tmp.path().join("devices");
    fs::create_dir(&profiles).unwrap();
    for name in ["phone.json", "tablet.json"] {
        fs::write(
            profiles.join(name),
            include_bytes!("../../examples/devices/armv7-es.json"),
        )
        .unwrap();
    }
    let policy = tmp.path().join("policy.json");
    fs::write(
        &policy,
        r#"{"schema_version":1,"required_profiles":["tablet"]}"#,
    )
    .unwrap();
    let _locked = File::options()
        .read(true)
        .share_mode(0)
        .open(profiles.join("tablet.json"))
        .unwrap();
    let root = Dir::open_ambient_dir(tmp.path(), cap_std::ambient_authority()).unwrap();
    let cancel = AtomicBool::new(false);
    let inputs = Inputs::new(&root, &cancel).unwrap();
    let snapshot = inputs.devices("devices", Some(&policy)).unwrap();
    assert!(snapshot.join("phone.json").is_file());
    assert!(!snapshot.join("tablet.json").exists());
    let strict = Inputs::new(&root, &cancel).unwrap();
    assert!(strict.devices("devices", None).is_err());
}
