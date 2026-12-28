# Check a release in GitHub Actions

[Español](#comprobar-una-versión-en-github-actions)

Copy [release.yml](release.yml) to `.github/workflows/reldoc.yml` in a trusted RelDoc checkout. Choose **Run workflow → demo** to generate and verify simulated standalone APKs. The summary should show exit `0` and a resolved `NATIVE_MISSING` for `armv7-es`. The demo checks packaging only.

## Summary language

Choose `en` (default) or `es` in **Run workflow**. In an existing job or local shell, set `RELDOC_LOCALE` for [check.mjs](check.mjs). Spanish accepts `es`, `es-MX`, `es_AR` and other regional variants, ignoring case. Other languages fall back to English. The wrapper passes `--locale en` or `--locale es` to the CLI and includes the same flag in the verification command. The rule IDs, profile names, library paths, device selection and exit codes stay the same.

When verification reports a persistent issue, the summary shows the rebuild's evidence. An unverified library was missing in the candidate and could not be checked again. Review the original ABI and device coverage. Exit `2` can also include confirmed blockers in the latest build. Fix those and complete the missing checks before release.

## Use your own APKs

1. Keep a reviewed snapshot of RelDoc, including [check.mjs](check.mjs) and `Cargo.lock`, in your repository. For example, set `RELDOC_ROOT: tools/reldoc` if that directory holds the snapshot. The workflow checks out the run's commit with read-only repository permissions, pins both actions to full SHAs, installs Node 24.22.3 and Rust 1.101.0 and fetches locked dependencies. The build and analysis then work offline.
2. Run `reldoc init --out config` once. Review the library rules, mandatory profile names and device JSON before committing that configuration. Set `POLICY` to `config/android.json` or `config/flutter.json` for Flutter release APKs. Use the same [policy and devices](../../docs/policy.md) locally and in CI.
3. Place the check after your existing step that supplies the prebuilt files on the same runner. Set `BASELINE` to the previous release, `CANDIDATE` to the proposed update and `REBUILD` to the later repair. Adjust the paths in the workflow. **A fresh runner has no private APKs.** Missing files fail the check with exit `2`. Keep APKs and signing material out of Git.
4. For a required release check, remove the demo step and the `if` on **Check supplied APKs**. Use `MODE: compare` for the first two builds or `MODE: verify` for all three. Keep the Node invocation last in its step. A new blocker fails verification even if the original one was fixed.

The [wrapper](check.mjs) appends the CLI exit, coverage, up to 12 findings and a quoted Bash verification command to `GITHUB_STEP_SUMMARY`. Run that command locally with the same environment variables. Use public profile, module and library names. The wrapper omits local paths, raw logs and signing details. It uploads no builds or reports. With no summary file configured it prints the Markdown locally.

| CLI exit | Action |
| --- | --- |
| 0 | Requested checks passed. Still test runtime behavior on the target devices. |
| 1 | Block release. Fix the reported regression or policy violation. |
| 2 | Block release. Check inputs or restore missing evidence. Confirmed findings can coexist with an incomplete check. |

If the CLI cannot start, the report exceeds 64 MiB or the summary cannot be written, the wrapper also fails the step. To check AAB device delivery, provision [Java and bundletool](../../docs/android.md) separately. This workflow supplies neither.

## Local demo

From the repository root with the pinned tools and a fresh `.reldoc/ci-demo` directory, run in Bash. The comparison must exit `1` and verification must exit `0`.

```sh
set -e
cargo build --locked --release
export RELDOC=./target/release/reldoc
export BASELINE=.reldoc/ci-demo/good.apk CANDIDATE=.reldoc/ci-demo/broken.apk
export REBUILD=.reldoc/ci-demo/fixed.apk POLICY=.reldoc/ci-demo/policy.json
export DEVICES=examples/devices
"$RELDOC" demo --out .reldoc/ci-demo
status=0
node examples/ci/check.mjs compare || status=$?
test "$status" -eq 1
node examples/ci/check.mjs verify
```

For a Spanish summary using these files, run `RELDOC_LOCALE=es-MX node examples/ci/check.mjs verify` in Bash. After the release build, run `node --test scripts/ci-example.test.mjs` in Bash or PowerShell to exercise both languages and all five scenarios with the real CLI and simulated inputs.

## Comprobar una versión en GitHub Actions

Copia [release.yml](release.yml) en `.github/workflows/reldoc.yml` en una copia de confianza de RelDoc. Elige **Run workflow → demo** para generar y verificar APK simulados. El resumen debe mostrar el código `0` y el hallazgo `NATIVE_MISSING` resuelto para `armv7-es`. La demostración solo comprueba el empaquetado.

### Idioma del resumen

Elige `es` en **Run workflow** para ver el resumen en español. El idioma predeterminado es el inglés. En un flujo existente o en la terminal, define `RELDOC_LOCALE` para [check.mjs](check.mjs). Puedes usar `es`, `es-MX`, `es_AR` y otras variantes regionales sin distinguir mayúsculas y minúsculas. Para los demás idiomas se usa el inglés. El script pasa `--locale es` o `--locale en` a la CLI e incluye la misma opción en el comando de verificación. Se conservan los identificadores de las reglas, los nombres de los perfiles, las rutas de las bibliotecas, la selección de dispositivos y los códigos de salida.

Si el problema persiste, el resumen muestra las pruebas de la nueva compilación. Una biblioteca **sin verificar** faltaba en la versión candidata y no se pudo volver a comprobar. Revisa la ABI y la cobertura del dispositivo originales. El código `2` también puede indicar bloqueos confirmados en la última compilación. Corrígelos y completa las comprobaciones pendientes antes de publicar.

### Usar tus propios APK

1. Guarda en tu repositorio una copia revisada de RelDoc que incluya [check.mjs](check.mjs) y `Cargo.lock`. Si la guardas en `tools/reldoc`, configura `RELDOC_ROOT: tools/reldoc`. El flujo usa el commit de la ejecución con permisos de solo lectura, fija las dos acciones por SHA completo, instala Node 24.22.3 y Rust 1.101.0 y descarga las dependencias fijadas. Después compila y analiza sin conexión.
2. Ejecuta `reldoc init --out config` una vez. Revisa las bibliotecas, los nombres de los perfiles obligatorios y los JSON de dispositivos antes de guardar la configuración en Git. Usa `POLICY: config/android.json` o `POLICY: config/flutter.json` para APK de Flutter en modo release. Conserva la misma [política y los mismos dispositivos](../../docs/policy.md) en local y en CI.
3. Coloca la comprobación después del paso que prepara los APK ya compilados en el mismo ejecutor. Define `BASELINE` para la versión anterior, `CANDIDATE` para la propuesta y `REBUILD` para la corrección. Ajusta las rutas. **Un ejecutor nuevo no tiene tus APK privados.** Si faltan archivos, la comprobación falla con el código `2`. Mantén los APK y el material de firma fuera de Git.
4. Para exigir la comprobación antes de publicar, elimina el paso de demostración y la condición `if` de **Check supplied APKs**. Usa `MODE: compare` para las dos primeras compilaciones o `MODE: verify` para las tres. Deja el comando de Node al final del paso. Un bloqueo nuevo hace fallar la verificación aunque se haya resuelto el anterior.

El [script](check.mjs) añade a `GITHUB_STEP_SUMMARY` el código de salida original, la cobertura, hasta 12 hallazgos y un comando de Bash para verificar la corrección. Ejecútalo en local con las mismas variables de entorno. Usa nombres públicos para perfiles, módulos y bibliotecas. El resumen omite rutas privadas, registros completos y datos de firma. El script no sube compilaciones ni informes. Si no se configura un archivo de resumen, imprime el Markdown en la terminal.

- `0` indica que se superaron las comprobaciones solicitadas. Prueba también la aplicación en los dispositivos previstos.
- `1` bloquea la publicación. Corrige la regresión o el incumplimiento de la política.
- `2` bloquea la publicación. Revisa los datos de entrada o recupera las pruebas que faltan. Una comprobación incompleta puede conservar fallos confirmados.

El paso también falla si la CLI no arranca, el informe supera 64 MiB o no se puede escribir el resumen. Para comprobar la entrega de AAB a dispositivos, prepara [Java y bundletool](../../docs/android.md) por separado.

### Demostración local

Usa los [comandos de Bash](#local-demo) desde la raíz del repositorio con las herramientas indicadas y un directorio `.reldoc/ci-demo` nuevo. Añade `export RELDOC_LOCALE=es-MX` antes de la comparación. La comparación debe devolver `1` y la verificación `0`. Para repetir la verificación en español con los mismos archivos, ejecuta `RELDOC_LOCALE=es-MX node examples/ci/check.mjs verify` en Bash.

Después de compilar en modo release, ejecuta `node --test scripts/ci-example.test.mjs` en Bash o PowerShell para comprobar ambos idiomas y los cinco casos con la CLI real y entradas simuladas.
