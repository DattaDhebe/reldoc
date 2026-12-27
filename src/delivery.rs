//! Device delivery is observed from APKs selected by a pinned copy of bundletool.
//! All child processes work in a private directory with a public test fixture.
use crate::{Device, archive};
use anyhow::{Context, Result, ensure};
use command_group::CommandGroup;
use schemars::JsonSchema;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

pub const VERSION: &str = "1.18.3";
pub const JAR_SHA256: &str = "a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29";
const MAX_SPLITS: usize = 512;
const MAX_OUTPUT: u64 = 64 * 1024;
const MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Supplied by the operator at startup, never by an MCP tool call.
#[derive(Clone, Debug, Default)]
pub struct Tools {
    pub java: Option<PathBuf>,
    pub bundletool: Option<PathBuf>,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct Range {
    pub min: u64,
    pub max: u64,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct Selection {
    pub splits: Vec<String>,
    pub files: BTreeMap<String, Vec<String>>,
    pub download: Option<Range>,
    pub tool_version: String,
    pub error: Option<String>,
}

struct Session<'a> {
    work: tempfile::TempDir,
    java: PathBuf,
    cancel: &'a AtomicBool,
    deadline: Instant,
}

fn private_dir() -> Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("reldoc-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    builder
        .tempdir()
        .context("Cannot create a private work directory")
}

fn resolve_java(config: Option<&Path>) -> Result<PathBuf> {
    let java = config.unwrap_or(Path::new("java"));
    let resolved = if java.components().count() > 1 {
        java.to_owned()
    } else {
        // Avoid Windows' implicit search of the current project directory.
        env::split_paths(&env::var_os("PATH").unwrap_or_default())
            .filter(|dir| dir.is_absolute())
            .map(|dir| {
                let mut candidate = dir.join(java);
                if cfg!(windows) && candidate.extension().is_none() {
                    candidate.set_extension("exe");
                }
                candidate
            })
            .find(|p| p.is_file())
            .unwrap_or_default()
    };
    resolved
        .canonicalize()
        .context("Java unavailable. Set RELDOC_JAVA to the JDK 17 java executable")
}

impl Session<'_> {
    fn check(&self) -> Result<()> {
        ensure!(!self.cancel.load(Ordering::Relaxed), "Analysis cancelled");
        ensure!(
            Instant::now() < self.deadline,
            "Android analysis timed out. Try fewer profiles"
        );
        Ok(())
    }

    // Hash the exact bytes given to Java. A renamed or changed artifact must
    // never inherit evidence from a previously validated archive.
    fn stage(&self, source: &Path, dest: &str, limit: u64, expected: &str) -> Result<()> {
        let mut input = File::open(source)?;
        ensure!(input.metadata()?.is_file() && input.metadata()?.len() <= limit);
        let mut output = File::create(self.work.path().join(dest))?;
        let mut hasher = Sha256::new();
        let mut bytes = 0;
        let mut buf = [0; 65536];
        loop {
            self.check()?;
            let len = input.read(&mut buf)?;
            if len == 0 {
                break;
            }
            bytes += len as u64;
            ensure!(bytes <= limit);
            output.write_all(&buf[..len])?;
            hasher.update(&buf[..len]);
        }
        ensure!(
            format!("{:x}", hasher.finalize()) == expected,
            "Content changed"
        );
        Ok(())
    }

