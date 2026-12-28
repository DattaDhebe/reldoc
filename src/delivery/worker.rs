//! One sequential selector per built APK set. Only the JVM and loaded classes
//! survive between requests. Never reuse results, command objects or APKs.
use super::*;
use command_group::GroupChild;
use std::process::ChildStdin;

pub(super) enum Selector {
    Direct,
    Running(Worker),
    Failed,
}

impl Selector {
    pub(super) fn start(session: &Session<'_>) -> Self {
        Worker::start(session)
            .map(Self::Running)
            .unwrap_or(Self::Failed)
    }

    pub(super) fn select(&mut self, session: &Session<'_>, device: &Device) -> Selection {
        match self {
            Self::Direct => session
                .extract(device)
                .unwrap_or_else(|_| empty(Some(EXTRACT_FAILURE))),
            Self::Running(worker) => match worker.select(session, device) {
                Ok(selection) => selection,
                Err(_) => {
                    // Terminate this process. Keep completed rows and let a
                    // subsequent build start an independent selector.
                    *self = Self::Failed;
                    empty(Some(WORKER_FAILURE))
                }
            },
            Self::Failed => empty(Some(WORKER_FAILURE)),
        }
    }

    pub(super) fn finish(self, session: &Session<'_>, selections: &mut [Selection]) {
        if let Self::Running(worker) = self
            && worker.finish(session).is_err()
        {
            // A late non-zero exit makes the analysis incomplete. Keep the
            // independently validated paths so existing blockers stay visible.
            for row in selections.iter_mut().filter(|s| !s.splits.is_empty()) {
                row.error.get_or_insert_with(|| WORKER_FAILURE.to_owned());
            }
        }
    }
}

