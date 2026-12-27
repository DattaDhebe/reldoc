# RelDoc

**Which devices could lose a working feature after this update?**

RelDoc is a local Rust CLI and [MCP server](docs/mcp.md) for Android and Flutter release reviews. Compare a known-good APK or AAB with a candidate, check native libraries and download budgets, then verify a rebuilt fix. The same analysis powers the terminal, JSON, Markdown and all eight MCP tools.

[Inicio rápido en español](docs/es.md) · [Real Android walkthrough](docs/android.md) · [Release benchmark](docs/benchmark.md) · [Verification results](docs/verification.md) · [MIT](LICENSE)

## What a review tells you

In the [source-built Android example](examples/android), `libvoice.so` still exists in the candidate bundle. The selected ARMv7 APK set has lost the file. A whole-bundle search would miss the regression.

| Synthetic profile | Baseline | Candidate | Rebuilt fix |
| --- | --- | --- | --- |
| ARM64, Arabic | Present | Present | Present |
| ARM64, English and French | Present | Present | Present |
| ARMv7, Spanish | Present | **Missing** | Present |
| x86-64, Japanese | Present | Present | Present |

The evidence for `armv7-es` names `base-master.apk`, `base-armeabi_v7a.apk` and the missing path `lib/armeabi-v7a/libvoice.so`. Verification marks the packaging finding resolved. A device test must still confirm startup, native loading and playback. The sample profiles demonstrate delivery behavior and do not represent market coverage.

## Install from source

Use [Rust with rustup](https://rustup.rs/) and a native linker for your platform. This checkout pins stable Rust 1.101.0 and includes Cargo.lock. In a POSIX shell or PowerShell, run these commands at the root of the checkout.

```sh
cargo install --locked --path .
reldoc --version
```

Add Cargo's bin directory to PATH if needed. It is normally `~/.cargo/bin` or `$HOME\.cargo\bin`. To remove the installed executable, run `cargo uninstall reldoc` and remove any MCP client entries. You can also run `cargo build --locked --release` and use the binary in `target/release` directly. No package or hosted service is required.

For a portable copy, run `node scripts/package.mjs` from a clean Git checkout with Node 24. It writes a local ZIP under the Cargo target directory with the native executable, matching source, examples, documentation and license files. Extract the ZIP and run `./reldoc` or `.\reldoc.exe` from its top-level folder. To remove a portable copy, remove the extracted folder after saving any reports there.

## Five-minute offline demo

Use a new output directory. This demo creates **simulated**, deterministic APKs with inert payloads. It needs no Java, phone, account or network after installation. The comparison deliberately returns 1. The verification returns 0.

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

See a [JSON comparison](examples/output/compare.json) and [Spanish Markdown verification](examples/output/verify-es.md). Use `--locale es-MX` for Spanish findings or `--format markdown` to generate a report. English is the fallback. Locale selection never changes the device specifications.

## Check real releases

- **APKs** — Compare standalone builds using `reldoc compare old.apk new.apk --devices examples/devices --policy policy.json`. Partial split installations need the original AAB.
- **AABs** — Follow the [JDK 17 and bundletool 1.18.3 guide](docs/android.md) to build genuine bundles from source, inspect their manifests and select matched splits. Without `--devices` an AAB comparison covers the archive alone. A requested check with unavailable tools returns 2.
- **Flutter** — Use `reldoc compare old.apk new.apk --flutter` for release-mode `libflutter.so` and `libapp.so`. The preset also works with bundles. Use explicit per-module and per-ABI rules for exceptions.
- **Attribution** — [Export Gradle evidence](docs/ownership.md) or supply a versioned Flutter package map with `--ownership map.json`. Unique matches must bind the shipped file and the build by digest. A dependency update alone cannot explain a regression.
- **Automation** — Launch `reldoc mcp --root ./demo` through a [configured client](docs/mcp.md). The server waits for stdio requests. It reads requested inputs under the root and returns reports in memory. A connected client may share app metadata, file names, sizes and findings with its AI provider. Keep the root narrow.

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

The [v1 benchmark](docs/benchmark.md) measured 100% precision and recall on 1,406 decidable cases. All 798 mandatory missing-library cases were detected, and all 149 incomplete or invalid cases returned exit 2. Most cases use synthetic inputs. Real-build checks cover the sample Android app and one public Flutter release. With Node.js 24, run `node benchmarks/check.mjs` to audit the published evidence or follow the [reproduction instructions](docs/benchmark.md#reproduce-the-measurement) for a fresh run.

From a provisioned checkout run `node scripts/verify.mjs`. The [verification guide](docs/verification.md) covers prerequisites, optional external fixtures, clean builds and the acceptance evidence. [CI](.github/workflows/ci.yml) defines Windows, Linux and macOS checks plus a separate Linux Android job. See [troubleshooting](docs/troubleshooting.md), [translation guidance](docs/es.md#añadir-un-idioma), [third-party notices](THIRD_PARTY.md) and the [MVP specification](docs/MVP.md).

Keep reproductions small and redistributable. Exclude private app builds, signing material, user data and logs. RelDoc does not execute the inspected app or run its build scripts. Analysis uses no telemetry or upload.
