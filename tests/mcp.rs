//! A real, independent MCP stdio client. It intentionally shares neither the
//! server SDK nor the engine, so wire and CLI regressions are observable here.
use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const BIN: &str = env!("CARGO_BIN_EXE_reldoc");
const TIMEOUT: Duration = Duration::from_secs(20);

#[path = "mcp/coverage.rs"]
mod coverage;
#[path = "mcp/locales.rs"]
mod locales;

struct Client {
    child: Child,
    messages: Receiver<String>,
    next: u64,
    response_timeout: Duration,
}

impl Client {
    fn connect(root: &Path) -> Self {
        Self::start(root, Command::new(BIN))
    }

    fn start(root: &Path, mut command: Command) -> Self {
        let mut child = command
            .args(["mcp", "--root"])
            .arg(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (send, messages) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                if send.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        let mut client = Self {
            child,
            messages,
            next: 1,
            response_timeout: TIMEOUT,
        };
        let init = client.request(
            "initialize",
            json!({
                "protocolVersion":"2025-11-25", "capabilities":{},
                "clientInfo":{"name":"reldoc-integration","version":"1"}
            }),
        );
        assert_eq!(init["result"]["serverInfo"]["name"], "reldoc");
        assert_eq!(init["result"]["protocolVersion"], "2025-11-25");
        assert!(init["result"]["capabilities"]["tools"].is_object());
        client.send(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        client
    }

    fn send(&mut self, data: Value) {
        let input = self.child.stdin.as_mut().unwrap();
        writeln!(input, "{data}").unwrap();
        input.flush().unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        self.send(json!({"jsonrpc":"2.0","method":method,"id":self.next,"params":params}));
        let line = self
            .messages
            .recv_timeout(self.response_timeout)
            .expect("MCP response");
        if method == "tools/call" {
            assert!(line.len() < 65536, "Oversized MCP result");
        }
        let response: Value =
            serde_json::from_str(&line).expect("stdout must contain only protocol messages");
        assert_eq!(response["jsonrpc"], "2.0");
        assert_eq!(response["id"], self.next, "{response}");
        response
    }

    fn call(&mut self, name: &str, args: &Value) -> Value {
        self.request("tools/call", json!({"name":name,"arguments":args}))
    }

    fn success(&mut self, name: &str, args: &Value) -> Value {
        let response = self.call(name, args);
        let result = &response["result"];
        assert_eq!(result["isError"], false, "{response}");
        let text: Value =
            serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(text, result["structuredContent"]);
        text
    }

    fn finish(mut self) {
        drop(self.child.stdin.take());
        let now = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            assert!(now.elapsed() < TIMEOUT, "MCP server ignored EOF");
            thread::sleep(Duration::from_millis(10));
        }
        assert!(self.messages.recv_timeout(TIMEOUT).is_err(), "Extra stdout");
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn demo(root: &Path) {
    let output = Command::new(BIN)
        .args(["demo", "--out"])
        .arg(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn analysis_command(root: &Path, mut cmd: Command, input: &Value) -> Command {
    let verify = input["fix"].is_string();
    cmd.current_dir(root)
        .arg(if verify { "verify" } else { "compare" })
        .arg(input["baseline"].as_str().unwrap())
        .arg(input["candidate"].as_str().unwrap());
    if let Some(fix) = input["fix"].as_str() {
        cmd.arg(fix);
    }
    for field in ["policy", "devices", "locale"] {
        if let Some(v) = input[field].as_str() {
            cmd.arg(format!("--{field}")).arg(v);
        }
    }
    cmd
}

fn cli(root: &Path, cmd: Command, input: &Value, format: &str, expected: i32) -> String {
    let output = analysis_command(root, cmd, input)
        .args(["--format", format])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(expected),
        "{input}: {}{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn cli_json(root: &Path, cmd: Command, input: &Value, expected: i32) -> Value {
    let report: Value = serde_json::from_str(&cli(root, cmd, input, "json", expected)).unwrap();
    assert_eq!(report["exit_code"], expected);
    assert_eq!(report["schema_version"], 1);
    report
}

fn args() -> Value {
    json!({"baseline":"good.apk", "candidate":"broken.apk", "policy":"policy.json"})
}

fn report(client: &mut Client, mut input: Value, schema: &Value) -> String {
    let validator = jsonschema::validator_for(schema).unwrap();
    let mut text = String::new();
    let mut digest = Value::Null;
    input["limit"] = json!(1024);
    loop {
        let part = client.success("generate_release_report", &input);
        validator.validate(&part).unwrap();
        if digest.is_null() {
            digest = part["sha256"].clone();
        }
        assert_eq!(part["sha256"], digest);
        assert_eq!(part["offset"], text.len());
        assert!(part["text"].as_str().unwrap().len() <= 1024);
        text.push_str(part["text"].as_str().unwrap());
        if part["next_offset"].is_null() {
            assert_eq!(part["total"], text.len());
            break;
        }
        assert!(!part["text"].as_str().unwrap().is_empty());
        input["offset"] = part["next_offset"].clone();
    }
    assert_eq!(digest, format!("{:x}", Sha256::digest(text.as_bytes())));
    text
}

#[test]
fn j_legacy_handshake_and_eight_schema_validated_tools_match_cli() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("試験 builds/نسخة ٢");
    demo(&root);
    let mut client = Client::connect(&root);
    let listed = client.request("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 8);
    let schema = Command::new(BIN).args(["schema", "mcp"]).output().unwrap();
    assert!(schema.status.success());
    let published: Value = serde_json::from_slice(&schema.stdout).unwrap();
    assert_eq!(published["tools"], listed["result"]["tools"]);
    let mut input = args();
    input["locale"] = json!("es-MX");
    assert_demo_tools(&mut client, &root, tools, &input, "fixed.apk");
    client.finish();
}

fn assert_demo_tools(
    client: &mut Client,
    root: &Path,
    tools: &[Value],
    pair: &Value,
    fix: &str,
) -> (Value, Value) {
    let mut names = BTreeSet::new();
    let compare = cli_json(root, Command::new(BIN), pair, 1);
    let mut triple = pair.clone();
    triple["fix"] = json!(fix);
    let verify = cli_json(root, Command::new(BIN), &triple, 0);
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        assert!(names.insert(name));
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        let (mut input, expected) = if name == "verify_fix" {
            (triple.clone(), &verify)
        } else {
            (pair.clone(), &compare)
        };
        jsonschema::validator_for(&tool["inputSchema"])
            .unwrap()
            .validate(&input)
            .unwrap();
        if name == "generate_release_report" {
            let bytes = report(client, input, &tool["outputSchema"]);
            assert_eq!(serde_json::from_str::<Value>(&bytes).unwrap(), compare);
            let mut md = triple.clone();
            md["format"] = json!("markdown");
            let markdown = report(client, md, &tool["outputSchema"]);
            assert_eq!(
                markdown.trim_end(),
                cli(root, Command::new(BIN), &triple, "markdown", 0).trim_end()
            );
            if verify["locale"] == "ar" {
                assert!(markdown.contains("التحقق"));
                assert!(markdown.contains("\u{2066}lib/armeabi-v7a/libvoice\\.so\u{2069}"));
                assert_eq!(
                    markdown.matches('\u{2066}').count(),
                    markdown.matches('\u{2069}').count()
                );
            }
            continue;
        }
        let validator = jsonschema::validator_for(&tool["outputSchema"]).unwrap();
        let mut rows = Vec::new();
        input["limit"] = json!(2);
        loop {
            let result = client.success(name, &input);
            validator.validate(&result).unwrap();
            assert_eq!(result["simulated"], true);
            assert_eq!(
                result["device_profiles_requested"],
                pair["devices"].is_string()
            );
            for field in ["status", "exit_code", "schema_version", "locale"] {
                assert_eq!(result[field], expected[field]);
            }
            assert_eq!(
                result["archive_delta"],
                expected["comparison"]["sizes"]["archive_delta"]
            );
            assert_eq!(
                result["profile_count"],
                expected["comparison"]["devices"].as_array().unwrap().len()
            );
            assert_eq!(result["offset"], rows.len());
            let page = result["items"].as_array().unwrap();
            assert!(page.len() <= 2);
            rows.extend_from_slice(page);
            if result["next_offset"].is_null() {
                assert_eq!(result["total"], rows.len());
                break;
            }
            assert_eq!(result["next_offset"], rows.len());
            assert!(!page.is_empty());
            input["offset"] = result["next_offset"].clone();
        }
        let c = &expected["comparison"];
        let wanted = match name {
            "compare_builds" => c["findings"].clone(),
            "check_device_compatibility" => c["devices"].clone(),
            "check_native_libraries" => c["libraries"].clone(),
            "explain_size_growth" => {
                let mut items = Vec::new();
                for (kind, data) in [("device",&c["devices"]), ("category",&c["sizes"]["categories"]), ("entry",&c["sizes"]["entries"])] {
                    for value in data.as_array().unwrap() {
                        items.push(json!({"kind":kind, "value":value}));
                    }
                }
                Value::Array(items)
            }
            "trace_dependency_change" => c["ownership"].clone(),
            "suggest_regression_tests" => Value::Array(c["findings"].as_array().unwrap().iter().map(|f| {
                json!({"id":f["id"],"profile":f["profile"],"module":f["module"],"abi":f["abi"],"path":f["path"],"test":f["test"]})
            }).collect()),
            "verify_fix" => expected["verification"]["changes"].clone(),
            _ => panic!("Unexpected tool {name}"),
        };
        assert_eq!(Value::Array(rows), wanted, "{name}");
    }
    (compare, verify)
}

#[test]
fn all_eight_tools_preserve_incomplete_analysis_even_on_empty_pages() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    demo(root);
    // Identical APKs have no regressions but cannot supply download estimates.
    let policy = json!({"schema_version": 1, "max_download_growth_bytes": 1});
    fs::write(root.join("budget.json"), policy.to_string()).unwrap();
    let mut client = Client::connect(root);
    let listed = client.request("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 8);
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        let mut input = json!({
            "baseline":"good.apk", "candidate":"good.apk", "policy":"budget.json"
        });
        let comparisons = if name == "verify_fix" {
            input["fix"] = json!("fixed.apk");
            2
        } else {
            1
        };
        let result = client.success(name, &input);
        assert_eq!(result["status"], "incomplete", "{name}");
        assert_eq!(result["exit_code"], 2, "{name}");
        let profiles = result["profile_count"].as_u64().unwrap();
        assert!(profiles > 0);
        assert_eq!(result["error_count"], profiles * comparisons, "{name}");
        assert!(result["first_error"].is_string(), "{name}");
        if matches!(name, "check_native_libraries" | "trace_dependency_change") {
            assert_eq!(result["items"], json!([]), "{name}");
        }
    }
    client.finish();
}

#[test]
fn i_j_relative_unicode_paths_and_ordered_locales() {
    let tmp = tempfile::tempdir().unwrap();
    let mut client = Client::connect(tmp.path());
    // The files appear only after the handshake.
    let folder = "試験 builds/نسخة ٢";
    let release = tmp.path().join(folder);
    demo(&release);
    fs::create_dir(release.join("devices")).unwrap();
    let locales = json!(["ar-EG", "es-419", "zh-Hant-TW"]);
    let profile = json!({"supportedAbis":["armeabi-v7a","x86_64"],"supportedLocales":locales,
        "screenDensity":320,"sdkVersion":28});
    fs::write(release.join("devices/هاتف.json"), profile.to_string()).unwrap();
    let mut input = json!({
        "baseline": format!("{folder}/good.apk"),
        "candidate": format!("{folder}/broken.apk"),
        "policy": format!("{folder}/policy.json"),
        "devices": format!("{folder}/devices")
    });
    let devices = client.success("check_device_compatibility", &input);
    assert_eq!(devices["device_profiles_requested"], true);
    assert_eq!(devices["items"][0]["profile"], "هاتف");
    assert_eq!(devices["items"][0]["supported_locales"], locales);
    let en = client.success("compare_builds", &input);
    input["locale"] = json!("es");
    input["devices"] = json!(format!("{folder}/devices/هاتف.json"));
    let es = client.success("compare_builds", &input);
    assert_eq!(en["exit_code"], 1);
    for field in [
        "exit_code",
        "status",
        "profile_count",
        "archive_delta",
        "finding_count",
    ] {
        assert_eq!(en[field], es[field]);
    }
    assert_eq!(en["items"][0]["id"], es["items"][0]["id"]);
    assert_ne!(en["items"][0]["message"], es["items"][0]["message"]);
    client.finish();
}

#[test]
fn j_invalid_arguments_and_cancellation_leave_session_usable() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("builds");
    demo(&root);
    let mut client = Client::connect(&root);
    for (name, bad) in [
        ("unknown", args()),
        ("verify_fix", args()),
        ("compare_builds", json!({})),
        (
            "check_native_libraries",
            json!({"baseline":1, "candidate":"good.apk"}),
        ),
        (
            "generate_release_report",
            json!({"baseline":"good.apk","candidate":"good.apk","out":"report.md"}),
        ),
    ] {
        assert_eq!(client.call(name, &bad)["error"]["code"], -32602);
    }
    for (key, value) in [
        ("limit", json!(101)),
        ("offset", json!(-1)),
        ("java", json!("fake.exe")),
        ("bundletool", json!("fake.jar")),
    ] {
        let mut input = args();
        input[key] = value;
        assert_eq!(
            client.call("compare_builds", &input)["error"]["code"],
            -32602
        );
    }
    assert!(!root.join("report.md").exists());
    // A long copy leaves time to cancel before decoding can start. Send both
    // protocol messages together so the test never depends on a sleep interval.
    fs::File::create(root.join("large.apk"))
        .unwrap()
        .set_len(128 << 20)
        .unwrap();
    let request = json!({"jsonrpc":"2.0","method":"tools/call","id":10000,"params":{
        "name":"compare_builds","arguments":{"baseline":"large.apk","candidate":"broken.apk"}
    }});
    let cancel = json!({"jsonrpc":"2.0","method":"notifications/cancelled",
        "params":{"requestId":10000,"reason":"test"}});
    let stdin = client.child.stdin.as_mut().unwrap();
    stdin
        .write_all(format!("{request}\n{cancel}\n").as_bytes())
        .unwrap();
    stdin.flush().unwrap();
    assert!(client.request("ping", json!({}))["result"].is_object());
    let now = Instant::now();
    loop {
        let response = client.call("compare_builds", &args());
        if response["result"]["isError"] == false {
            assert_eq!(response["result"]["structuredContent"]["exit_code"], 1);
            break;
        }
        assert!(response.to_string().contains("already running") && now.elapsed() < TIMEOUT);
        thread::sleep(Duration::from_millis(10));
    }
    // The SDK must suppress any late response for the cancelled request.
    client.finish();
}

#[test]
fn k_capability_and_resource_limits_leave_inputs_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("builds");
    demo(&root);
    let before = fs::read(root.join("good.apk")).unwrap();
    let outside = tmp.path().join("outside.apk");
    fs::write(&outside, &before).unwrap();
    let mut invalid = zip::ZipWriter::new_append(std::io::Cursor::new(before.clone())).unwrap();
    invalid
        .start_file("../escapes.txt", zip::write::SimpleFileOptions::default())
        .unwrap();
    invalid.write_all(b"private-fixture-bytes").unwrap();
    let invalid = invalid.finish().unwrap().into_inner();
    fs::write(root.join("invalid.apk"), &invalid).unwrap();
    fs::write(root.join("huge.json"), vec![b' '; (1 << 20) + 1]).unwrap();
    fs::create_dir(root.join("profiles")).unwrap();
    for index in 0..65 {
        fs::write(
            root.join(format!("profiles/{index}.json")),
            include_bytes!("../examples/devices/armv7-es.json"),
        )
        .unwrap();
    }
    let mut client = Client::connect(&root);
    let mut reject = |field: &str, path: &str| {
        let mut input = args();
        input[field] = json!(path);
        let response = client.call("compare_builds", &input);
        assert_eq!(response["result"]["isError"], true, "{response}");
        assert!(!response.to_string().contains("private-fixture-bytes"));
        assert!(
            !response
                .to_string()
                .contains(tmp.path().file_name().unwrap().to_str().unwrap())
        );
    };
    for path in [
        "../outside.apk",
        "sub/../../outside.apk",
        "/outside.apk",
        r"..\outside.apk",
        r"C:\outside.apk",
        outside.to_str().unwrap(),
        "good.apk:secret.apk",
    ] {
        reject("baseline", path);
    }
    reject("devices", "profiles");
    reject("candidate", "invalid.apk");
    reject("policy", "huge.json");
    reject("ownership", "../bad.json");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, root.join("linked.apk")).unwrap();
        std::os::unix::fs::symlink(tmp.path(), root.join("linked")).unwrap();
        reject("baseline", "linked.apk");
        reject("baseline", "linked/outside.apk");
        fs::create_dir(root.join("linked-devices")).unwrap();
        fs::write(
            tmp.path().join("valid.json"),
            include_bytes!("../examples/devices/armv7-es.json"),
        )
        .unwrap();
        std::os::unix::fs::symlink(
            tmp.path().join("valid.json"),
            root.join("linked-devices/out.json"),
        )
        .unwrap();
        reject("devices", "linked-devices");
    }
    #[cfg(windows)]
    if std::os::windows::fs::symlink_file(&outside, root.join("linked.apk")).is_ok() {
        reject("baseline", "linked.apk");
    }
    assert_eq!(client.success("compare_builds", &args())["exit_code"], 1);
    client.finish();
    assert_eq!(fs::read(root.join("good.apk")).unwrap(), before);
    assert_eq!(fs::read(root.join("invalid.apk")).unwrap(), invalid);
    assert!(!tmp.path().join("escapes.txt").exists());
    assert_eq!(fs::read(outside).unwrap(), before);
}

