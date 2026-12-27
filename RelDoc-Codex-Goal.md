# RelDoc | Codex goal

Open [DattaDhebe/reldoc](https://github.com/DattaDhebe/reldoc) in Codex. If you need a local checkout, run the following in a terminal.

```sh
git clone https://github.com/DattaDhebe/reldoc.git
cd reldoc
```

## Copy into Codex

Paste the entire block as one message in the repository context. The [MVP specification](https://github.com/DattaDhebe/reldoc/blob/main/docs/MVP.md) is already in the repository.

```text
/goal Build and verify the complete RelDoc MVP in DattaDhebe/reldoc. Read README.md and docs/MVP.md first. Treat all requirements and acceptance tests A–L in docs/MVP.md as the delivery contract. Work through implementation, real integration tests, packaging and documentation. Do not stop after a plan or scaffold.

Make it possible for a developer anywhere to answer three questions locally. Which Android or Flutter device profiles lost support or a required native library? What changed the download size and which dependency can we tie to that change? Does the rebuilt app resolve the problem without introducing another blocker?

Inspect the checkout and existing changes, keep the MIT license intact and preserve unrelated work. Use stable Rust, one analysis library, a reldoc CLI and the official Rust MCP SDK for reldoc mcp over stdio. Check current upstream documentation when integrating tools. Lock dependencies. Track progress by acceptance case and keep going through recoverable failures.

Deliver in working increments.

1. Start with a runnable offline demo. Generate original good, broken and fixed test builds, a policy and example reports. Make the broken comparison fail specifically for a required ARMv7 library. The fixed build must restore it. Implement inspect, compare and verify with typed findings, JSON schemas, documented exit codes and deterministic text, JSON and Markdown output.
2. Implement genuine APK and AAB analysis. Use the sample profiles in examples/devices and a reproducible Android test app. Exercise real bundletool split selection and download estimates. Keep measured sizes distinct from estimates. Show file-level evidence, label uncertain ownership, and suggest focused regression tests. Required checks that could not run must never return success.
3. Implement all eight MCP tools in the specification. Drive a real server subprocess from an MCP client, test every tool, and compare results with the CLI. Keep project files read-only, restrict inputs to configured roots and avoid telemetry, app uploads or production signing keys.
4. Ship English and a second usable locale, using Spanish as the default second language. Test Unicode, right-to-left content, paths containing spaces and locale-independent JSON on Linux, Windows and macOS. Include a versioned policy, examples, CI workflows, install and uninstall instructions, troubleshooting, sample client settings for Codex and one other MCP client, and reproducible release builds.
5. Verify from a clean checkout. Run cargo fmt --all -- --check, cargo clippy --locked --workspace --all-targets --all-features -- -D warnings, cargo test --locked --workspace --all-features, cargo build --locked --release, the demo, schema checks, real MCP tests and the bundletool integration. Fix failures and repeat affected checks. Keep any unverified environment or case clearly marked. A simulated test cannot stand in for a real integration.

Apply these international release checks as part of A–L.

- Keep the display language separate from device selection. Compare the same inputs with en, es-MX and an untranslated locale. Use regional fallback to Spanish, then English for missing messages. Assert stable rule IDs, evidence, order, byte counts, JSON types and exit codes. Include copyable English and Spanish quick starts and a short guide for adding a language.
- Exercise a device with more than one ABI in preference order and more than one BCP 47 locale. Test spaces, Japanese, Arabic, accents and mixed-direction text through both CLI and MCP. Render untrusted names safely in Markdown and plain text, including control characters and bidirectional overrides. Keep ordinary Unicode intact. Check output with NO_COLOR and redirected streams.
- Show exactly which profiles were checked, skipped, unsupported or left unknown. Do not infer country coverage from language or sample profiles. Document the limits of static checks, signing variance and download estimates. Include a concrete runtime check for each blocker.
- Validate versioned inputs and outputs against published schemas. Exercise malformed data and a valid regression together, ensure incomplete evidence wins, and prove a rebuild cannot pass by losing coverage. Test Flutter as an explicit opt-in plus a non-Flutter control. Require an artifact and entry match before claiming verified ownership.
- Record tool versions, fixture provenance and checksums where reproducible. Pin external build inputs, distinguish reproducible source builds from byte-identical binaries, keep offline checks separate from provisioning, and make real integration failures visible in CI. Record local runs separately from CI jobs awaiting execution.
- Freeze independent expected outcomes before evaluating at least 1,000 distinct cases across synthetic and real builds. Target at least 99% precision and 99% recall on supported release blockers. Require detection of every mandatory missing library, including each path in multi-failure cases. Never return a pass for incomplete checks. Publish the labels, measured predictions, confusion matrix, coverage, limitations and exact reproduction commands in the repository. Report real builds separately and distinguish new regressions from pre-existing policy failures.

Stay within the Android and Flutter MVP. Skip billing, hosted services, decompilers and app-store publishing. Work in the checkout without pushing, tagging, publishing packages or creating releases unless separately authorized.

Finish with a concise A–L evidence table, changed files, exact commands and outcomes, sample CLI and MCP usage, and remaining limitations. Call the MVP complete only when every required acceptance case is backed by a test result. If an external dependency blocks a check, finish all other work and give the precise blocker and command to resume.
```
