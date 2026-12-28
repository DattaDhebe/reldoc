<div dir="rtl" lang="ar">

# فحص إصدارات Android وFlutter باستخدام RelDoc

**هذه ترجمة أولية. ما زالت تعليمات الإصدار والرسائل العربية بانتظار مراجعة شخص يجيد العربية.**

هل سيحصل كل جهاز تدعمه على المكتبات التي يحتاجها بعد التحديث؟ يقارن RelDoc إصدارًا مرجعيًا بإصدار مرشّح، ويعرض الجهاز المتأثر ومسار الملف المفقود. وعند توفير إصدار ثالث، يتحقّق من الإصلاح ويبحث عن مشكلات جديدة.

يمكنك استكشاف [العرض التفاعلي](https://dattadhebe.github.io/reldoc/?lang=ar) أو حلّ [تحدّي RelDoc](https://dattadhebe.github.io/reldoc/challenge/?lang=ar) من دون رفع ملفاتك. يستخدم المتصفّح أمثلة جاهزة. إذا لم تظهر العربية على الموقع بعد، فاتبع الخطوات المحلية أدناه.

## تثبيت النسخة التي تدعم العربية

اختر حزمة `0.4.0` أو أحدث، لأن الحزم القديمة مثل `0.3.1` لا تتضمن الواجهة العربية. الترجمة العربية بانتظار مراجعة بشرية.

1. نزّل ملف ZIP المناسب لنظامك وملف `SHA256SUMS` من [صفحة الإصدارات](https://github.com/DattaDhebe/reldoc/releases/latest). اختر Windows x64 أو Linux x64 أو macOS بمعالج Apple silicon.
2. احسب بصمة الملف باستخدام `Get-FileHash` في PowerShell أو `sha256sum` في Linux أو `shasum -a 256` في macOS. طابقها مع بصمة الملف نفسه في `SHA256SUMS` قبل فك الضغط.
3. فكّ الضغط في مجلد جديد. شغّل `.\reldoc.exe --version` في PowerShell أو `./reldoc --version` في Linux وmacOS من داخل المجلد الذي يحتوي على البرنامج، ثم أضف المجلد إلى `PATH`. لإزالة البرنامج، احذف المجلد بعد حفظ تقاريرك وأزِل مساره من `PATH`.

للبناء من المصدر، ثبّت [Rust باستخدام rustup](https://rustup.rs/) وأدوات البناء الخاصة بنظامك. نفّذ الأوامر التالية من المجلد الرئيسي للمستودع في PowerShell أو في طرفية متوافقة مع POSIX.

<div dir="ltr">

```sh
cargo install --locked --path .
reldoc --version
reldoc --locale ar --help
```

</div>

إذا ظهر رقم إصدار قديم، فتحقّق من ترتيب المجلدات في `PATH`. يوجد البرنامج عادةً في `~/.cargo/bin` أو `$HOME\.cargo\bin` على Windows. لإلغاء التثبيت استخدم `cargo uninstall reldoc`.

## أول فحص محلي

افتح الطرفية في مجلد عمل جديد. يمكنك اختيار اسم يجمع بين العربية واللاتينية مثل `RelDoc تجربة 2`. بعد التثبيت تعمل هذه التجربة دون اتصال بالإنترنت أو هاتف أو Java. ملفات APK هنا **محاكاة** لاختبار محتويات الحزمة.

نفّذ كل سطر على حدة. تنجح الأوامر الثلاثة الأولى. يتوقف أمر المقارنة `compare` عمدًا بالرمز `1`، فتابع إلى أمر التحقّق `verify` الذي يُفترض أن يعيد `0`.

<div dir="ltr">

```sh
reldoc init --out config --locale ar
reldoc doctor --mode apk --locale ar --format json
reldoc demo --out demo --locale ar
reldoc compare demo/good.apk demo/broken.apk --policy config/android.json --devices config/devices --locale ar --format json
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy config/android.json --devices config/devices --locale ar --format json
```

</div>

1. ينشئ `init` سياستين وأربعة ملفات تعريف للأجهزة. اختر مجلدًا جديدًا أو فارغًا حتى لا تُستبدل ملفاتك.
2. تأكّد من أن قيمة `ready` في نتيجة `doctor` هي `true`. يفحص الأمر جاهزية الأدوات فقط.
3. ينشئ `demo` ثلاث حزم. يُظهر تقرير المقارنة أن الجهاز `armv7-es` يفتقد المكتبة `lib/armeabi-v7a/libvoice.so`. معرّف المشكلة هو `NATIVE_MISSING`.
4. ابحث عن الحالة `resolved` في `verification.changes`. عاد الملف إلى الإصدار المصحّح. تبقى المشكلة الأصلية ظاهرة في `comparison`، وتظهر نتيجة مقارنة الإصدار المصحّح بالمرجع نفسه في `verification.comparison`.

## قراءة القرار بالعربية

استخدم الملفات نفسها لقراءة ملخّص المقارنة ثم ملخّص التحقّق. يعيد الأمر الأول `1` والثاني `0`.

<div dir="ltr">

```sh
reldoc compare demo/good.apk demo/broken.apk --policy config/android.json --devices config/devices --format summary --locale ar
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy config/android.json --devices config/devices --format summary --locale ar
```

</div>

يعرض الملخّص تفاصيل ثماني مشكلات على الأكثر، بدءًا بما يمنع الإصدار. في هذا المثال يدعم الإصدار المصحّح الأجهزة الأربعة، وحُلّت المشكلة الوحيدة. يعرض التقرير النصّي و[تقرير Markdown](../examples/output/verify-ar.md) ما يصل إلى 20 تغيّرًا في الحجم. استخدم `--format json` لقراءة القائمة الكاملة.

- **الرمز 0** يعني أن الفحوص المطلوبة اكتملت دون ما يمنع الإصدار.
- **الرمز 1** يعني أن الفحص أكّد مخالفة تمنع الإصدار. لجعل التحذيرات مانعة أيضًا، استخدم `--deny-warnings`.
- **الرمز 2** يعني أن المدخلات غير صالحة أو أن الأدلة ناقصة. له الأولوية حتى لو تأكّدت مشكلة أخرى. راجع رسائل الخطأ واحتفظ بالنتائج المؤكدة عند إعادة الفحص.

وجود المكتبة لا يضمن نجاح تحميلها عند التشغيل. ثبّت الإصدار الحقيقي على جهاز مماثل واختبر بدء التطبيق وتشغيل الصوت وإيقافه مؤقتًا واستئنافه.

## لغة العرض وتفضيلات الجهاز

يحدّد `--locale ar` لغة الرسائل. تُستخدم العربية أيضًا مع `ar-EG`، والإسبانية مع `es-MX`. تظهر الإنجليزية عند غياب الترجمة أو اختيار لغة غير مدعومة.

يحدّد **ملف تعريف الجهاز** ترتيب المعماريات في `supportedAbis` وترتيب اللغات في `supportedLocales`. تغيير لغة التقرير يحافظ على هذا الترتيب وعلى أسماء ملفات APK المختارة. لهذا يبقى اسم الجهاز المتأثر `armv7-es` حتى في التقرير العربي. تبقى معرّفات القواعد ومسارات الملفات وقيم الأحجام بالبايت ورموز الخروج ثابتة في JSON.

## استخدام إصداراتك

راجع [سياسة الفحص](policy.md) و[أمثلة الأجهزة](../examples/devices) قبل اعتمادها. استبدل `libvoice.so` في `config/android.json` بأسماء المكتبات التي يتطلبها تطبيقك. لإصدارات Flutter المعدّة للنشر، يفحص `config/flutter.json` المكتبتين `libflutter.so` و`libapp.so`.

اكتب في `required_profiles` أسماء ملفات الأجهزة الإلزامية كما هي، مع مراعاة حالة الأحرف وحذف الامتداد `.json` فقط. استخدم المرجع والسياسة وملفات الأجهزة نفسها عند التحقّق من الإصلاح.

- إذا فقد جهاز دعمًا سابقًا، يظهر `SUPPORT_LOST`. إسقاط دعم الجهاز لا يثبت أن المكتبة عادت.
- إذا كان الجهاز إلزاميًا ولم يدعمه أي من الإصدارين، يظهر `PROFILE_UNSUPPORTED`.
- إذا تعذّرت قراءة ملف الجهاز الإلزامي أو غاب دليل التسليم، يظهر `EVIDENCE_MISSING`. راجع الاسم والأذونات والخيار `--devices`.

### فحص حزمة AAB لكل جهاز

اتبع [دليل Android](android.md) لإعداد JDK 17 وملف `bundletool-all-1.18.3.jar` والتحقّق من بصمته وبناء حزم المثال. من المجلد الرئيسي للمستودع، افحص الإعداد أولًا. إذا نجح، قارن الحزمتين ثم تحقّق من الإصلاح.

<div dir="ltr">

```sh
reldoc doctor --mode aab-device --locale ar
reldoc compare target/android/good.aab target/android/broken.aab --devices examples/devices --policy examples/android/policy.json --locale ar --format summary
reldoc verify target/android/good.aab target/android/broken.aab target/android/fixed.aab --devices examples/devices --policy examples/android/policy.json --locale ar --format summary
```

</div>

من دون `--devices` يقتصر فحص AAB على الأرشيف. عند تحديد الأجهزة، يختار bundletool ملفات APK محليًا ويقدّر حجم التنزيل لكل جهاز. قد يختلف الحجم الفعلي في المتجر.

لحساب الزيادة، يطرح RelDoc أقصى حجم تنزيل مقدّر للإصدار المرجعي من أقصى حجم مقدّر للإصدار المرشّح. ينجح فحص الحجم إذا كان الفرق بالبايت أقل من قيمة `max_download_growth_bytes` أو مساويًا لها.

## مشاركة القرار في CI وعبر MCP

في [مثال GitHub Actions](../examples/ci/README.md)، اضبط `RELDOC_LOCALE=ar` لقراءة الملخّص بالعربية. احفظ رمز الخروج الأصلي وأوقف النشر عند `1` أو `2`. راجع أسماء الأجهزة والملفات قبل مشاركة التقرير.

لإعادة التحقّق من مثال APK باستخدام إحدى [أدوات MCP الثماني](mcp.md)، اجعل العميل يشغّل `reldoc mcp --root .` من مجلد التجربة المخصّص الذي يحتوي على `config` و`demo` فقط. مرّر القيم التالية إلى `verify_fix`.

<div dir="ltr">

```json
{
  "baseline": "demo/good.apk",
  "candidate": "demo/broken.apk",
  "fix": "demo/fixed.apk",
  "policy": "config/android.json",
  "devices": "config/devices",
  "locale": "ar"
}
```

</div>

للمقارنة وحدها، احذف الحقل `fix` واستدعِ `compare_builds`. يقرأ الخادم مدخلات المشروع دون تعديلها. قد يشارك العميل المتصل أسماء الملفات وبيانات التطبيق والنتائج مع مزوّد خدمة الذكاء الاصطناعي.

## إذا تعذّر إكمال الفحص

- **فشل إنشاء المثال.** اختر مجلدًا جديدًا أو فارغًا يسمح بالكتابة. احتفظ بنسخة من أي إعدادات عدّلتها.
- **تعذّرت قراءة JSON.** احفظ الملف بترميز UTF-8 وطابق أسماء الحقول وأنواع القيم مع [المخططات](../schemas/v1).
- **تعذّرت المقارنة.** افحص كل ملف باستخدام `reldoc inspect demo/good.apk --locale ar` مع تغيير المسار. طابق معرّف التطبيق ونوع الحزمة ونوع البناء. استخدم ملف APK مستقلًا أو حزمة AAB الأصلية.
- **تغيّرت المعمارية بعد الإصلاح.** راجع المسار الأصلي وحالة `unverified`. أعد التحقّق بملف الجهاز نفسه وإصدار يختار المعمارية الأصلية.
- **فشل فحص AAB.** راجع مسارَي `RELDOC_JAVA` و`RELDOC_BUNDLETOOL` والمساحة المتاحة وأذونات المجلد المؤقت، ثم أعد تشغيل `doctor`. لا تقدّم مفاتيح توقيع تطبيقك.

[دليل استكشاف المشكلات](troubleshooting.md) · [الدليل الرئيسي](../README.md) · [الدليل بالإسبانية](es.md)

</div>
