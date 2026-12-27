# Reading Android artifacts

RelDoc accepts a standalone `.apk` or an Android App Bundle ending in `.aab`. Use the same kind on both sides of a comparison. An APK taken from a split installation can omit code and resources that another split supplies. When the manifest declares a split ID, split dependency, required split types or required split metadata, use the original bundle with your device profiles instead.

## Identity

The APK reader decodes Android binary XML from `AndroidManifest.xml`, including UTF-8 and UTF-16 string pools and typed attributes. Its layout follows the Android framework's [ResourceTypes.h](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/libs/androidfw/include/androidfw/ResourceTypes.h). The AAB reader decodes the XML nodes and compiled values in each `<module>/manifest/AndroidManifest.xml` using a subset of [AAPT2 Resources.proto](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/tools/aapt2/Resources.proto). The Rust readers are in [src/archive](../src/archive).

The base manifest supplies the package ID and version. RelDoc combines `versionCodeMajor` and `versionCode` into a 64-bit number. An omitted code defaults to zero and an omitted version name to JSON `null`. A version name expressed as a resource reference can appear as its reference. RelDoc does not load string resources. The minimum SDK defaults to 1 and the target SDK defaults to the minimum. SDK values must be numeric. Use a build targeting a numbered SDK for comparisons involving preview codenames.

Android has no single universal product-flavor field. To compare declared variants, include a literal value in the application's manifest metadata on each build.

```xml
<meta-data android:name="io.reldoc.variant" android:value="prodRelease" />
```

Alternatively include UTF-8 text in `reldoc-variant.txt` at the archive root or `base/root/reldoc-variant.txt` inside an AAB. Use up to 128 bytes of letters, digits, dots, underscores or hyphens. Conflicting declarations within a build are invalid. An absent declaration yields `null`. File names do not infer a variant. The demo sets `release` and includes `assets/reldoc-simulated.txt` to identify simulated data.

For AABs, `modules` lists modules with manifests. The `unknown_modules` subset includes modules with conditions, on-demand or fast-follow delivery, and removable modules. The archive alone cannot establish what any particular device receives. Android installation, native loading, startup and playback still need device tests.

## Byte accounting

The whole archive byte count includes ZIP metadata, alignment and signatures. Each file contributes once to an entry category, after removing the module prefix for an AAB.

| Category | Paths |
| --- | --- |
| `native` | `lib/<abi>/*.so` |
| `dex` | DEX files at the root or in `dex/` |
| `resources` | `res/`, `resources.arsc`, `resources.pb` |
| `assets` | `assets/`, including Flutter assets |
| `other` | Remaining files, including manifests and ZIP file entries containing signing metadata |

Entry deltas subtract the baseline byte count from the candidate byte count, with absent entries counted as zero. The list omits files with zero change in both byte counts. RelDoc sorts by absolute compressed delta, then absolute expanded delta, then path. A file can change contents without changing length. The sum of entry changes excludes ZIP overhead. Neither the archive delta nor the entry sum predicts the compressed download measured by bundletool.

## Input bounds

| Per archive | Maximum |
| --- | ---: |
| File length | 1 GiB |
| Sum of expanded file lengths | 2 GiB |
| ZIP records, including directories | 32,768 |
| Central directory | 32 MiB |
| UTF-8 entry path | 1,024 bytes |
| Manifest length per module | 1 MiB |
| Modules | 128 |
| Native architectures | 64 |
| XML nesting levels | 64 |

Use single-part classic ZIP archives with stored or deflated entries. ZIP64, encrypted files, symbolic links, duplicate paths, absolute paths, backslashes, traversal segments and inconsistent local names are rejected. The reader streams file contents for CRC and SHA-256 checks. Matching SHA-256 values bind evidence to the measured bytes. They do not authenticate the publisher or validate an APK signature.

Run the archive-specific tests with `cargo test --locked --lib archive::tests`. They exercise both manifest encodings, module delivery, byte accounting, incomplete splits, cancellation, malformed inputs and size limits.