    fn run(&self, mut cmd: Command) -> Result<String> {
        self.check()?;
        let stdout = self.work.path().join("stdout");
        // stderr can contain local paths, contents and tool stack traces.
        // A file avoids pipe deadlocks, with a cap checked during and after execution.
        let mut group = cmd
            .current_dir(self.work.path())
            .env_remove("JAVA_TOOL_OPTIONS")
            .env_remove("_JAVA_OPTIONS")
            .env_remove("JDK_JAVA_OPTIONS")
            .env_remove("CLASSPATH")
            .env("ANDROID_USER_HOME", self.work.path())
            .stdin(Stdio::null())
            .stdout(File::create(&stdout)?)
            .stderr(Stdio::null())
            .group();
        // Closing the Windows job also terminates AAPT2 if the client exits
        // abruptly before cooperative cancellation can run.
        #[cfg(windows)]
        group.kill_on_drop(true);
        let mut child = group.spawn()?;
        let started = Instant::now();
        let finished = (|| -> Result<std::process::ExitStatus> {
            loop {
                self.check()?;
                ensure!(
                    started.elapsed() < Duration::from_secs(120),
                    "Tool timed out"
                );
                ensure!(
                    fs::metadata(&stdout)?.len() <= MAX_OUTPUT,
                    "Excess tool output"
                );
                if let Some(status) = child.try_wait()? {
                    return Ok(status);
                }
                thread::sleep(Duration::from_millis(30));
            }
        })();
        match finished {
            Ok(status) => ensure!(status.success(), "Tool failed"),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        }
        let mut result = String::new();
        File::open(stdout)?
            .take(MAX_OUTPUT + 1)
            .read_to_string(&mut result)?;
        ensure!(result.len() <= MAX_OUTPUT as usize, "Excess tool output");
        Ok(result)
    }

    fn bundletool(&self, args: &[&str]) -> Result<String> {
        let mut cmd = Command::new(&self.java);
        cmd.args([
            "-Xmx768m",
            "-XX:MaxDirectMemorySize=256m",
            "-XX:MaxMetaspaceSize=256m",
            "-XX:ActiveProcessorCount=2",
            "-Duser.language=en",
            "-Duser.country=US",
            "-Dfile.encoding=UTF-8",
            "-Duser.timezone=UTC",
            // Only ASCII arguments reach the Windows Java 17 launcher.
            "-Duser.home=.",
            "-Djava.io.tmpdir=.",
        ]);
        cmd.args(["-jar", "bundletool.jar"]).args(args);
        self.run(cmd)
    }

    fn prepare(&self, tools: &Tools) -> Result<()> {
        let jar = tools
            .bundletool
            .as_deref()
            .context("Set RELDOC_BUNDLETOOL to bundletool-all-1.18.3.jar")?;
        self.stage(jar, "bundletool.jar", 64 * 1024 * 1024, JAR_SHA256)
            .context(
                "Cannot verify bundletool. Configure the official bundletool-all-1.18.3.jar",
            )?;
        let version = self
            .bundletool(&["version"])
            .context("Cannot start bundletool. Check the JDK 17 java executable")?;
        ensure!(version.trim() == VERSION, "Use bundletool 1.18.3");
        // Public, test-only material. New keys would add signing noise to
        // compressed sizes on each run, including requests for later MCP pages.
        fs::write(
            self.work.path().join("temporary.p12"),
            include_bytes!("../examples/android/public-test-only.p12"),
        )
        .context("Cannot stage the public RelDoc signing fixture")?;
        Ok(())
    }

