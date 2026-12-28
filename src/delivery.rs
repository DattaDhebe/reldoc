//! Device delivery is observed from APKs selected by a pinned copy of bundletool.
//! All child processes work in a private directory with a public test fixture.
use crate::{Device, archive};
use anyhow::{Context, Result, ensure};
use command_group::{CommandGroup, GroupChild};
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
mod worker;
use worker::Selector;

pub const VERSION: &str = "1.18.3";
pub const JAR_SHA256: &str = "a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29";
const FIXTURE: &[u8] = include_bytes!("../examples/android/public-test-only.p12");
const FIXTURE_SHA256: &str = "72fff4516363e141dcea5101b0de0571f4e1032b83abd9fb4e8ca8a73bde7ce4";
const JAVA_HELP: &str = "Java unavailable. Set RELDOC_JAVA to the JDK 17 java executable";
const MAX_SPLITS: usize = 512;
const MAX_OUTPUT: u64 = 64 * 1024;
const MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const EXTRACT_FAILURE: &str =
    "extract-apks failed. Check device compatibility and the generated split set";
const WORKER_FAILURE: &str =
    "Device selection stopped. Check JDK 17 and temporary storage and retry";
type SplitFiles = BTreeMap<String, Vec<String>>;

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
    java: Option<PathBuf>,
    cancel: &'a AtomicBool,
    deadline: Instant,
}

fn private_dir(parent: Option<&Path>) -> Result<tempfile::TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("reldoc-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    match parent {
        Some(path) => builder.tempdir_in(std::path::absolute(path)?),
        None => builder.tempdir(),
    }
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
            .context(JAVA_HELP)?
    };
    ensure!(resolved.is_file(), JAVA_HELP);
    resolved.canonicalize().context(JAVA_HELP)
}

// The same public test fixture keeps signature sizes comparable across builds
// and MCP pages. A changed copy must never reach bundletool.
fn verify_fixture(bytes: &[u8]) -> Result<()> {
    ensure!(
        format!("{:x}", Sha256::digest(bytes)) == FIXTURE_SHA256,
        "Unexpected public signing fixture digest. Reinstall RelDoc from a trusted source"
    );
    Ok(())
}

fn stage_fixture(dir: &Path, bytes: &[u8]) -> Result<()> {
    verify_fixture(bytes)?;
    fs::write(dir.join("temporary.p12"), bytes)
        .context("Cannot stage the public RelDoc signing fixture")
}

