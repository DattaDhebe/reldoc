# Trace a shipped library to a component

Use `--ownership map.json` on `compare` or `verify`. The CLI and MCP engine use the same versioned map. Run `reldoc schema ownership` for its JSON Schema.

For each changed file, RelDoc looks for a row matching the exact ZIP path. It checks the SHA-256 of the entire source APK or AAB and the SHA-256 of the expanded entry bytes. A removed file uses the baseline as its source. An added or modified file uses the newer build. File changes with no size difference still qualify.

| Result | Evidence |
| --- | --- |
| `verified` | Exactly one distinct component and version matches both digests. |
| `possible` | Matching paths lack sufficient digest evidence, the bytes differ, or multiple components match. The component field stays null. |
| `unknown` | No row identifies the path. |

An owner identifies a source of bytes according to the supplied build evidence. A matching digest cannot authenticate a report, establish why a library disappeared or show that a particular package update caused an outage. Only supply reports from builds you trust. A changed lockfile alone cannot verify ownership.

## Reproduce an export

The [example](../examples/ownership) uses an original simulated AAR, Gradle dependency resolution, an offline converter and the demo APKs. Use a fresh demo directory. From the RelDoc checkout with JDK 17, Gradle 8.14.3 and Rust available, run these commands in a POSIX shell.

```sh
reldoc demo --out demo
gradle --offline -p examples/ownership/fixture -PreldocApp="$PWD/demo/good.apk" exportRelDoc
cargo run --locked --example ownership -- demo/good.apk examples/ownership/fixture/build/reldoc/report.json --out map.json
reldoc compare demo/good.apk demo/broken.apk --policy demo/policy.json --ownership map.json --format json
```

The same steps in PowerShell use the Windows Gradle launcher.

```powershell
reldoc demo --out demo
gradle.bat --offline -p examples/ownership/fixture "-PreldocApp=$PWD/demo/good.apk" exportRelDoc
cargo run --locked --example ownership -- demo/good.apk examples/ownership/fixture/build/reldoc/report.json --out map.json
reldoc compare demo/good.apk demo/broken.apk --policy demo/policy.json --ownership map.json --format json
```

The last command exits 1. The `comparison.ownership` row for `lib/armeabi-v7a/libvoice.so` should show `verified`, `org.example:voice`, version `1.2.3` and build `baseline`. The task creates a new `build/reldoc` directory. Move previous exports aside before repeating a build. The converter creates a new output file or writes JSON to stdout when `--out` is omitted.

For an automated check in a temporary project, set `RELDOC_GRADLE` to the absolute path of the unpacked Gradle 8.14.3 installation directory and `RELDOC_JAVA` to the JDK 17 Java executable. Run `cargo test --locked --offline --test ownership real_gradle -- --ignored --nocapture`. The test launches the Gradle CLI JAR directly with an isolated Gradle user home, converts its report and checks the CLI's verdict.

## Export from your own trusted Gradle build

Copy [export.gradle](../examples/ownership/export.gradle) into the Android app module, review it, then add `apply from: 'export.gradle'` to that module's Groovy build script. In the same controlled build environment that produced the release artifact, run `./gradlew --offline :app:exportRelDoc -PreldocApp=/absolute/path/to/app-release.aab`. The runtime dependencies must already be available offline. For flavored variants, supply the actual resolvable configuration, for example `-PreldocClasspath=paidReleaseRuntimeClasspath`. For feature modules set `-PreldocModule=audio` and use that module's corresponding classpath. The defaults are `base` and `releaseRuntimeClasspath`.

This task reads Gradle's [resolved artifacts](https://docs.gradle.org/current/javadoc/org/gradle/api/artifacts/result/ResolvedArtifactResult.html) and [module coordinates](https://docs.gradle.org/current/javadoc/org/gradle/api/artifacts/component/ModuleComponentIdentifier.html). It exports only external components resolved as AARs. Transformed JARs, project dependencies, locally compiled libraries and dependencies absent from that configuration need separate evidence. Keep the generated directory private. It contains copies of dependency archives.

The report format is JSON. The digest placeholders below stand for 64 hexadecimal SHA-256 digits.

```json
{
  "schema_version": 1,
  "artifact_sha256": "<APK or AAB digest>",
  "module": "base",
  "components": [
    {
      "component": "org.example:voice",
      "version": "1.2.3",
      "file": "0.aar",
      "aar_sha256": "<resolved AAR digest>"
    }
  ]
}
```

The converter accepts one to three artifact and report pairs. Supply a pair for each build whose ownership you need, or repeat the same artifact with reports for different modules. The converter verifies both archive digests before using an AAR's `jni/<abi>/<name>.so` bytes as evidence for `lib/<abi>/<name>.so` in an APK or `<module>/lib/<abi>/<name>.so` in an AAB. Stripping or repacking that changes the expanded bytes leaves a possible contributor. Files missing from the app produce no mapping.

Only numbered AARs next to the report are accepted. Each report may identify up to 512 AARs. The converter limits aggregate AAR and expanded JNI bytes to 4 GiB, individual reports and the output map to 1 MiB each, and the output to 4,096 rows. The [archive limits](archive.md) also apply. RelDoc never launches Gradle or executes code from these inputs.

## Other build systems and Flutter

An independent build pipeline can emit the same map directly. A Flutter package may use a component such as `pub:voice_plugin` with its resolved package version. Record its actual output path and digests from the build. Omit the digest fields when only a possible contributor is known. For example, this version 1 map records an unverified candidate for a shipped Android library.

```json
{
  "schema_version": 1,
  "mappings": [
    {
      "path": "lib/arm64-v8a/libvoice.so",
      "component": "pub:voice_plugin",
      "version": "1.2.3"
    }
  ]
}
```