#[test]
#[ignore = "additional MCP check against source-built Android fixtures. See docs/mcp.md"]
fn j_l_real_bundletool_over_stdio() {
    let sample = std::env::var_os("RELDOC_SAMPLE_DIR")
        .expect("Set RELDOC_SAMPLE_DIR to the output directory of examples/android/Build.java");
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for name in ["good.aab", "broken.aab", "fixed.aab"] {
        fs::copy(Path::new(&sample).join(name), root.join(name)).unwrap();
    }
    fs::copy("examples/android/policy.json", root.join("policy.json")).unwrap();
    fs::copy("examples/devices/armv7-es.json", root.join("armv7-es.json")).unwrap();
    coverage::required_aab(root);
    let mut client = Client::connect(root);
    client.response_timeout = Duration::from_secs(610);
    let mut input = json!({
        "baseline":"good.aab", "candidate":"broken.aab", "devices":"armv7-es.json",
        "policy":"policy.json"
    });
    // One genuine selection on each interface per language. Each additional
    // MCP request would rebuild and remeasure the APK sets.
    let mut run = |tag: &str| {
        input["locale"] = json!(tag);
        let cli = cli_json(root, Command::new(BIN), &input, 1);
        let device = client.success("check_device_compatibility", &input);
        println!("Real AAB selection {tag} {device}");
        assert_eq!(device["simulated"], false);
        for key in ["locale", "status", "exit_code"] {
            assert_eq!(device[key], cli[key]);
        }
        assert_eq!(
            device["archive_delta"],
            cli["comparison"]["sizes"]["archive_delta"]
        );
        assert_eq!(device["items"], cli["comparison"]["devices"]);
        let row = &device["items"][0];
        assert_eq!(row["profile"], "armv7-es");
        assert_eq!(row["supported_locales"], json!(["es"]));
        for side in ["baseline", "candidate"] {
            let selection = &row[side];
            assert_eq!(selection["tool_version"], "1.18.3");
            assert_eq!(selection["abi"], "armeabi-v7a");
            assert_eq!(
                selection["splits"],
                json!(["base-armeabi_v7a.apk", "base-master.apk"])
            );
            assert!(selection["download"]["min"].as_u64().unwrap() > 0);
            assert!(selection["download"]["max"].as_u64().unwrap() > 0);
        }
        assert_eq!(
            row["download_delta"],
            row["candidate"]["download"]["max"].as_i64().unwrap()
                - row["baseline"]["download"]["max"].as_i64().unwrap()
        );
        cli
    };
    let en = run("en");
    locales::assert_translation(&en, run("ar-EG"), "ar");
    let es = run("es-MX");
    input["fix"] = json!("fixed.aab");
    let verified = client.success("verify_fix", &input);
    println!("Real AAB verification {verified}");
    assert_eq!(verified["exit_code"], 0);
    assert_eq!(verified["items"][0]["state"], "resolved");
    let finding = &verified["items"][0]["finding"];
    assert_eq!(finding["id"], "NATIVE_MISSING");
    assert_eq!(finding["path"], "lib/armeabi-v7a/libvoice.so");
    assert_eq!(finding, &es["comparison"]["findings"][0]);
    locales::assert_translation(&en, es, "es");
    client.finish();
}
