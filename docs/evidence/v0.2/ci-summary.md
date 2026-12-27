## RelDoc compare · CLI exit 1

Stop release. Repair the blockers and rebuild.

**Simulated inputs** · 4 supported · 0 unsupported · 0 unknown

| Profile | Rule | State | Evidence |
| --- | --- | --- | --- |
| `armv7-es` | `NATIVE_MISSING` | `error` | `base` `lib/armeabi-v7a/libvoice.so` missing |

Verify the rebuild with the same environment (Bash)

```sh
"$RELDOC" verify "$BASELINE" "$CANDIDATE" "$REBUILD" --devices "$DEVICES" --policy "$POLICY"
```
## RelDoc verify · CLI exit 0

Requested checks passed.

**Simulated inputs** · 4 supported · 0 unsupported · 0 unknown

| Profile | Rule | State | Evidence |
| --- | --- | --- | --- |
| `armv7-es` | `NATIVE_MISSING` | `resolved` | `base` `lib/armeabi-v7a/libvoice.so` restored |

Verify the rebuild with the same environment (Bash)

```sh
"$RELDOC" verify "$BASELINE" "$CANDIDATE" "$REBUILD" --devices "$DEVICES" --policy "$POLICY"
```