    fn build(&self, path: &Path, sha256: &str) -> Result<(), &'static str> {
        self.stage(path, "input.aab", MAX_BYTES, sha256).map_err(
            |_| "Cannot stage bundle. Check temporary disk space and retry with unchanged inputs",
        )?;
        self.bundletool(&[
            "build-apks", "--bundle=input.aab", "--output=build.apks", "--overwrite",
            "--ks=temporary.p12", "--ks-key-alias=public-test-only", "--ks-pass=pass:reldoc-sample",
            "--key-pass=pass:reldoc-sample", "--max-threads=2",
        ]).map_err(|_| "build-apks failed. Validate the bundle, check tool limits and allow Java to read temporary files and run AAPT2")?;
        self.validate_set()
            .map_err(|_| "Invalid APK set. Check generated paths, entry count and size limits")
    }

    fn validate_set(&self) -> Result<()> {
        let apks = self.work.path().join("build.apks");
        ensure!(
            fs::metadata(&apks)?.len() <= MAX_BYTES,
            "APK set exceeds limit"
        );
        let mut archive = zip::ZipArchive::new(File::open(apks)?)?;
        ensure!(archive.len() <= 8192, "Too many APK set entries");
        let mut remaining = MAX_BYTES;
        for i in 0..archive.len() {
            let entry = archive.by_index_raw(i)?;
            ensure!(entry.enclosed_name().is_some(), "Invalid APK set path");
            remaining = remaining
                .checked_sub(entry.size())
                .context("Excess APK set size")?;
        }
        Ok(())
    }

    fn extract(&self, spec: &Device) -> Result<Selection> {
        let dir = tempfile::Builder::new()
            .prefix("selected-")
            .tempdir_in(self.work.path())?;
        let name = dir
            .path()
            .file_name()
            .and_then(|s| s.to_str())
            .context("Invalid working directory")?;
        fs::write(
            self.work.path().join("profile.json"),
            serde_json::to_vec(spec)?,
        )?;
        self.bundletool(&[
            "extract-apks",
            "--apks=build.apks",
            "--device-spec=profile.json",
            &format!("--output-dir={name}"),
        ])?;
        let mut splits = vec![];
        let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut count = 0;
        for file in fs::read_dir(dir.path())? {
            self.check()?;
            let file = file?;
            ensure!(file.file_type()?.is_file() && splits.len() < MAX_SPLITS);
            let name = file
                .file_name()
                .into_string()
                .ok()
                .context("Non-UTF-8 split name")?;
            ensure!(
                name.ends_with(".apk") && name.len() <= 255 && !name.chars().any(char::is_control)
            );
            let (module, entries) =
                archive::split_entries_cancellable(&file.path(), || self.check())?;
            count += entries.len();
            ensure!(count <= 16384, "Too many selected native files");
            files.entry(module).or_default().extend(entries);
            splits.push(name);
        }
        ensure!(files.contains_key("base"), "Incomplete selected APKs");
        splits.sort();
        for entries in files.values_mut() {
            entries.sort();
            ensure!(
                entries.windows(2).all(|w| w[0] != w[1]),
                "Duplicate delivered native path"
            );
        }
        let download = self
            .bundletool(&[
                "get-size",
                "total",
                "--apks=build.apks",
                "--device-spec=profile.json",
            ])
            .and_then(|output| parse_range(&output))
            .ok();
        Ok(Selection {
            splits,
            files,
            error: download.is_none().then(|| {
                "get-size total failed. Check the device specification and APK set".into()
            }),
            download,
            tool_version: VERSION.into(),
        })
    }
}

/// The pinned tool emits one MIN,MAX CSV row for an undimensioned request.
fn parse_range(output: &str) -> Result<Range> {
    let mut lines = output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty());
    ensure!(lines.next() == Some("MIN,MAX"), "Unexpected size header");
    let (min, max) = lines
        .next()
        .and_then(|s| s.split_once(','))
        .context("Missing size range")?;
    let result = Range {
        min: min.parse()?,
        max: max.parse()?,
    };
    ensure!(
        lines.next().is_none()
            && result.max >= result.min
            && result.min > 0
            && result.max <= i64::MAX as u64,
        "Invalid size range"
    );
    Ok(result)
}

/// Keep successful devices even if other builds or profiles are incompatible.
pub fn select(
    tools: &Tools,
    paths: &[PathBuf],
    hashes: &[String],
    devices: &[Device],
    cancel: &AtomicBool,
) -> Result<Vec<Vec<Selection>>> {
    select_eligible(tools, paths, hashes, devices, cancel, |_, _| true)
}

