# Reproduce a real Android release review

This walkthrough builds four Android App Bundles from the [sample source](../examples/android). The build runs Google's [build-bundle implementation](https://developer.android.com/build/building-cmdline#build_bundle) and the analysis runs [bundletool](https://developer.android.com/tools/bundletool) locally. There is no Gradle project to import, SDK license prompt, emulator, Play account or app upload.

## Install the prerequisites

Use a 64-bit JDK 17, Rust with Cargo and the three Rust Android targets below. Use the same pinned Rust toolchain as CI to reproduce a build. The sample links directly with Rust's bundled LLD. Its tiny native libraries require no platform APIs or NDK headers.

Use the same AAB files when comparing reports across languages. Rebuilding this sample on a different host can change the binary contents and the download estimate. Compare the SHA-256 digests first. See the [v0.5.0 results by host](verification.md#version-050).

Download [bundletool-all-1.18.3.jar](https://github.com/google/bundletool/releases/tag/1.18.3) from Google's release and verify its SHA-256 before running it. RelDoc checks that same digest and the tool version at runtime. The commands below assume a checkout, an installed `reldoc`, and `java` on PATH. Run them in the repository root. Only provisioning needs network access.

### POSIX shells

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
mkdir -p .reldoc/tools
export RELDOC_BUNDLETOOL="$PWD/.reldoc/tools/bundletool-all-1.18.3.jar"
curl -fSL https://github.com/google/bundletool/releases/download/1.18.3/bundletool-all-1.18.3.jar -o "$RELDOC_BUNDLETOOL"
expected=a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29
if command -v sha256sum >/dev/null; then
  printf '%s  %s\n' "$expected" "$RELDOC_BUNDLETOOL" | sha256sum -c - || exit 2
else
  printf '%s  %s\n' "$expected" "$RELDOC_BUNDLETOOL" | shasum -a 256 -c - || exit 2
fi
java -cp "$RELDOC_BUNDLETOOL" examples/android/Build.java target/android
reldoc inspect target/android/universal.apk
reldoc compare target/android/good.aab target/android/broken.aab --devices examples/devices --policy examples/android/policy.json --format json
reldoc verify target/android/good.aab target/android/broken.aab target/android/fixed.aab --devices examples/devices --policy examples/android/policy.json
reldoc compare target/android/good.aab target/android/growth.aab --devices examples/devices --format json
```

### PowerShell

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
New-Item -ItemType Directory -Force .reldoc/tools | Out-Null
$env:RELDOC_BUNDLETOOL = "$PWD\.reldoc\tools\bundletool-all-1.18.3.jar"
Invoke-WebRequest -Uri https://github.com/google/bundletool/releases/download/1.18.3/bundletool-all-1.18.3.jar -OutFile $env:RELDOC_BUNDLETOOL
$expected = 'a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29'
if ((Get-FileHash -LiteralPath $env:RELDOC_BUNDLETOOL -Algorithm SHA256).Hash -ne $expected) { throw 'Unexpected bundletool hash' }
java -cp $env:RELDOC_BUNDLETOOL examples/android/Build.java target/android
reldoc inspect target/android/universal.apk
reldoc compare target/android/good.aab target/android/broken.aab --devices examples/devices --policy examples/android/policy.json --format json
reldoc verify target/android/good.aab target/android/broken.aab target/android/fixed.aab --devices examples/devices --policy examples/android/policy.json
reldoc compare target/android/good.aab target/android/growth.aab --devices examples/devices --format json
```

The sample builder requires a **new** output directory. To build again, choose another directory and update the review commands. On Windows the JDK 17 launcher can lose characters outside the system code page. For a Unicode sample output directory, set the environment variable `RELDOC_SAMPLE_DIR` and omit the last argument to `Build.java`. RelDoc itself accepts Unicode inputs directly.

## Read the evidence

The package is `org.reldoc.sample`, minimum SDK 23 and target SDK 35. [Build.java](../examples/android/Build.java) constructs the compiled manifest with Android's protobuf classes. [native.rs](../examples/android/native.rs) produces real shared objects for ARMv7, ARM64 and x86-64. The app has no DEX or launcher activity. It exercises packaging only. Its exported functions do not implement audio playback.

| Build | What the review should show |
| --- | --- |
| `good.aab` | Version 1 includes both `libanchor.so` and `libvoice.so` on all three ABIs. |
| `broken.aab` | Version 2 keeps the ARMv7 split through `libanchor.so`. Only `armv7-es` lacks `lib/armeabi-v7a/libvoice.so` in its selected set. Compare exits 1. |
| `fixed.aab` | Version 3 restores that library. Verify marks the finding resolved and exits 0. |
| `growth.aab` | Version 1 with a 65,536-byte data table compiled into ARM64 only. The two ARM64 profiles grow by over 60,000 estimated bytes. x86-64 and ARMv7 should stay within 128 bytes of baseline. |

The 128-byte tolerance belongs only to this fixture's test. It allows small compression and metadata differences. RelDoc applies **no tolerance** to a policy. For a growth limit, set `max_download_growth_bytes` in the policy. The check passes when the new upper bound minus the old upper bound is less than or equal to that integer.

### Reproduce the one-byte boundary

In the JSON comparison of `good.aab` and `growth.aab`, read `download_delta` for the two ARM64 rows in `comparison.devices`. Set `max_download_growth_bytes` to the largest increase and compare again with that policy. Then reduce the limit by one byte. The first check should pass and the second should fail.

| Sample build | Passing limit | Failing limit |
| --- | ---: | ---: |
| [Windows GNU, v0.5.0](evidence/windows-0.5.0.txt) | 66,396 bytes | 66,395 bytes |
| [Linux x64, v0.5.0](https://github.com/DattaDhebe/reldoc/actions/runs/52365789918/job/161968983120) | 66,384 bytes | 66,383 bytes |

The browser demo uses the recorded Windows values. Type `66396` or `66395` without thousands separators. For your own application, choose the growth your team can accept and keep that policy fixed during verification.

Each supported profile gets `extract-apks` and `get-size total` with the same device specification and generated APK set. The original order of ABIs and locale tags is preserved. Check `comparison.devices[].candidate` for the observed modules, split names, bundletool version and estimated byte range. Exact ZIP and entry bytes appear separately under `comparison.sizes`. Estimates reflect the test signing setup. Play's signing, server optimizations and incremental updates can produce other download sizes.

The builder also emits two unsigned APKs to test binary XML. The CLI can inspect `universal.apk` as a standalone artifact. It must reject `partial.apk`, an isolated master split, with exit 2. Neither APK is used in device selection. Conditional and on-demand modules remain unverified. For an actual app, test native loading, startup and each affected feature on representative devices after reviewing the report.

## Automated check

Both shells support the same integration test command once the prerequisites are installed.

```sh
cargo test --locked --test android -- --ignored --nocapture
```

The dedicated CI job runs this test explicitly. It rebuilds the four AABs twice and compares SHA-256 digests, checks a Unicode path, rejects a partial split, exercises missing tools and a real bundletool failure, compares identical builds twice, verifies the ARMv7 fix, and checks ARM64 growth at the exact measured threshold and one byte below. It fails if the configured prerequisites are missing.

## Analysis isolation

For multiple eligible devices on the same build, v0.5 starts one JDK 17 source launcher with the verified bundletool JAR. Each profile still gets a separate `extract-apks` and `get-size total` operation. The helper exits before another build starts. RelDoc uses the original individual commands when only one device is eligible or Java does not report the `jdk.compiler` module. It chooses the mode before submitting any profiles. [Compare performance and review the measurement limits](performance.md).

Before comparing AABs, run `reldoc doctor --mode aab-device`. Add `--locale es` for Spanish, `--locale ar` for Arabic or `--format json` for the [versioned setup result](../schemas/v1/doctor.json). Check `ready` and each row's `status`, `message` and `next_step`. The diagnostic checks temporary storage, Java 17, the JAR digest and version, the bundled AAPT2 executable and the [public test fixture](../SECURITY.md). Setup exits 0 when ready and 2 on failure. Skipped checks depend on a failed prerequisite. Nothing is downloaded and the private working files are removed. `--temp-dir DIR` tests an existing scratch directory for this diagnostic only. Configure the system temporary directory for the actual run. Repeat without the override to confirm. `reldoc doctor --mode apk` needs none of those external tools. Neither diagnostic issues a release verdict.

For an existing app, supply the full JDK 17 and the pinned JAR for AAB device selection. Configure them via `--java` and `--bundletool` on the CLI or at MCP startup, or set `RELDOC_JAVA` and `RELDOC_BUNDLETOOL`. Use trusted executable locations. The analyzer does not run the sample builder, user build scripts or app code. It stages the validated bytes in a temporary directory and verifies digests before use.

The [public test fixture](../examples/android/public-test-only.p12) was created specifically for RelDoc with JDK 17 keytool, RSA-2048, alias `public-test-only`, subject `CN=RelDoc Public Test Only, O=Example`. Its SHA-256 is `72fff4516363e141dcea5101b0de0571f4e1032b83abd9fb4e8ca8a73bde7ce4`. This intentionally public fixture and its sample password are distributed under this project's MIT license. **Never use it for publishing, trust, authentication or installation.** Each analysis stages a temporary copy only for bundletool's local APK generation. The fixed fixture removes signature-size variation across comparisons. RelDoc never requests or loads your signing keys.

RelDoc runs one Java command at a time per analysis, limits bundletool to two worker threads and a 768 MiB heap, caps direct memory and metaspace at 256 MiB each, and allows 600 seconds overall for delivery. Individual commands have a 120-second limit. With the shared helper, each device has 120 seconds for extraction and sizing combined. The first device also includes startup time. Tool output is limited to 64 KiB. Generated APK sets are limited to 4 GiB and 8,192 entries, selected sets to 512 APKs and 16,384 native files per device. Split names and native paths have an aggregate 64 MiB retention budget. [Archive limits](archive.md) apply to individual inputs and split APKs. Allow space for scratch files on an executable temporary volume, since bundletool runs its embedded AAPT2. For timeouts, reduce the number of profiles per request. Missing evidence yields exit 2.
