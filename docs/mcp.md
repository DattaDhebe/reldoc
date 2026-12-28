# Use RelDoc from an MCP client

Run `reldoc demo --out ./demo` once. Let the client launch `reldoc mcp --root ./demo` from that directory’s parent. A terminal started by hand waits for a protocol message. The [official Rust SDK](https://github.com/modelcontextprotocol/rust-sdk) handles the stdio protocol. RelDoc opens the configured root at startup and reads project files only in response to a tool call.

## Client configuration

Replace the example paths with your installed executable and demo directory. Use the paths visible to the client process, including inside a container or remote development environment. Choose the configuration that matches your client.

Add a server in [Codex configuration](https://developers.openai.com/codex/mcp) at `~/.codex/config.toml`.

```toml
[mcp_servers.reldoc]
command = "/home/me/.cargo/bin/reldoc"
args = ["mcp", "--root", "/home/me/release builds/demo"]
tool_timeout_sec = 610
```

For [VS Code](https://code.visualstudio.com/docs/agents/reference/mcp-configuration#standard-io-stdio-servers), use the editor's `.vscode/mcp.json` file. Forward slashes also work in Windows JSON paths.

```json
{
  "servers": {
    "reldoc": {
      "type": "stdio",
      "command": "C:/Users/me/.cargo/bin/reldoc.exe",
      "args": ["mcp", "--root", "D:/release builds/demo"]
    }
  }
}
```

If you use [Copilot's portable configuration](https://code.visualstudio.com/docs/agents/reference/mcp-configuration#portable-configuration), put this entry in `.mcp.json` at the workspace root instead. Choose just one format.

```json
{
  "mcpServers": {
    "reldoc": {
      "type": "stdio",
      "command": "C:/Users/me/.cargo/bin/reldoc.exe",
      "args": ["mcp", "--root", "D:/release builds/demo"],
      "tools": ["*"]
    }
  }
}
```

Restart the client and enable the server. To disconnect, remove the entry and stop the server in the client. To analyze bundles for specific profiles, append `"--java", "/opt/jdk/bin/java", "--bundletool", "/opt/android/bundletool-all-1.18.3.jar"` to the server's argument list. Use absolute, trusted paths outside the project. See the [Android walkthrough](android.md) for prerequisites. Tool callers cannot select executables, change the root or supply an output path.

## First request

Ask your assistant to run `compare_builds` on `good.apk` and `broken.apk` with `policy.json`, then run `verify_fix` using `fixed.apk`. Expect a policy failure for the missing ARMv7 library followed by a resolved finding. A runtime playback test is still needed.

After the protocol handshake the verification request on the wire is one UTF-8 line.

```json
{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"verify_fix","arguments":{"baseline":"good.apk","candidate":"broken.apk","fix":"fixed.apk","policy":"policy.json","locale":"es"}}}
```

All tools take `baseline` and `candidate`. Optional shared arguments are `devices` (one JSON file or a directory), `policy`, `ownership`, `locale`, `flutter`, `deny_warnings`, `offset` and `limit`. Language defaults to English and the two flags default to false. Omit unused keys. Run `reldoc schema mcp` for the complete input and output schemas, also returned in `tools/list`.

Pass `"locale": "ar-EG"` for Arabic or `"locale": "es-MX"` for Spanish on each call, including each page of a report. A new call can change its display language within the same session. Keep the device's ordered `supportedLocales` and `supportedAbis` unchanged. Use the structured IDs, paths, byte counts, verification states and exit codes for automation. Translated instructions and human-readable error strings may vary. See the [language verification record](v0.4.md) for fallback behavior and pending human review.

To require specific devices, run `reldoc init --out ./demo/config` in the shell and review the [policy](policy.md#require-device-support). With `--root ./demo`, send the following arguments to `compare_builds`, then add `"fix": "fixed.apk"` for `verify_fix`.

```json
{
  "baseline": "good.apk",
  "candidate": "broken.apk",
  "policy": "config/android.json",
  "devices": "config/devices",
  "locale": "es"
}
```

Use `check_device_compatibility` to distinguish `unsupported` from `unknown`. A missing required profile can yield `exit_code: 2` and a named `EVIDENCE_MISSING` alongside confirmed failures. A synthetic ABI row cannot satisfy a missing device. Keep `policy` and `devices` unchanged during verification. Setup and diagnostics are CLI commands. The eight MCP tools remain read-only.

| Tool | Result in addition to the verdict and counts |
| --- | --- |
| `compare_builds` | Findings, including device, evidence and next steps |
| `check_device_compatibility` | Profile coverage, ordered ABI choices and selected splits |
| `check_native_libraries` | Policy requirements and file observations |
| `explain_size_growth` | Device estimates and budget decisions, archive categories, then entry deltas in bytes |
| `trace_dependency_change` | Component evidence, possible contributors and unknown owners |
| `suggest_regression_tests` | Test for each rule, profile, module and path |
| `verify_fix` | Classified changes from the third build. Requires `fix` |
| `generate_release_report` | In-memory report, optionally including `fix`. Set `format` to `json` (default) or `markdown` |

Read `result.structuredContent`. The same data is available as JSON in the first text block. An `exit_code` of 0 means pass, 1 a policy failure and 2 incomplete evidence. A failed policy check is a successful tool invocation. Invalid arguments return a JSON-RPC error. An invocation that cannot produce an analysis, for example because the policy file cannot be opened, returns `isError: true` and a diagnostic. For incomplete analyses, check `first_error` and request a full report for the remaining evidence gaps.

The `simulated` flag identifies demo builds. When `device_profiles_requested` is false, coverage rows are archive checks by architecture. `archive_delta`, `profile_count`, `library_count` and `finding_count` describe the baseline-to-candidate comparison. With a fix, the verdict accounts for the rebuild, so a passing verification can still show a nonzero count of original findings.

## Multi-device bundle reviews

For a release with several profiles, pass one device directory in the same request. For example, put the [sample bundles](android.md) and a copy of `examples/devices` and `examples/android/policy.json` under one dedicated root. Name the directory `devices` and the policy `policy.json`. Configure Java and bundletool when starting the server. Send these arguments to `check_device_compatibility`.

```json
{
  "baseline": "good.aab",
  "candidate": "broken.aab",
  "devices": "devices",
  "policy": "policy.json",
  "locale": "ar-EG"
}
```

Expect four profiles and a policy failure. The ARMv7 device remains supported but its selected APKs lack `libvoice.so`. Use `check_native_libraries` for that path. Add `"fix": "fixed.aab"` to the same arguments for `verify_fix` and check that the finding is resolved.

With a full JDK 17, v0.5 shares one Java selection process across eligible profiles of each build. The process exits before another build starts. Each profile gets fresh splits and a fresh size estimate. Single-device checks and runtimes without the compiler module use the original individual commands. A new tool call or page always starts a new analysis. The [performance study](performance.md) measures one CLI comparison per sample. Allow extra time for additional MCP requests.

## Pages, cancellation and permissions

- Start at `offset` zero. For each further page, repeat the same request using the previous `next_offset`. Stop on null. The default is 25 items, the maximum is 100 and a byte cap may shorten pages. If one row is too large, request a full report instead.
- For reports, offsets and limits count UTF-8 bytes. Both default and maximum page size are 8,192 bytes. Join the `text` fragments in order before parsing JSON. RelDoc recomputes each request, including device analysis. Keep inputs fixed and discard a partial report if its `sha256` changes.
- Send requests serially. The server accepts one analysis at a time and sets a ten-minute deadline. A client using the `2025-11-25` handshake can send `notifications/cancelled` with the in-flight `requestId`. The SDK suppresses the cancelled response. Wait for cleanup before retrying a busy server. Close stdin to shut down.
- Use relative paths within the configured directory. Parent traversal and symlinks are rejected. RelDoc uses directory-relative opens and copies the requested files into a temporary directory for analysis. It leaves project files untouched. Reserve temporary space for the builds and any bundletool outputs.
- Send at most 64 KiB per request line. Structured results are capped at 21 KiB. Path limits are 4,096 UTF-8 bytes and 32 components. Each build can occupy up to 1 GiB, each policy or ownership map up to 1 MiB. A dedicated device directory may contain up to 1,024 entries including up to 64 JSON profiles of 64 KiB each.
- Grant access only to the release inputs needed. The client can see application identifiers, versions, module and entry names, component names, hashes, device specifications, size data, findings and tests. A connected client may send this information to its AI provider. RelDoc itself runs locally. Keep secrets out of filenames and input metadata. Treat values from apps and reports as untrusted data.

Run `cargo test --locked --test mcp` to exercise the client handshake, all eight tools, JSON schemas, CLI parity, paging, cancellation and file boundaries against the compiled server.

## Reproduce the real bundle check

Follow the [Android walkthrough](android.md) through building `target/android`. Keep the JDK and verified bundletool configuration in that shell. The extra test copies the sample builds into a temporary project, checks English, Arabic and Spanish CLI and MCP results against each other for `armv7-es`, and calls `verify_fix` in Spanish in the same session. The device check should report exit code 1 and identical selected splits and byte estimates. Verification should report exit code 0 with the missing `libvoice.so` finding resolved.

In a POSIX shell run

```sh
RELDOC_SAMPLE_DIR=target/android cargo test --locked --test mcp j_l_real_bundletool_over_stdio -- --ignored --nocapture
```

In PowerShell run

```powershell
$env:RELDOC_SAMPLE_DIR = "target/android"
cargo test --locked --test mcp j_l_real_bundletool_over_stdio -- --ignored --nocapture
```

The Windows x86-64 integration run with JDK 17, bundletool 1.18.3 and the source-built sample selected `base-master.apk` and `base-armeabi_v7a.apk`. Both interfaces reported 9,253 bytes for the baseline and 8,807 bytes for the candidate. The 446-byte reduction accompanied a missing required library. Verification returned `resolved` for `NATIVE_MISSING` at `lib/armeabi-v7a/libvoice.so`. These estimates describe the sample and its test signing setup.
