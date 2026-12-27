# Report a security concern

Use **Report a vulnerability** on the [repository Security tab](https://github.com/DattaDhebe/reldoc/security) when available. If the button is absent, ask a maintainer for a private channel without describing the issue publicly. See [GitHub's private reporting guide](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately).

Share the affected RelDoc version or commit, platform, file and line, expected and observed behavior and a minimal reproduction using public or synthetic files. Redact identifiers and private paths. Keep secrets, production keys, private builds and unredacted logs out of reports, issues and screenshots.

## The public signing fixture

The [Android example](docs/android.md#analysis-isolation) documents [public-test-only.p12](examples/android/public-test-only.p12). Its test key and sample password are deliberately public. Bundletool needs a consistent signer to generate temporary APK sets locally for comparison. **Never use this fixture for release signing, installation, authentication or trust.** No RelDoc example needs your production key, keystore password, Play account or signing service.

The expected SHA-256 is `72fff4516363e141dcea5101b0de0571f4e1032b83abd9fb4e8ca8a73bde7ce4`. The analyzer checks the embedded bytes before staging the fixture. `reldoc doctor --mode aab-device` checks the same pin. Stop on a mismatch and check the source and executable against a trusted revision. Do not replace the expected hash to make the check pass.

## Check a scanner match privately

1. Open the scanner dashboard directly. Record the repository, commit, path, line and detector name without copying the matched value.
2. Inspect that revision locally. Confirm whether the matched argument belongs exclusively to the public fixture in `src/delivery.rs` or the benchmark reference in `benchmarks/Reference.java`. The detector name alone cannot establish this.
3. In a checkout of that revision, run `sha256sum examples/android/public-test-only.p12` on Linux, `shasum -a 256 examples/android/public-test-only.p12` on macOS or `Get-FileHash examples/android/public-test-only.p12 -Algorithm SHA256` in PowerShell. Compare the full digest above. A matching file does not establish how a particular value was used.
4. Confirm the usage and the digest together. Keep scanning enabled. Record the reviewed evidence privately, without the match. Do not automatically dismiss alerts or exclude entire files, directories or detectors. For any other use or uncertain match, notify the owner privately and follow the [incident remediation process](https://docs.gitguardian.com/internal-repositories-monitoring/remediate/overview). Revoke or rotate any exposed real credential through its issuer.

## Informar de un problema de seguridad

Usa **Report a vulnerability** en la [pestaña de seguridad](https://github.com/DattaDhebe/reldoc/security) si está disponible. Si no aparece, pide un canal privado al responsable sin publicar detalles. Indica la versión, el sistema, el archivo y la línea. Usa datos simulados. Omite valores detectados, rutas privadas, claves y registros sin censurar.

La [clave de prueba](docs/android.md#analysis-isolation) y su contraseña son públicas. Solo sirven para generar APK temporales con bundletool. Nunca las uses para publicar ni instales esos APK. Los ejemplos no solicitan claves de producción. Comprueba en privado la revisión, el uso exclusivo de la clave de prueba y el SHA-256 indicado arriba. Si hay dudas, avisa al responsable en privado. Mantén activo el escaneo, sin exclusiones generales ni descartes automáticos.