fn is_java_17(output: &str) -> bool {
    let mut words = output.lines().next().unwrap_or_default().split_whitespace();
    matches!(words.next(), Some("openjdk" | "java"))
        && words.next().is_some_and(|v| {
            let mut parts = v.split('.');
            parts.next() == Some("17") && parts.all(|p| p.parse::<u32>().is_ok())
        })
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
        ensure!(source.is_file());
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

    fn spawn(&self, mut cmd: Command, stdin: Stdio) -> Result<GroupChild> {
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
            .stdin(stdin)
            .stdout(File::create(&stdout)?)
            .stderr(Stdio::null())
            .group();
        // Closing the Windows job also terminates AAPT2 if the client exits
        // abruptly before cooperative cancellation can run.
        #[cfg(windows)]
        group.kill_on_drop(true);
        Ok(group.spawn()?)
    }

    fn check_child(&self, started: Instant) -> Result<()> {
        self.check()?;
        ensure!(
            started.elapsed() < Duration::from_secs(120),
            "Tool timed out"
        );
        ensure!(
            fs::metadata(self.work.path().join("stdout"))?.len() <= MAX_OUTPUT,
            "Excess tool output"
        );
        Ok(())
    }

    fn run(&self, cmd: Command) -> Result<String> {
        let mut child = self.spawn(cmd, Stdio::null())?;
        let started = Instant::now();
        let finished = (|| -> Result<std::process::ExitStatus> {
            loop {
                self.check_child(started)?;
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
        File::open(self.work.path().join("stdout"))?
            .take(MAX_OUTPUT + 1)
            .read_to_string(&mut result)?;
        ensure!(result.len() <= MAX_OUTPUT as usize, "Excess tool output");
        Ok(result)
    }

    fn java_command(&self) -> Result<Command> {
        let mut cmd = Command::new(self.java.as_deref().context(JAVA_HELP)?);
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
        Ok(cmd)
    }

    fn check_java(&self) -> Result<()> {
        let mut cmd = self.java_command()?;
        cmd.arg("--version");
        ensure!(is_java_17(&self.run(cmd)?), JAVA_HELP);
        Ok(())
    }

    // A minimal runtime can still run bundletool's original per-device CLI.
    // Decide before sending work. Never retry a failed selection as a success.
    fn has_compiler(&self) -> bool {
        let Ok(mut cmd) = self.java_command() else {
            return false;
        };
        cmd.arg("--list-modules");
        self.run(cmd)
            .is_ok_and(|list| list.lines().any(|line| line.starts_with("jdk.compiler@")))
    }

    fn bundletool(&self, args: &[&str]) -> Result<String> {
        let mut cmd = self.java_command()?;
        cmd.args(["-jar", "bundletool.jar"]).args(args);
        self.run(cmd)
    }

    fn stage_jar(&self, tools: &Tools) -> Result<()> {
        let jar = tools
            .bundletool
            .as_deref()
            .context("Set RELDOC_BUNDLETOOL to bundletool-all-1.18.3.jar")?;
        self.stage(jar, "bundletool.jar", 64 * 1024 * 1024, JAR_SHA256)
            .context("Cannot verify bundletool. Configure the official bundletool-all-1.18.3.jar")
    }

    fn check_bundletool(&self) -> Result<()> {
        let version = self
            .bundletool(&["version"])
            .context("Cannot start bundletool. Check the JDK 17 java executable")?;
        ensure!(version.trim() == VERSION, "Use bundletool 1.18.3");
        Ok(())
    }

    // Only called after stage_jar verifies the pin. Check the host tool
    // bundletool will use, including execution on the chosen scratch volume.
    fn check_aapt2(&self) -> Result<()> {
        let member = match env::consts::OS {
            "windows" => "windows/aapt2.exe",
            "macos" => "macos/aapt2",
            "linux" => "linux/aapt2",
            _ => anyhow::bail!("Unsupported AAPT2 host"),
        };
        let mut jar = zip::ZipArchive::new(File::open(self.work.path().join("bundletool.jar"))?)?;
        let mut entry = jar.by_name(member)?;
        let size = entry.size();
        ensure!(size > 0 && size <= 32 * 1024 * 1024);
        let exe = self
            .work
            .path()
            .join(format!("aapt2{}", env::consts::EXE_SUFFIX));
        let mut dest = File::create_new(&exe)?;
        ensure!(std::io::copy(&mut entry.by_ref().take(size + 1), &mut dest)? == size);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            dest.set_permissions(fs::Permissions::from_mode(0o700))?;
        }
        drop(dest);
        let mut cmd = Command::new(exe);
        cmd.arg("version");
        // AAPT2 can write its version to stderr. A successful exit proves
        // the pinned host binary can run on this volume.
        self.run(cmd)?;
        Ok(())
    }

    fn prepare(&self, tools: &Tools) -> Result<()> {
        self.stage_jar(tools)?;
        self.check_bundletool()?;
        stage_fixture(self.work.path(), FIXTURE)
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
        let (splits, files) = self.read_splits(dir.path())?;
        let download = self
            .bundletool(&[
                "get-size",
                "total",
                "--apks=build.apks",
                "--device-spec=profile.json",
            ])
            .and_then(|output| parse_range(&output))
            .ok();
        Ok(selected(splits, files, download))
    }

    fn read_splits(&self, dir: &Path) -> Result<(Vec<String>, SplitFiles)> {
        let mut splits = vec![];
        let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut count = 0;
        for file in fs::read_dir(dir)? {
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
        Ok((splits, files))
    }
}

fn empty(error: Option<&str>) -> Selection {
    Selection {
        splits: vec![],
        files: BTreeMap::new(),
        download: None,
        tool_version: VERSION.into(),
        error: error.map(str::to_owned),
    }
}

fn selected(splits: Vec<String>, files: SplitFiles, download: Option<Range>) -> Selection {
    Selection {
        splits,
        files,
        error: download
            .is_none()
            .then(|| "get-size total failed. Check the device specification and APK set".into()),
        download,
        tool_version: VERSION.into(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Probe {
    Ok,
    Missing,
    Error,
    Skipped,
}

impl Probe {
    fn result(ok: bool) -> Self {
        if ok { Self::Ok } else { Self::Error }
    }
}

pub(crate) struct Setup {
    pub temp_dir: Probe,
    pub java: Probe,
    pub jar: Probe,
    pub version: Probe,
    pub aapt2: Probe,
    pub fixture: Probe,
}

/// Probe all independent prerequisites even if one fails. Never expose raw
/// subprocess output, configured paths or OS error details to the renderer.
pub(crate) fn probe_setup(tools: &Tools, parent: Option<&Path>) -> Setup {
    let java = resolve_java(tools.java.as_deref()).ok();
    let mut setup = Setup {
        temp_dir: Probe::Error,
        java: if java.is_some() {
            Probe::Skipped
        } else {
            Probe::Missing
        },
        jar: if tools.bundletool.as_deref().is_some_and(Path::is_file) {
            Probe::Skipped
        } else {
            Probe::Missing
        },
        version: Probe::Skipped,
        aapt2: Probe::Skipped,
        fixture: Probe::result(verify_fixture(FIXTURE).is_ok()),
    };
    let Ok(work) = private_dir(parent) else {
        return setup;
    };
    if fs::write(work.path().join("probe"), b"reldoc").is_err() {
        return setup;
    }
    let session = Session {
        work,
        java,
        cancel: &AtomicBool::new(false),
        deadline: Instant::now() + Duration::from_secs(60),
    };
    if session.java.is_some() {
        setup.java = Probe::result(session.check_java().is_ok());
    }
    if setup.jar != Probe::Missing {
        setup.jar = Probe::result(session.stage_jar(tools).is_ok());
    }
    if setup.jar == Probe::Ok {
        if setup.java == Probe::Ok {
            setup.version = Probe::result(session.check_bundletool().is_ok());
        }
        setup.aapt2 = Probe::result(session.check_aapt2().is_ok());
    }
    setup.temp_dir = Probe::result(session.work.close().is_ok());
    setup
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
        work: private_dir(None)?,
        java: Some(resolve_java(tools.java.as_deref())?),
        cancel,
        deadline: Instant::now() + Duration::from_secs(600),
    };
    session.prepare(tools)?;
    let mut result = Vec::new();
    let mut compiler = None;
    let mut retained = 64 * 1024 * 1024usize;
    for (index, (path, digest)) in paths.iter().zip(hashes).enumerate() {
        session.check()?;
        let build = session.build(path, digest);
        let mut selections = Vec::new();
        let supported: Vec<_> = devices.iter().map(|d| eligible(index, d)).collect();
        // A single eligible device does not justify a source-launcher startup.
        // Each build gets a fresh process, and each device a fresh selection.
        let mut selector = if build.is_ok()
            && supported.iter().filter(|&&ok| ok).count() > 1
            && *compiler.get_or_insert_with(|| session.has_compiler())
        {
            Selector::start(&session)
        } else {
            Selector::Direct
        };
        for (device, supported) in devices.iter().zip(supported) {
            session.check()?;
            let selection = match build {
                Err(message) => empty(Some(message)),
                Ok(()) if !supported => empty(None),
                Ok(()) => selector.select(&session, device),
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
        selector.finish(&session, &mut selections);
        result.push(selections);
    }
    session.check()?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signing_fixture_must_match_before_staging() {
        let work = private_dir(None).unwrap();
        let path = work.path().join("temporary.p12");
        let mut altered = FIXTURE.to_vec();
        altered[0] ^= 1;
        let err = stage_fixture(work.path(), &altered).unwrap_err();
        assert!(err.to_string().contains("fixture digest"));
        assert!(!path.exists());
        stage_fixture(work.path(), FIXTURE).unwrap();
        assert_eq!(fs::read(path).unwrap(), FIXTURE);
    }

    #[test]
    fn java_version_is_checked_independently_of_bundletool() {
        assert!(is_java_17("openjdk 17.0.21.1 2026-11-17\r\nRuntime"));
        assert!(is_java_17("java 17 2021-09-14 LTS"));
        for invalid in [
            "",
            "java 1.8.0",
            "java 21",
            "openjdk 170",
            "java 17.x",
            "other 17",
        ] {
            assert!(!is_java_17(invalid));
        }
    }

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
            work: private_dir(None).unwrap(),
            java: Some(env::current_exe().unwrap()),
            cancel: &cancel,
            deadline: Instant::now() + Duration::from_secs(30),
        };
        let child = |mode: &str| {
            let mut command = Command::new(session.java.as_ref().unwrap());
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
