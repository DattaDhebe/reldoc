# Screen-reader verification

[Español](#prueba-con-un-lector-de-pantalla) · [العربية](#arabic)

Use the [demo](index.html) and [challenge](challenge/index.html) with recorded data. The tests do not require an APK, a customer project or sign-in. [Review the Windows test log](evidence/nvda-0.5.0.txt).

## What each check measures

| Check | Evidence | Limits |
| --- | --- | --- |
| [Browser tests](../scripts/browser/accessibility.test.mjs) | Keyboard navigation, visible focus, localized accessible names, computed descriptions, live regions, invalid states, layouts and axe rules | A browser tree cannot tell us what a screen reader actually announces. |
| Live NVDA on Windows | The running reader reports browser objects and read-only text labels containing actual CLI output. A test observer checks the speech sequence. | Object navigation does not prove that the reader automatically announces every update. |
| [Orca test](../scripts/browser/orca.mjs) | A running GNOME Orca process receives events from the browser through AT-SPI. The test checks new speech output generated after each keyboard action. | It reads Orca's speech records. No one listens to the synthesized audio. |
| Human walkthrough | A person checks the order, pacing, pronunciation, usability and clarity of each announcement with their preferred voice and browser. | Record a separate outcome for every tested combination. Fluent language review remains separate. |

## Linux automatic announcements

[Orca 46.1 passed 12 of 12 checks](https://github.com/DattaDhebe/reldoc/actions/runs/52368208434/job/161977269243) with Chromium 158.0.8127.88 on Ubuntu 24.04 at commit `378f455`. The test used an isolated desktop with a silent audio sink. It checked for new speech after Tab moved focus or Enter activated a control. [See the phrases matched in all three languages](evidence/orca-0.5.0.txt).

| Keyboard action | English phrase | Español | العربية |
| --- | --- | --- | --- |
| Focus the demo repair button | Verify fix | Verificar | تحقّق |
| Activate the repair | Library restored | Biblioteca restaurada | استُعيدت المكتبة |
| Focus the challenge submission button | Flag this profile | Marcar este perfil | حدّد هذا الجهاز |
| Submit the initial choice | Both builds deliver | Ambas versiones entregan | يتلقّى هذا الجهاز الملف |

This check covers four keyboard actions per language. A listener still needs to judge pronunciation, timing and clarity. The [first attempt](https://github.com/DattaDhebe/reldoc/actions/runs/52365782450) timed out downloading packages before Orca started. The successful job used Ubuntu’s signed archive directly.

## Windows checks on 28–29 December 2026

On Windows x64, portable NVDA 2026.3.1 reported **15 of 15 browser objects** and **12 of 12 selected CLI lines** in the v0.5.0 working tree. A temporary observer checked NVDA's speech sequence for the expected letters and digits, ignoring case, diacritics, direction marks, whitespace and punctuation. The log includes test identifiers and outcomes. Audio was silent. This checks what the running reader sent for speech. It leaves voice quality, punctuation and pronunciation for a listener.

### Browser object navigation

The test used Brave 159.1.101.68 with an empty profile on a private, noninteractive desktop. After each keyboard action, a temporary NVDA test plugin located the expected object inside the local RelDoc document through Windows UI Automation. It set that object as NVDA's navigator object and invoked **Report current navigator object**. The test then checked NVDA's generated speech for the expected phrase. The result covers these five objects per language.

| Action or element | English | Español | العربية |
| --- | --- | --- | --- |
| Tab to the verification button | Verify fix | Verificar | تحقّق |
| Activate it and read the updated heading | Library restored | Biblioteca restaurada | استُعيدت المكتبة |
| Enter `100001` in the size budget and read the alert | Enter a whole number | Usa un número entero | أدخل عددًا صحيحًا |
| Tab to the first challenge submit button | Flag this profile | Marcar este perfil | حدّد هذا الجهاز |
| Submit the initial device and read the feedback | Both builds deliver | Ambas versiones entregan | يتلقّى هذا الجهاز الملف |

To repeat manually, follow the local server instructions below. Use the desktop keyboard layout with Num Lock off. Move the navigator object to the focused control with **NVDA + numpad minus**. Use object navigation to reach the updated heading, alert or correction. Press **NVDA + numpad 5** once to report each object. Compare the output with the table. Repeat for each language. Record whether the same feedback is announced automatically before requesting it.

The initial Edge process could not start in the private station. The first Brave attempt produced **no confirmed automatic focus announcements** there. The later NVDA object navigation and Linux Orca results leave automatic announcements on Windows unverified.

### CLI summary lines

The test put unedited lines from the CLI summary into read-only Windows text labels on the same type of isolated desktop. For each label, NVDA reported the current navigator object. These results cover the text in a read-only viewer. A terminal emulator may handle prompts, direction marks and lines differently.

| Locale | Candidate verdict | Missing library and remedy | Rebuild verdict | Resolution counts |
| --- | --- | --- | --- | --- |
| English | Fail, exit 1 | Pass | Pass, exit 0 | 1 resolved |
| Spanish | Fallo, salida 1 | Pass | Aprobado, salida 0 | 1 resuelta |
| Arabic | فشل، رمز الخروج 1 | Pass | نجاح، رمز الخروج 0 | تم حلها 1 |

The [test log](evidence/nvda-0.5.0.txt) includes SHA-256 hashes for both local builds and the [official NVDA package](https://download.nvaccess.org/releases/2026.3.1/nvda_2026.3.1.exe), which had a valid NV Access Limited signature. A later rebuild of RelDoc 0.5.0 reproduced the same 12 lines byte for byte. From the repository root, use Node.js to repeat this comparison. It creates fresh demo files in a temporary directory and checks both exit codes and the SHA-256 digest of the selected lines. This command does not start NVDA.

```sh
node scripts/browser/reader-lines.mjs target/release/reldoc.exe a756e33421fe728a5afef6702bb11cda394f3d62ca54047f34e92f0b9b549d6e
```

On Linux or macOS, use `target/release/reldoc`. If the output changes intentionally, repeat the reader test before recording a new digest.

To repeat the content check manually with [NVDA object navigation](https://download.nvaccess.org/releases/2026.3.1/documentation/userGuide.html), run each command from a new working directory with RelDoc on PATH. Continue after the intentional comparison failure. The files contain only simulated demo data.

```powershell
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
reldoc demo --out demo
Set-Location -LiteralPath demo
foreach ($lang in 'en', 'es', 'ar') {
    $before = @(reldoc compare good.apk broken.apk --policy policy.json --format summary --locale $lang | Where-Object { $_.Trim() })
    if ($LASTEXITCODE -ne 1) { throw 'Expected the candidate to fail' }
    $after = @(reldoc verify good.apk broken.apk fixed.apk --policy policy.json --format summary --locale $lang | Where-Object { $_.Trim() })
    if ($LASTEXITCODE -ne 0) { throw 'Expected the repair to pass' }
    $before[0], ($before | Select-String 'NATIVE_MISSING').Line, $after[0], $after[3] | Set-Content -Encoding UTF8 -LiteralPath "$lang.txt"
}
```

Open each UTF-8 file in a text viewer. Read the four lines separately. Confirm both exit codes, `NATIVE_MISSING`, `lib/armeabi-v7a/libvoice.so`, the suggested repair and exactly one resolution. Try a normal terminal as a separate test. If the terminal reorders punctuation, compare the path against JSON.

### Browser automation

On 28 December the local Edge 159.0.4402.78 suite passed 18 tests with axe-core 4.10.3. Eight page states in three languages at 320 and 1280 pixels gave 48 automated checks, including invalid budget recovery. These checks use Chromium's accessibility tree. They do not establish human screen-reader usability.

## Run the automated checks

From the repository root, use Node 24. On Windows use `npm.cmd` when PowerShell blocks scripts. The browser suite uses Edge on Windows or Chrome elsewhere. Set `RELDOC_BROWSER` to an absolute Chromium executable path to override that choice.

```sh
npm ci --prefix scripts/browser --ignore-scripts --no-audit --no-fund
npm test --prefix scripts/browser
```

To exercise the running reader, use the [screen reader workflow](../.github/workflows/screen-reader.yml) on a disposable Ubuntu 24.04 runner. On an equivalent fresh Linux test machine, install the Debian packages listed in that workflow, including a Chrome browser separately if absent. Run the npm installation above and then run the following.

```sh
bash scripts/browser/orca.sh
```

The script opens a private Xvfb display and a D-Bus session with a temporary home, Orca settings and a silent audio sink. It refuses to run alongside another Orca process owned by the same account. The test loads only local RelDoc assets. It checks the **Verify fix** button and the **Library restored** announcement, then the challenge's **Flag this profile** button and corrective feedback for the first device. It repeats these four checks in English, Spanish and Arabic. A missing utterance fails the test. The reader's diagnostic file stays inside the disposable session and the script removes it on exit. The workflow retains only the status, expected text and version information.

The test uses the [speech output generated by Orca](https://github.com/GNOME/orca/blob/gnome-46/src/orca/speech.py). The browser automation cannot establish whether a chosen voice pronounces a filename correctly.

## Human walkthrough

Use a screen reader you already know. Record the reader and version, browser and version, OS, language, voice, zoom, viewport, commit and date. Choose a clean browser profile and a document without personal information. If testing the local version, from the repository root run `python -m http.server 8080 --bind 127.0.0.1 --directory docs`. Open [the local demo](http://127.0.0.1:8080/) and [the local challenge](http://127.0.0.1:8080/challenge/). Stop the server with Ctrl+C when finished.

1. Pick a language using the keyboard. Check the current language, preview message and direction. Tab through each scenario and device profile. The name, device language, selection and pass or fail result should make sense together.
2. Verify the repair. Listen for a successful check, exit 0 and the restored library. Move through the details to hear the ARMv7 path. The same long path should not repeat on every keystroke.
3. In **Size budget**, enter `70000`, then replace it with `100001`. Tab away. Listen for the valid range. Confirm that no old pass remains and JSON export is unavailable. Restore the last valid limit or edit the value. Check that `66395` fails and `66396` passes. Use ungrouped digits.
4. In the challenge, submit the initial profile. Confirm the corrective message. Choose ARMv7 Spanish and continue. Check whether focus announces each new heading and question. Use the radio buttons to choose the answer that still calls for a playback test. On the budget step, try an invalid value, a low value and the exact passing limit. Confirm that the result and restart controls are reachable.
5. Repeat at 200% zoom and a narrow viewport. Check mixed Arabic and Latin names, punctuation, byte values and both Arabic digit sets. Record repeated speech, missing guidance, focus loss and any pronunciation that changes meaning.

<a id="spanish"></a>

## Prueba con un lector de pantalla

La traducción está pendiente de revisión humana. Sigue también la [guía de revisión en español](reviews/es.md).

En Linux, [Orca anunció las cuatro frases previstas en español](#linux-automatic-announcements) al usar el teclado. En Windows, NVDA leyó los cinco elementos del navegador y las cuatro líneas de la CLI seleccionados en español. Aún falta comprobar los anuncios automáticos de Windows y escuchar la pronunciación.

1. Elige **Español** con el teclado. Comprueba que se anuncian el idioma, el dispositivo seleccionado y el resultado de cada comprobación.
2. Activa **Verificar**. Debes oír que se restauró la biblioteca y que el código de salida es 0. Escucha la ruta de ARMv7.
3. En **Límite**, escribe `70000` y luego `100001`. Pulsa Tab. Comprueba que se anuncia el intervalo permitido, se retira el resultado anterior y se desactiva la descarga de JSON. Recupera el último límite válido. Prueba `66395` y `66396` sin separadores.
4. En el reto, marca el primer dispositivo y escucha la pista. Selecciona ARMv7 en español y continúa. Comprueba que se leen las preguntas al cambiar de paso. Elige la respuesta que exige probar la reproducción en un dispositivo y completa el reto.
5. Anota el lector, la voz, el navegador, el sistema, la versión probada y cualquier omisión o repetición. Repite con una ampliación del 200 %.

<a id="arabic"></a>

<div dir="rtl" lang="ar">

## الاختبار باستخدام قارئ الشاشة

لا تزال الترجمة بانتظار المراجعة البشرية. راجع أيضًا [دليل مراجعة الترجمة العربية](reviews/ar.md).

على نظام Linux، [أعلن Orca العبارات العربية الأربع المتوقّعة](#linux-automatic-announcements) عند استخدام لوحة المفاتيح. على نظام Windows، قرأ NVDA عناصر المتصفّح الخمسة والأسطر الأربعة المختارة من مخرجات سطر الأوامر بالعربية. ما زال التحقّق من الإعلانات التلقائية في Windows وتقييم النطق بالاستماع مطلوبين.

1. اختر العربية باستخدام لوحة المفاتيح. تأكّد من أن قارئ الشاشة يعلن اللغة والجهاز المحدّد ونتيجة الفحص.
2. اختر **تحقّق**. استمع إلى نتيجة استعادة المكتبة ورمز الخروج ٠. تأكّد من وضوح مسار الملف الخاص بجهاز ARMv7.
3. في **حدّ الحجم**، أدخل `٧٠٠٠٠` ثم `١٠٠٠٠١` واضغط مفتاح Tab. تأكّد من سماع المجال المسموح به واختفاء النتيجة السابقة وتعطيل تنزيل JSON. استعد آخر حدّ صالح. جرّب `٦٦٣٩٥` ثم `٦٦٣٩٦` دون فواصل.
4. في التحدّي، اختر الجهاز الأول واستمع إلى التلميح. اختر جهاز ARMv7 الذي تظهر الإسبانية في ملف تعريفه وتابع. تأكّد من قراءة السؤال عند كل انتقال. اختر الإجابة التي تتطلب اختبار تشغيل الصوت على جهاز حقيقي، ثم أكمل التحدّي.
5. سجّل اسم قارئ الشاشة والصوت والمتصفّح والنظام والإصدار المختبَر وما لاحظته من نقص أو تكرار. أعد الاختبار عند مستوى تكبير ٢٠٠٪.

</div>

## Record a human result

Use one line per combination. Keep recordings, private paths and other application content out of public reports.

| Commit and date | OS, browser, reader and versions | Language and voice | Zoom and width | Steps passed, issues and corrections | Reviewer confirmation |
| --- | --- | --- | --- | --- | --- |
| Pending | Pending | English | Pending | Awaiting human walkthrough | Pending |
| Pending | Pending | Spanish | Pending | Awaiting human walkthrough | Pending |
| Pending | Pending | Arabic | Pending | Awaiting human walkthrough | Pending |
