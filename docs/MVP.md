# RelDoc MVP

**Release question** — Which supported devices could lose a required library or exceed a download budget after an Android or Flutter update, and did the next build fix it?

A developer should be able to answer this locally with two builds, a short list of device profiles and a policy. The same evidence must be available to a terminal user, a CI job and an AI assistant. The project name is **RelDoc** and the executable is `reldoc`.

## First successful run

Build a self-contained demo that generates small, redistributable test inputs locally. The default demo must work after installation without Java, a phone, an account or a network connection. Mark simulated data clearly. Provide copyable commands for POSIX shells and PowerShell.

```sh
reldoc demo --out ./demo
reldoc inspect ./demo/good.apk
reldoc compare ./demo/good.apk ./demo/broken.apk --policy ./demo/policy.json --format json
reldoc verify ./demo/good.apk ./demo/broken.apk ./demo/fixed.apk --policy ./demo/policy.json
reldoc mcp --root ./demo
```

Expect a failing comparison and a successful verification. Include a second walkthrough that uses a real, reproducibly built AAB and local bundletool with `--devices examples/devices`. Explain why static file presence alone cannot establish playback or startup success.

## What the engine must establish

1. **Identity.** Support standalone APKs and Android App Bundles. Decode APK binary XML and AAB protobuf manifests with tested readers or a documented adapter. Report package ID, version code and name, minimum and target SDKs, modules and native architectures. Compare matching application IDs, artifact kinds and declared variants. Detect partial split inputs. Explain invalid or incomparable inputs.
2. **Delivery.** For bundles, use a pinned, locally configured [bundletool](https://developer.android.com/tools/bundletool) and Java. Generate comparable APK sets with the same temporary test signing setup. Select the APKs for each device specification using `extract-apks`. Retain split names, applicable install-time modules, ordered ABIs, locales, density, SDK and tool version. Process the [sample profiles](../examples/devices) and user-supplied JSON. A universal APK or an AAB directory listing cannot prove device delivery. Mark conditional or on-demand modules unknown unless explicitly resolved.
3. **Native requirements.** Validate the libraries required by a versioned JSON policy for each supported architecture and module. Distinguish unsupported profiles, loss of prior support, a required file missing from a selected set, optional files and incomplete evidence. Include an opt-in Flutter release preset for `libflutter.so` and `libapp.so`. Never assume every app uses Flutter or every architecture requires the same libraries.
4. **Size.** Show exact archive bytes and compressed and uncompressed entry deltas for native code, DEX, resources, assets and other entries. Separate these from device download estimates measured using `bundletool get-size total` on matched `.apks` files. Preserve ranges and use the difference of the upper bounds for a configured download-growth budget. Equality passes. Show the largest contributors without double counting or equating them with the download delta.
5. **Ownership.** Accept an optional versioned mapping from shipped files to Gradle components or Flutter packages with build and version evidence. Provide a working example exporter or conversion script for one documented build report. Distinguish verified ownership, possible contributors and unknowns. A lockfile change alone does not establish causality.
6. **Remediation.** Each finding includes a stable rule ID, severity, affected profile and module, baseline and new observations, precise evidence, a next step and a targeted regression test. Compare baseline, failing build and rebuilt fix using one policy and device set. Classify findings as resolved, persistent, newly introduced or unverified. Reject a fix that loses coverage or introduces a different blocking regression.

## Interfaces

Use stable Rust with a shared analysis library, CLI and [official Rust MCP SDK](https://github.com/modelcontextprotocol/rust-sdk). Run `reldoc mcp --root <directory>` over stdio. Start the server without scanning files. Reserve stdout for protocol messages in server mode. Write diagnostics to stderr.

| MCP tool | Required result |
| --- | --- |
| `compare_builds` | Compact summary of changes and coverage |
| `check_device_compatibility` | Profile-level support and evidence from selected APKs |
| `check_native_libraries` | Required and optional libraries by architecture and module |
| `explain_size_growth` | Largest entry changes, estimated download ranges and budget verdict |
| `trace_dependency_change` | Ownership evidence and unresolved candidates |
| `suggest_regression_tests` | Specific checks derived from the findings |
| `verify_fix` | Three-build comparison including new regressions |
| `generate_release_report` | In-memory Markdown or JSON report with no arbitrary file writes |

All tools must call the same engine. Publish JSON input and output schemas, bounded results, useful errors and paging for large lists. Support cancellation. Keep the server read-only on project files. Distinguish tool invocation errors from valid analyses that detect a regression.

Provide text, deterministic versioned JSON and Markdown CLI reports. Document policy defaults, thresholds, explicit warning handling and validation. `0` means all requested checks completed with no blockers, `1` means a confirmed policy failure, `2` means invalid input or incomplete required evidence. An incomplete run takes precedence and keeps any known failures. Allow archive-only comparisons without Java. An explicitly requested device check that cannot run must return `2` with remediation.

## International and operational requirements

- Use clear English by default. Separate message templates from stable identifiers and support translated catalogs with English fallback. Ship a working second locale for the main findings. Preserve UTF-8 names, paths with spaces, right-to-left text and BCP 47 locale lists. Keep numeric JSON fields locale independent, sizes in bytes and any timestamps in UTC ISO 8601. Avoid color-only signals. Respect `NO_COLOR`.
- Support Windows, macOS and Linux. Handle platform path separators, temporary directories and process termination correctly. No telemetry, upload, paid APIs or production signing material. Never run an inspected app, its build scripts or code from a report.
- Restrict MCP file access to configured roots, including symlink and path resolution. Accept tool locations only from trusted startup configuration. Bound decompression, entries, processes, time and memory. Use argument arrays, clean up temporary files and escape report content. Avoid exposing local absolute paths, sensitive data or raw app contents. Explain what a connected AI client may receive.
- Keep the MVP focused on Android delivery and build evidence. Decompilers, hosted dashboards, billing, store publishing, iOS and desktop app analysis are outside this milestone.

## Acceptance tests

| Case | Observable result |
| --- | --- |
| A · Identical artifacts | Zero deltas, no invented cause, exit 0, identical JSON on repeat |
| B · Required library removed only on ARMv7 | ARMv7 fails with split and path evidence, ARM64 passes, exit 1 |
| C · Optional file and app without native code | Neither becomes a missing required library |
| D · Minimum SDK rises above the supported profile | Lost support reported separately from missing files |
| E · ARM64-only growth | ARM64 download changes, x86-64 stays stable within documented tolerance. An exact budget passes and one byte over fails in the deterministic test |
| F · Ambiguous ownership | Without a trustworthy map the owner stays unknown. Verified input names the component with evidence |
| G · Three builds | Restoring the library clears the specific finding. An unrelated new blocker still fails verification |
| H · Missing evidence | Missing Java, failed bundletool, malformed archive, mismatched application IDs and incomplete split sets never yield a complete pass for affected checks |
| I · International paths | A path such as `試験 builds/نسخة ٢/app.apk` works. Changing display locale preserves identifiers, numeric values and verdicts |
| J · Real MCP client | Initialize, list all eight tools, invoke every tool and compare the actual results with CLI JSON. Exercise invalid arguments, cancellation and bounded output |
| K · File boundaries | Out-of-root inputs, invalid archive paths and resource limit overruns fail cleanly without modifying inputs |
| L · Real Android bundle | Build public sample inputs from source, produce real device splits, reproduce case B and verify a fix with genuine bundletool results |

## Release criteria

Commit `Cargo.lock` and provide one documented verification command. Run formatting, Clippy with warnings denied, tests, schema validation, CLI and stdio integration tests, release builds and the offline demo. Configure a Linux, Windows and macOS CI matrix plus a required Linux integration job with pinned Android tooling for case L. Real integration failures must be visible. Include installation and removal steps, a CI usage example, client configuration, sample reports, a troubleshooting guide and third-party notices. Document tested versions and limitations. Update the README to reflect only demonstrated features.

A fresh checkout must reproduce the demo and the real Android integration using documented prerequisites. Keep the MIT license and use only original or redistributable fixtures. Publish no packages or releases as part of implementation.
