# Check a release in GitHub Actions

[Español](#comprobar-una-versión-en-github-actions) · [العربية](#arabic)

Copy [release.yml](release.yml) to `.github/workflows/reldoc.yml` in a trusted RelDoc checkout. Choose **Run workflow → demo** to generate and verify simulated standalone APKs. The summary should show exit `0` and a resolved `NATIVE_MISSING` for `armv7-es`. The demo checks packaging only.

## Summary language

Choose English (`en`, default), Spanish (`es`) or Arabic (`ar`) in **Run workflow**. The Spanish and Arabic translations are awaiting fluent review.

In an existing job or local shell, set `RELDOC_LOCALE` for [check.mjs](check.mjs). Regional tags such as `es-MX`, `es_AR`, `ar-EG` and `AR_sa` use the base language, ignoring case. Other languages fall back to English. The wrapper passes only `--locale en`, `--locale es` or `--locale ar` to the CLI and includes the same flag in the verification command. Rule IDs, profile names, library paths, device selection and exit codes stay the same. The display language never replaces the device’s ordered `supportedLocales`.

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

To repeat the verification in Spanish or Arabic, run the following commands in the same Bash session.

```sh
RELDOC_LOCALE=es-MX node examples/ci/check.mjs verify
RELDOC_LOCALE=ar-EG node examples/ci/check.mjs verify
```

After the release build, run `node --test scripts/ci-example.test.mjs` in Bash or PowerShell to exercise all three languages with the real CLI and simulated inputs.

## Comprobar una versión en GitHub Actions

**Traducción pendiente de revisión lingüística.**

Copia [release.yml](release.yml) en `.github/workflows/reldoc.yml` en una copia de confianza de RelDoc. Elige **Run workflow → demo** para generar y verificar APK simulados. El resumen debe mostrar el código `0` y el hallazgo `NATIVE_MISSING` resuelto para `armv7-es`. La demostración solo comprueba el empaquetado.

### Idioma del resumen

Elige español (`es`), árabe (`ar`) o inglés (`en`, predeterminado) en **Run workflow**. En un flujo existente o en la terminal, define `RELDOC_LOCALE` para [check.mjs](check.mjs). Se aceptan variantes regionales como `es-MX`, `es_AR`, `ar-EG` y `AR_sa` sin distinguir mayúsculas y minúsculas. Para los demás idiomas se usa el inglés. El script pasa `--locale es`, `--locale ar` o `--locale en` a la CLI e incluye la misma opción en el comando de verificación. Se conservan los identificadores de las reglas, los nombres de los perfiles, las rutas de las bibliotecas, la selección de dispositivos, el orden de `supportedLocales` y los códigos de salida.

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

Después de compilar en modo release, ejecuta `node --test scripts/ci-example.test.mjs` en Bash o PowerShell para comprobar los tres idiomas con la CLI real y entradas simuladas.

<a id="arabic"></a>
<div dir="rtl" lang="ar">

## فحص الإصدار في GitHub Actions

**هذه ترجمة أولية بانتظار مراجعة لغوية من شخص يجيد العربية.**

انسخ [release.yml](release.yml) إلى `.github/workflows/reldoc.yml` في نسخة موثوقة من مستودع RelDoc. اختر **Run workflow** ثم `demo` وحدّد اللغة `ar`. ينشئ المثال ملفات APK للمحاكاة ويتحقق من الإصلاح. يُفترض أن ترى رمز الخروج `0` وحلّ المشكلة `NATIVE_MISSING` للجهاز `armv7-es`. يفحص المثال محتويات الحزمة فقط، ويبقى اختبار التشغيل على الجهاز ضروريًا.

### لغة الملخص

يمكنك اختيار العربية `ar` أو الإسبانية `es` أو الإنجليزية `en`، وهي اللغة الافتراضية. في مهمة موجودة أو في الطرفية، اضبط `RELDOC_LOCALE` عند تشغيل [check.mjs](check.mjs). تعطي القيمتان `ar-EG` و`AR_sa` ملخصًا بالعربية وأمر تحقق يتضمن `--locale ar`. تستخدم اللغات الأخرى غير المتاحة الإنجليزية. تبقى معرّفات القواعد وأسماء الأجهزة ومسارات المكتبات ورموز الخروج كما هي. لا يغيّر اختيار اللغة ترتيب اللغات في `supportedLocales` أو أولوية المعماريات في `supportedAbis`.

### استخدام ملفات APK الخاصة بك

1. احفظ نسخة راجعتها من RelDoc مع ملفّي `check.mjs` و`Cargo.lock`. إذا كانت في `tools/reldoc` فاضبط `RELDOC_ROOT` على هذا المسار. يحتاج سير العمل إلى إذن قراءة المستودع فقط. يثبّت Node 24.22.3 وRust 1.101.0 وينزّل الاعتماديات المحددة ثم يبني الأداة ويحلّل الملفات دون اتصال.
2. شغّل `reldoc init --out config --locale ar` مرة واحدة. راجع أسماء الأجهزة الإلزامية وملفاتها وقواعد المكتبات. اضبط `POLICY` على `config/android.json` أو `config/flutter.json` لإصدارات Flutter، واضبط `DEVICES` على `config/devices`. استخدم [السياسة والأجهزة نفسها](../../docs/policy.md) محليًا وفي الفحص الآلي.
3. أضف الفحص بعد الخطوة التي تضع ملفات APK المبنية مسبقًا على المنفّذ نفسه. حدّد مسار الإصدار السابق في `BASELINE` والمرشح في `CANDIDATE` والمصحح في `REBUILD`. لا تضع ملفات APK أو مفاتيح التوقيع في Git. غياب الملفات المطلوبة يؤدي إلى الرمز `2`.
4. لجعل الفحص إلزاميًا، احذف خطوة المحاكاة وشرط `if` من خطوة **Check supplied APKs**. اختر `compare` في `MODE` للمقارنة بين الإصدارين الأولين، أو `verify` للتحقق من الإصلاح باستخدام الإصدارات الثلاثة. اترك أمر Node في نهاية الخطوة. ظهور مشكلة مانعة جديدة يفشل التحقق حتى لو حُلت المشكلة السابقة.

يتضمن `GITHUB_STEP_SUMMARY` رمز الخروج الأصلي وتغطية الأجهزة وما يصل إلى 12 نتيجة وأمر تحقق يمكن نسخه إلى Bash. استخدم أسماء علنية للأجهزة والوحدات والمكتبات. يحجب الملخص المسارات المحلية وسجلات التشغيل وبيانات التوقيع. لا يرفع البرنامج ملفات الإصدار أو التقارير. إذا لم تحدد ملفًا للملخص فستظهر النتيجة في الطرفية.

- يعني `0` أن الفحوص المطلوبة نجحت. اختبر التطبيق على الأجهزة المستهدفة.
- يعني `1` أن النشر يجب أن يتوقف. أصلح المشكلة وأعد البناء. إذا استمرت المشكلة فستظهر أدلة الإصدار المصحح.
- يعني `2` أن الفحص غير مكتمل أو المدخلات غير صالحة. أوقف النشر وأكمل الأدلة وأصلح أي مشكلات مؤكدة. إذا تعذّر التحقق من مكتبة مفقودة، فراجع تغطية الجهاز ومعمارية ABI الأصلية.

تفشل الخطوة أيضًا إذا تعذّر تشغيل الأداة أو تجاوز التقرير 64 MiB أو تعذّرت كتابة الملخص. لفحص تسليم حزم AAB للأجهزة، جهّز [Java وbundletool](../../docs/android.md) بشكل منفصل.

### تجربة محلية

اتبع [أوامر Bash](#local-demo) من جذر المستودع باستخدام مجلد جديد باسم `.reldoc/ci-demo`. شغّل `export RELDOC_LOCALE=ar-EG` قبل المقارنة. يجب أن تعيد المقارنة الرمز `1` والتحقق الرمز `0`. لإعادة التحقق بالعربية ثم اختبار اللغات الثلاث باستخدام الأداة الفعلية وملفات المحاكاة، شغّل الأمرين التاليين في جلسة Bash نفسها.

</div>

```sh
RELDOC_LOCALE=ar-EG node examples/ci/check.mjs verify
node --test scripts/ci-example.test.mjs
```