/// The engine can rule out a profile directly from the validated manifest
/// and install-time ABIs. Still stage, build and validate each bundle, so a
/// failure of those steps cannot be mistaken for ordinary incompatibility.
pub(crate) fn select_eligible(
    tools: &Tools,
    paths: &[PathBuf],
    hashes: &[String],
    devices: &[Device],
    cancel: &AtomicBool,
    eligible: impl Fn(usize, &Device) -> bool,
) -> Result<Vec<Vec<Selection>>> {
    ensure!(
        paths.len() == hashes.len() && paths.len() <= 3 && devices.len() <= 64,
        "Too many inputs or missing digests"
    );
    let session = Session {
        work: private_dir()?,
        java: resolve_java(tools.java.as_deref())?,
        cancel,
        deadline: Instant::now() + Duration::from_secs(600),
    };
    session.prepare(tools)?;
    let mut result = Vec::new();
    let mut retained = 64 * 1024 * 1024usize;
    for (index, (path, digest)) in paths.iter().zip(hashes).enumerate() {
        session.check()?;
        let build = session.build(path, digest);
        let mut selections = Vec::new();
        for device in devices {
            session.check()?;
            let empty = |error| Selection {
                splits: vec![],
                files: BTreeMap::new(),
                download: None,
                tool_version: VERSION.into(),
                error,
            };
            let selection = match build {
                Err(message) => empty(Some(message.into())),
                Ok(()) if !eligible(index, device) => empty(None),
                Ok(()) => session.extract(device).unwrap_or_else(|_| {
                    empty(Some("extract-apks failed. Check device compatibility and the generated split set".into()))
                }),
            };
            for item in selection
                .splits
                .iter()
                .chain(selection.files.values().flatten())
            {
                retained = retained
                    .checked_sub(item.len() + 32)
                    .context("Too many selected entries. Try fewer profiles")?;
            }
            selections.push(selection);
        }
        result.push(selections);
    }
    session.check()?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancels_running_children_and_rejects_excess_output() {
        // Re-enter only this test in the child. No Java or shell required.
        match env::var("RELDOC_TEST_CHILD").as_deref() {
            Ok("wait") => {
                fs::write("started", b"").unwrap();
                thread::sleep(Duration::from_secs(45));
                return;
            }
            Ok("overflow") => {
                println!("{}", "x".repeat(MAX_OUTPUT as usize + 1));
                return;
            }
            _ => {}
        }
        let cancel = AtomicBool::new(false);
        let session = Session {
            work: private_dir().unwrap(),
            java: env::current_exe().unwrap(),
            cancel: &cancel,
            deadline: Instant::now() + Duration::from_secs(30),
        };
        let child = |mode: &str| {
            let mut command = Command::new(&session.java);
            command
                .args([
                    "--nocapture",
                    "cancels_running_children_and_rejects_excess_output",
                ])
                .env("RELDOC_TEST_CHILD", mode);
            command
        };
        let overflow = session.run(child("overflow")).unwrap_err();
        assert!(overflow.to_string().contains("Excess tool output"));
        thread::scope(|scope| {
            scope.spawn(|| {
                while !session.work.path().join("started").is_file() {
                    assert!(Instant::now() < session.deadline);
                    thread::sleep(Duration::from_millis(10));
                }
                cancel.store(true, Ordering::Relaxed);
            });
            let result = session.run(child("wait")).unwrap_err();
            assert_eq!(result.to_string(), "Analysis cancelled");
        });
        let path = session.work.path().to_owned();
        drop(session);
        assert!(!path.exists());
    }

    #[test]
    fn size_ranges_must_be_machine_readable_and_unambiguous() {
        let range = parse_range("MIN,MAX\r\n104,305\r\n").unwrap();
        assert_eq!((range.min, range.max), (104, 305));
        for invalid in [
            "",
            "MIN,MAX\n5,3",
            "MIN,MAX\n5,6\n7,8",
            "5,6",
            "MIN,MAX\n0,0",
            "MIN,MAX\n100,18446744073709551615",
            "MIN,MAX\n2 MB,3 MB",
        ] {
            assert!(parse_range(invalid).is_err());
        }
    }
}
