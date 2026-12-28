# Troubleshooting

Use `reldoc --version`, `rustc -vV` and `java -version` to identify your tools. Keep private build files, signing keys, computer paths, environment dumps and raw tool logs out of shared reports.

For v0.4 and later, try `reldoc --locale es --help` or `reldoc --locale ar --help`. Follow the [Spanish](es.md) or [Arabic](ar.md) setup guide. Use a UTF-8 terminal with bidirectional text support or read the Markdown report in a compatible viewer. If punctuation moves around a path, copy the exact value from JSON. Changing `--locale` leaves device selection unchanged.

| Symptom | What to check |
| --- | --- |
| Command unavailable | Run `cargo install --locked --path .` from the checkout and reopen your shell after adding Cargo's bin directory to PATH. For a local build, use `./target/release/reldoc` or `.\target\release\reldoc.exe` |
| Missing linker or assembler | Install your platform build tools. Windows MSVC needs the C++ build tools and Windows SDK. If using Windows GNU, ensure the matching MinGW-w64 binutils assembler and its DLLs are available to dlltool |
| Demo creation fails | Choose a fresh or empty writable directory. Existing demo files are never overwritten |
| Compare exits 1 | This is expected for the demo. Read the affected profile, ABI, evidence and recommended test. Check whether warnings were promoted |
| Exit 2 or incomplete JSON report | Check stderr first and then both comparison error lists. A required measurement or module may be unknown even if another finding is confirmed |
| Invalid ZIP, split or manifest | Use the original standalone APK or AAB. Avoid split-installation fragments, renamed files, text manifests, encrypted, truncated and ZIP64 archives. Check [the input limits](archive.md) |
| Different IDs or variants | Compare the same application, artifact kind and product flavor. Check `reldoc inspect` on each build and use matching [variant declarations](archive.md) |
| Invalid JSON | Save as UTF-8. Check `schema_version`, case-sensitive field names and numeric types against [the schemas](../schemas/v1). In Windows PowerShell 5.1, redirected output can be UTF-16. Use PowerShell 7 or explicitly write UTF-8 |
| Java or bundletool unavailable | Configure absolute paths to Java 17 and the official bundletool 1.18.3 JAR. Check its SHA-256 against [the Android guide](android.md). MCP requires these settings at server startup |
| Bundle creation fails | Check the AAB with your trusted local bundletool, free disk space and allow Java to resolve staged files and execute its embedded AAPT2 in the OS temporary directory. Sandboxes and no-exec volumes can prevent this. Use a permitted private temporary location |
| No device rows or unexpected ABI | Point `--devices` at a single JSON profile or dedicated directory. Check ordered ABIs, language tags, density and SDK. Without profiles, rows represent archive ABIs only |
| Device estimate unavailable or different from archive growth | Device budgets require matched AAB selections. Compare the upper bounds from `get-size total`. Signing, compression and split targeting affect estimates. A Play update may transfer a different number of bytes |
| Unverified library or unknown owner | Check install-time versus conditional delivery. Provide an ownership map matching both the artifact and uncompressed entry digests. Build-time transformations may change native bytes |
| MCP appears idle | A client must initialize the stdio connection. Use a narrow root, relative paths, no links or parent traversal, and the [client examples](mcp.md). Stop any running copy before replacing a Windows executable |
| MCP timeout, busy or oversized results | Send one request at a time, reduce the set of devices, and follow `next_offset`. Join report fragments before parsing them. Start again if the digest changes between pages |

For reproducible issues, provide a small original fixture, the exact subcommand and exit status, the stable rule ID and expected behavior. Review all file names, package identifiers and device metadata before sharing any report.