pub(super) struct Worker {
    child: Option<GroupChild>,
    input: Option<ChildStdin>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        // Cancellation, timeout, broken framing and early returns must also
        // reap the process on Unix. Do not signal an already-reaped group.
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Worker {
    pub(super) fn start(session: &Session<'_>) -> Result<Self> {
        fs::write(
            session.work.path().join("Select.java"),
            include_bytes!("Select.java"),
        )?;
        let mut cmd = session.java_command()?;
        cmd.args(["--source", "17", "-cp", "bundletool.jar", "Select.java"]);
        let mut child = session.spawn(cmd, Stdio::piped())?;
        let input = child.inner().stdin.take();
        Ok(Self {
            child: Some(child),
            input,
        })
    }

    fn wait_for(&mut self, session: &Session<'_>, result: Option<&Path>) -> Result<()> {
        let start = Instant::now();
        loop {
            session.check_child(start)?;
            if let Some(status) = self
                .child
                .as_mut()
                .context("Selector stopped")?
                .try_wait()?
            {
                self.child.take();
                ensure!(result.is_none() && status.success(), "Selector failed");
                return Ok(());
            }
            if let Some(path) = result
                && path.try_exists()?
            {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    pub(super) fn select(&mut self, session: &Session<'_>, device: &Device) -> Result<Selection> {
        let job = tempfile::Builder::new()
            .prefix("selected-")
            .tempdir_in(session.work.path())?;
        let name = job
            .path()
            .file_name()
            .and_then(|s| s.to_str())
            .context("Invalid working directory")?;
        let dir = job.path().join("splits");
        fs::create_dir(&dir)?;
        fs::write(job.path().join("profile.json"), serde_json::to_vec(device)?)?;
        let result = job.path().join("result");
        writeln!(self.input.as_mut().context("Selector stopped")?, "{name}")?;
        self.wait_for(session, Some(&result))?;
        let mut response = String::new();
        File::open(result)?
            .take(MAX_OUTPUT + 4)
            .read_to_string(&mut response)?;
        let size = match response.as_str() {
            "extract-error" => return Ok(empty(Some(EXTRACT_FAILURE))),
            "size-error" => None,
            text => {
                let csv = text.strip_prefix("ok\n").context("Invalid response")?;
                ensure!(csv.len() <= MAX_OUTPUT as usize, "Excess tool output");
                parse_range(csv).ok()
            }
        };
        Ok(match session.read_splits(&dir) {
            Ok((splits, files)) => selected(splits, files, size),
            Err(_) => empty(Some(EXTRACT_FAILURE)),
        })
    }

    pub(super) fn finish(mut self, session: &Session<'_>) -> Result<()> {
        drop(self.input.take());
        self.wait_for(session, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_worker_fails_closed_and_reaps_the_child() {
        // Re-enter this test in a real subprocess, without invoking Java.
        if let Ok(mode) = env::var("RELDOC_SELECTOR_TEST") {
            let mut name = String::new();
            std::io::stdin().read_line(&mut name).unwrap();
            let path = Path::new(name.trim());
            assert!(path.join("profile.json").is_file());
            let respond = |data: &[u8]| {
                fs::write(path.join("result.tmp"), data).unwrap();
                fs::rename(path.join("result.tmp"), path.join("result")).unwrap();
            };
            match mode.as_str() {
                "mid-build" => {
                    crate::demo::create(Path::new("fixture")).unwrap();
                    fs::copy("fixture/good.apk", path.join("splits/base-master.apk")).unwrap();
                    respond(b"ok\nMIN,MAX\n10,11\n");
                    let mut second = String::new();
                    std::io::stdin().read_line(&mut second).unwrap();
                    std::process::exit(1);
                }
                "cancel" => {
                    fs::write("started", "").unwrap();
                    thread::sleep(Duration::from_secs(30));
                }
                "lost" => std::process::exit(1),
                "malformed" => respond(b"unexpected"),
                "overflow" => respond(&vec![0u8; MAX_OUTPUT as usize + 4]),
                "finish" => respond(b"extract-error"),
                _ => unreachable!(),
            }
            let mut end = String::new();
            std::io::stdin().read_to_string(&mut end).unwrap();
            std::process::exit(1);
        }
        let device: Device =
            serde_json::from_str(include_str!("../../examples/devices/armv7-es.json")).unwrap();
        for mode in [
            "lost",
            "malformed",
            "overflow",
            "finish",
            "cancel",
            "mid-build",
        ] {
            let cancel = AtomicBool::new(false);
            let session = Session {
                work: private_dir(None).unwrap(),
                java: None,
                cancel: &cancel,
                deadline: Instant::now() + Duration::from_secs(20),
            };
            let mut command = Command::new(env::current_exe().unwrap());
            command
                .args([
                    "--nocapture",
                    "selection_worker_fails_closed_and_reaps_the_child",
                ])
                .env("RELDOC_SELECTOR_TEST", mode);
            let mut child = session.spawn(command, Stdio::piped()).unwrap();
            let input = child.inner().stdin.take();
            let mut worker = Worker {
                child: Some(child),
                input,
            };
            if mode == "mid-build" {
                let mut selector = Selector::Running(worker);
                let mut rows: Vec<_> = (0..3).map(|_| selector.select(&session, &device)).collect();
                selector.finish(&session, &mut rows);
                assert_eq!(rows[0].splits, ["base-master.apk"]);
                assert_eq!(rows[0].download.as_ref().unwrap().max, 11);
                for missing in &rows[1..] {
                    assert_eq!(missing.error.as_deref(), Some(WORKER_FAILURE));
                    assert!(missing.splits.is_empty() && missing.download.is_none());
                }
                continue;
            } else if mode == "cancel" {
                thread::scope(|scope| {
                    scope.spawn(|| {
                        while !session.work.path().join("started").exists() {
                            assert!(Instant::now() < session.deadline);
                            thread::sleep(Duration::from_millis(10));
                        }
                        cancel.store(true, Ordering::Relaxed);
                    });
                    let err = worker.select(&session, &device).unwrap_err();
                    assert_eq!(err.to_string(), "Analysis cancelled");
                });
            } else if mode == "finish" {
                let selection = worker.select(&session, &device).unwrap();
                assert_eq!(selection.error.as_deref(), Some(EXTRACT_FAILURE));
                assert!(selection.splits.is_empty() && selection.download.is_none());
                assert!(worker.finish(&session).is_err());
                continue;
            } else {
                assert!(worker.select(&session, &device).is_err(), "{mode}");
            }
            drop(worker);
            session.work.close().unwrap();
        }
    }
}
