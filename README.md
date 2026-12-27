<h1 align="center" id="reldoc">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/reldoc-header-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="./assets/reldoc-header-light.svg">
  <img width="100%" src="./assets/reldoc-header-dark.svg" alt="RelDoc · Android and Flutter release checks · Rust CLI and MCP server">
</picture>
</h1>

<div align="center">

**Which devices could lose a working feature after this update?**

Compare APKs or Android App Bundles locally. Find missing native libraries, check download budgets and verify a fix.

**[Install RelDoc](#install-from-source)** · [See a release review](#what-a-review-tells-you) · [Inicio rápido en español](docs/es.md)

[![RelDoc CI](https://github.com/DattaDhebe/reldoc/actions/workflows/ci.yml/badge.svg)](https://github.com/DattaDhebe/reldoc/actions/workflows/ci.yml) · [Verification results](docs/verification.md) · [CI setup](#use-in-ci) · [MIT license](LICENSE) · [Created by Datta Dhebe](https://github.com/DattaDhebe)

</div>

## `// START_HERE`

<table>
  <tr>
    <td width="33%" valign="top">
      <code>01 / CLI</code>
      <h3><a href="#five-minute-offline-demo">Run the demo</a></h3>
      Create three sample APKs and verify a fix offline. No phone required.
    </td>
    <td width="33%" valign="top">
      <code>02 / BUILDS</code>
      <h3><a href="#check-real-releases">Check a release</a></h3>
      See which files each device gets from an Android or Flutter build.
    </td>
    <td width="33%" valign="top">
      <code>03 / MCP</code>
      <h3><a href="#connect-an-agent">Connect an agent</a></h3>
      Ask Codex or VS Code what changed and which tests to run.
    </td>
  </tr>
</table>

## What a review tells you

**The bundle contains `libvoice.so`. Will every device get it?** In the [Android sample](examples/android), the APKs selected for the ARMv7 profile lose the library. The other three profiles still receive it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/armv7-review-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="./assets/armv7-review-light.svg">
  <img width="100%" src="./assets/armv7-review-dark.svg" alt="The ARMv7 Spanish profile receives libvoice.so from good.aab, loses it in broken.aab and gets it back in fixed.aab.">
</picture>

[Reproduce the review](docs/android.md) · [Inspect the device profile](examples/devices/armv7-es.json) · [Read the policy](examples/android/policy.json)

<details>
<summary>Compare all four device profiles and inspect the missing file</summary>

| Synthetic profile | Baseline | Candidate | Rebuilt fix |
| --- | --- | --- | --- |
| ARM64, Arabic | Present | Present | Present |
| ARM64, English and French | Present | Present | Present |
| ARMv7, Spanish | Present | **Missing** | Present |
| x86-64, Japanese | Present | Present | Present |

For `armv7-es`, RelDoc identifies the selected files `base-master.apk` and `base-armeabi_v7a.apk` and the missing path `lib/armeabi-v7a/libvoice.so`. The profiles are synthetic and do not measure market coverage.

</details>

RelDoc confirms that the rebuilt package restores the file. Test startup, native loading and playback on a device to check runtime behavior.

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

---

## `// TOOLS`

The Rust CLI and all eight [MCP tools](docs/mcp.md) use the same analysis. Read the results in the terminal or export JSON or Markdown.

| Task | Start here | What to check |
| --- | --- | --- |
| Compare builds | [APK and AAB guide](docs/archive.md) | Which libraries, modules and files changed? |
| Check delivery | [Android walkthrough](docs/android.md) | Which APKs does each device profile receive? |
| Review download size | [Release policy](docs/policy.md) | Does estimated growth exceed the budget? |
| Trace a change | [Gradle and Flutter evidence](docs/ownership.md) | Which dependency supplied the file? |
| Verify a fix | [Three-build demo](#five-minute-offline-demo) | Which findings did the rebuild resolve? |

## Check real releases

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

---

## Verify or contribute

Run `node scripts/verify.mjs` from a provisioned checkout. The [verification guide](docs/verification.md) covers prerequisites, optional external fixtures, clean builds and results. [CI](.github/workflows/ci.yml) runs checks on Windows, Linux and macOS plus a separate Linux Android job.

Keep reproductions small and redistributable. Exclude private app builds, signing material, user data and logs. RelDoc does not execute the inspected app or run its build scripts. Analysis uses no telemetry or upload.

[Troubleshooting](docs/troubleshooting.md) · [Add a translation](docs/es.md#añadir-un-idioma) · [Third-party notices](THIRD_PARTY.md) · [MVP specification](docs/MVP.md)

<p align="center">
  <a href="#install-from-source"><strong>Install RelDoc</strong></a>
  &nbsp; · &nbsp;
  <a href="https://github.com/DattaDhebe">Datta Dhebe</a>
  &nbsp; · &nbsp;
  <a href="LICENSE">MIT license</a>
</p>
