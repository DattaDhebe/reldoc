<img src="./assets/reldoc.svg" width="100%" alt="RelDoc — Release checks for Android and Flutter. Compare APKs or app bundles and check what reaches each device.">

**RelDoc compares two Android builds and verifies the fix in a third.** Use the local Rust CLI or an MCP client to find missing native libraries and check download sizes for each device profile.

[**Try the live demo →**](https://dattadhebe.github.io/reldoc/) Explore a missing library, verify the fix and change the download limit in your browser. No installation or uploads.

[Install RelDoc](#install-from-source) · [Run the offline demo](#five-minute-offline-demo) · [Connect an agent](#connect-an-agent) · [Use in CI](#use-in-ci) · [Release benchmark](docs/benchmark.md) · [Español](docs/es.md)

## What a review tells you

### Which device lost a library?

In the [Android example](docs/android.md), the estimated ARMv7 download shrank by **446 bytes**. The new bundle still contains `libvoice.so`, but the APKs selected for that device no longer include it.

<img src="./assets/device-review.svg" width="100%" alt="All four profiles receive libvoice.so in good.aab. Only ARMv7 Spanish loses it in broken.aab, so compare exits 1. The library returns in fixed.aab and verify exits 0.">

`reldoc compare` flags **`NATIVE_MISSING`** for [`armv7-es`](examples/devices/armv7-es.json). After the developer restores the library and rebuilds, `reldoc verify` marks the finding **resolved**.

<details>
<summary>Inspect the selected APKs and the result for each profile</summary>

| Synthetic profile | Baseline | Candidate | Rebuilt fix |
| --- | --- | --- | --- |
| ARM64, Arabic | Present | Present | Present |
| ARM64, English and French | Present | Present | Present |
| ARMv7, Spanish | Present | **Missing** | Present |
| x86-64, Japanese | Present | Present | Present |

RelDoc checks `base-master.apk` and `base-armeabi_v7a.apk` for `lib/armeabi-v7a/libvoice.so`. The estimated download falls from 9,253 to 8,807 bytes. These four synthetic profiles demonstrate delivery behavior and do not measure market coverage.

[Build the example](examples/android) · [Read the policy](examples/android/policy.json) · [Inspect the verification log](docs/evidence/windows-2026-12-27.txt)

</details>

Verification covers packaging. On a real app, test startup, native loading and playback on a device.

### Which downloads grew?

In a separate test, `growth.aab` adds a data table to the ARM64 build. Each ARM64 profile gains **66,396 bytes**. The other two downloads stay the same size.

<img src="./assets/download-size.svg" width="100%" alt="Estimated downloads for the two ARM64 profiles grow from 5,729 to 72,125 bytes. ARMv7 stays at 9,253 bytes and x86-64 stays at 5,679 bytes.">

A [download growth limit](docs/policy.md) of 66,396 bytes passes. Lower it by one byte and the check fails. [See the measurements](docs/evidence/windows-2026-12-27.txt) or [reproduce both tests](docs/android.md#read-the-evidence).

## Install from source

Install [Rust with rustup](https://rustup.rs/) and a native linker for your platform. This checkout pins stable Rust 1.101.0 and includes `Cargo.lock`. Run these commands from the repository root in a POSIX shell or PowerShell.

```sh
cargo install --locked --path .
reldoc --version
```

<details>
<summary>Set up PATH, build a portable ZIP or uninstall RelDoc</summary>

Add Cargo's bin directory to PATH if needed. It is normally `~/.cargo/bin` or `$HOME\.cargo\bin`. To remove the installed executable, run `cargo uninstall reldoc` and remove any MCP client entries. You can also run `cargo build --locked --release` and use the binary in `target/release` directly. No package or hosted service is required.

For a portable copy, run `node scripts/package.mjs` from a clean Git checkout with Node 24. It writes a local ZIP under the Cargo target directory with the native executable, matching source, examples, documentation and license files. Extract the ZIP and run `./reldoc` or `.\reldoc.exe` from its top-level folder. To remove a portable copy, remove the extracted folder after saving any reports there.

</details>

## Five-minute offline demo

After [installation](#install-from-source), choose a new output directory. The demo creates **simulated APKs** with inert payloads. It runs without Java, a phone, an account or a network connection.

Expect `compare` to return **1** for the missing ARMv7 library. Then `verify` returns **0** when the rebuilt APK restores it.

### POSIX shell

```sh
reldoc demo --out ./demo
reldoc inspect ./demo/good.apk
reldoc compare ./demo/good.apk ./demo/broken.apk --policy ./demo/policy.json --format json || test "$?" -eq 1
reldoc verify ./demo/good.apk ./demo/broken.apk ./demo/fixed.apk --policy ./demo/policy.json
```

### PowerShell

```powershell
reldoc demo --out .\demo
reldoc inspect .\demo\good.apk
reldoc compare .\demo\good.apk .\demo\broken.apk --policy .\demo\policy.json --format json
if ($LASTEXITCODE -ne 1) { throw 'Expected an ARMv7 packaging failure' }
reldoc verify .\demo\good.apk .\demo\broken.apk .\demo\fixed.apk --policy .\demo\policy.json
if ($LASTEXITCODE -ne 0) { throw 'Verification failed' }
```

[View the JSON comparison](examples/output/compare.json) · [Read the Spanish Markdown report](examples/output/verify-es.md)

Use `--locale es-MX` for Spanish findings or `--format markdown` to generate a report. English is the fallback. Locale selection never changes the device specifications.

## Check real releases

The Rust CLI and all eight [MCP tools](docs/mcp.md) use the same analysis. Read the results in the terminal or export JSON or Markdown.

- **APKs** — Compare standalone builds using `reldoc compare old.apk new.apk --devices examples/devices --policy policy.json`. Partial split installations need the original AAB.
- **AABs** — Follow the [JDK 17 and bundletool 1.18.3 guide](docs/android.md) to build genuine bundles from source, inspect their manifests and select matched splits. Without `--devices` an AAB comparison covers the archive alone. A requested check with unavailable tools returns 2.
- **Flutter** — Use `reldoc compare old.apk new.apk --flutter` for release-mode `libflutter.so` and `libapp.so`. The preset also works with bundles. Use explicit per-module and per-ABI rules for exceptions.
- **Attribution** — [Export Gradle evidence](docs/ownership.md) or supply a versioned Flutter package map with `--ownership map.json`. Unique matches must bind the shipped file and the build by digest. A dependency update alone cannot explain a regression.

## Connect an agent

Create the [demo files](#five-minute-offline-demo), then [configure Codex or VS Code](docs/mcp.md#client-configuration) to launch `reldoc mcp --root ./demo` from the parent directory. Try this request in your client.

> Compare `good.apk` with `broken.apk` using `policy.json`. Which native library is missing? Verify the fix in `fixed.apk` and suggest a device test.

The server waits for stdio requests, reads files under the configured root and returns reports in memory. Keep the root narrow. A connected client may share app metadata, file names, sizes and findings with its AI provider.

## Use in CI

After provisioning the [Android tools](docs/android.md), a POSIX step can preserve the report and forward the original status.

```sh
status=0
reldoc compare previous.aab candidate.aab --devices examples/devices \
  --policy release-policy.json --deny-warnings --format json > review.json || status=$?
exit "$status"
```

| Exit | Meaning |
| --- | --- |
| 0 | Requested checks completed without blockers |
| 1 | A policy failure was confirmed |
| 2 | Input is invalid or required evidence is missing. Known findings remain visible in incomplete reports |

Inspect the [policy defaults, warning handling and verification states](docs/policy.md), [archive limits](docs/archive.md) and [versioned schemas](schemas/v1). Exact archive bytes, compressed entry changes and estimated device downloads answer different questions. A download budget compares the two upper bounds. Equality passes.

## Verify or contribute

[![RelDoc CI](https://github.com/DattaDhebe/reldoc/actions/workflows/ci.yml/badge.svg)](https://github.com/DattaDhebe/reldoc/actions/workflows/ci.yml) · [Verification results](docs/verification.md) · [Troubleshooting](docs/troubleshooting.md) · [Add a translation](docs/es.md#añadir-un-idioma)

The [v1 benchmark](docs/benchmark.md) measured 100% precision and recall on 1,406 decidable cases. All 798 mandatory missing-library cases were detected, and all 149 incomplete or invalid cases returned exit 2. Most cases use synthetic inputs. Real-build checks cover the sample Android app and one public Flutter release. With Node.js 24, run `node benchmarks/check.mjs` to audit the published evidence or follow the [reproduction instructions](docs/benchmark.md#reproduce-the-measurement) for a fresh run.

Run `node scripts/verify.mjs` from a provisioned checkout. The [verification guide](docs/verification.md) covers prerequisites, optional external fixtures, clean builds and results. [CI](.github/workflows/ci.yml) runs checks on Windows, Linux and macOS plus a separate Linux Android job.

Keep reproductions small and redistributable. Exclude private app builds, signing material, user data and logs. RelDoc does not execute the inspected app or run its build scripts. Analysis uses no telemetry or upload.

[MIT license](LICENSE) · [Third-party notices](THIRD_PARTY.md) · [MVP specification](docs/MVP.md) · [Datta Dhebe](https://github.com/DattaDhebe)
