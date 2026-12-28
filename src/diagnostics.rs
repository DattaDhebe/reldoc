//! Localize public context at the boundary. Never translate device selection inputs,
//! machine evidence or identifiers. Never expose lower-level I/O error chains.
use crate::messages::language;

pub fn diagnostic(locale: &str, detail: &str) -> String {
    let ar = match language(locale) {
        "es" => false,
        "ar" => true,
        _ => return detail.into(),
    };
    let say = |es: &'static str, arabic: &'static str| if ar { arabic } else { es };
    for (prefix, title) in [
        ("baseline: ", say("Referencia", "الإصدار المرجعي")),
        ("candidate: ", say("Candidata", "الإصدار المرشّح")),
    ] {
        if let Some(reason) = detail.strip_prefix(prefix) {
            return format!("{title} · {}", diagnostic(locale, reason));
        }
    }
    if let Some((abi, why)) = detail
        .strip_prefix("candidate supported ")
        .and_then(|s| s.split_once(". "))
    {
        return format!(
            "{} {abi}. {}",
            say(
                "La versión candidata admitía",
                "دعم الإصدار المرشّح المعمارية"
            ),
            diagnostic(locale, why)
        );
    }
    for (prefix, title) in [
        (
            "unresolved baseline delivery of ",
            say(
                "Entrega sin verificar en la referencia para el módulo",
                "لم يتأكد تسليم الوحدة في الإصدار المرجعي",
            ),
        ),
        (
            "unresolved delivery of ",
            say(
                "Entrega sin verificar para el módulo",
                "لم يتأكد تسليم الوحدة",
            ),
        ),
    ] {
        if let Some(module) = detail.strip_prefix(prefix) {
            return format!("{title} {module}");
        }
    }
    if let Some(field) = detail
        .strip_prefix("Check ")
        .and_then(|s| s.strip_suffix(" path, type, permissions and size under --root"))
    {
        return format!(
            "{} {field} {} --root.",
            say(
                "Revisa la ruta, el tipo, los permisos y el tamaño de",
                "راجع المسار والنوع والأذونات والحجم للمدخل"
            ),
            say("dentro de", "داخل")
        );
    }
    if let Some(field) = detail
        .strip_prefix("Invalid ")
        .and_then(|s| s.strip_suffix(" extension"))
    {
        return format!(
            "{} {field}.",
            say("Revisa la extensión de", "تحقّق من امتداد ملف")
        );
    }
    let message = match detail {
        "No matching native ABI" => say(
            "Ninguna ABI nativa compatible",
            "لا توجد معمارية ABI أصلية متوافقة",
        ),
        "No valid device JSON for this required profile. Check --devices and the exact filename stem" => {
            say(
                "Falta un JSON válido para el perfil obligatorio. Comprueba --devices y el nombre exacto antes de .json.",
                "لا يوجد ملف JSON صالح للجهاز المطلوب. راجع --devices وطابق الاسم قبل الامتداد .json تمامًا.",
            )
        }
        "A download budget needs two bundles, --devices and local bundletool" => say(
            "El límite de descarga requiere dos AAB, --devices y bundletool en local.",
            "يتطلب حد التنزيل ملفّي AAB والخيار --devices وأداة bundletool محليًا.",
        ),
        "Missing APK set validation"
        | "Missing device selection. Repeat the bundletool check"
        | "Incomplete or incompatible APK selection. Check the generated split set and profile" => {
            say(
                "No se pudo verificar la selección de APK. Revisa los APK divididos y el perfil y repite la prueba con bundletool.",
                "تعذّر التحقّق من اختيار ملفات APK. راجع الأجزاء وملف تعريف الجهاز وأعد الفحص باستخدام bundletool.",
            )
        }
        "Missing download estimate. Check bundletool get-size total"
        | "get-size total failed. Check the device specification and APK set" => say(
            "No hay estimación de descarga. Comprueba el perfil y los APK con bundletool get-size total.",
            "تعذّر تقدير حجم التنزيل. راجع ملف الجهاز وملفات APK باستخدام bundletool get-size total.",
        ),
        "Java unavailable. Set RELDOC_JAVA to the JDK 17 java executable"
        | "Cannot start bundletool. Check the JDK 17 java executable" => say(
            "No se pudo iniciar Java o bundletool. Indica el ejecutable de JDK 17 en RELDOC_JAVA.",
            "تعذّر تشغيل Java أو bundletool. حدّد مسار برنامج java من JDK 17 في RELDOC_JAVA.",
        ),
        "Set RELDOC_BUNDLETOOL to bundletool-all-1.18.3.jar"
        | "Cannot verify bundletool. Configure the official bundletool-all-1.18.3.jar"
        | "Use bundletool 1.18.3" => say(
            "Indica la ruta al archivo oficial bundletool-all-1.18.3.jar en RELDOC_BUNDLETOOL y ejecuta reldoc doctor --mode aab-device.",
            "حدّد مسار الملف الرسمي bundletool-all-1.18.3.jar في RELDOC_BUNDLETOOL ثم شغّل reldoc doctor --mode aab-device.",
        ),
        "Cannot stage bundle. Check temporary disk space and retry with unchanged inputs" => say(
            "Comprueba el espacio temporal y repite el análisis sin cambiar el AAB.",
            "تحقّق من المساحة المؤقتة وأعد التحليل من دون تعديل ملف AAB.",
        ),
        "build-apks failed. Validate the bundle, check tool limits and allow Java to read temporary files and run AAPT2" => {
            say(
                "Falló build-apks. Revisa el AAB y los límites. Permite que Java lea archivos temporales y ejecute AAPT2.",
                "فشل build-apks. راجع ملف AAB والحدود واسمح لبرنامج Java بقراءة الملفات المؤقتة وتشغيل AAPT2.",
            )
        }
        "Device selection stopped. Check JDK 17 and temporary storage and retry" => say(
            "Se interrumpió la selección. Revisa el JDK 17 y el espacio temporal y vuelve a intentarlo.",
            "توقّف اختيار ملفات APK. تحقّق من JDK 17 والمساحة المؤقتة ثم أعد المحاولة.",
        ),
        "extract-apks failed. Check device compatibility and the generated split set" => say(
            "Falló extract-apks. Revisa la compatibilidad del dispositivo y los APK generados.",
            "فشل extract-apks. تحقّق من توافق الجهاز وملفات APK الناتجة.",
        ),
        "Invalid APK set. Check generated paths, entry count and size limits" => say(
            "Conjunto de APK no válido. Revisa rutas, número de entradas y límites de tamaño.",
            "مجموعة APK غير صالحة. راجع المسارات وعدد الملفات وحدود الحجم.",
        ),
        "Unexpected public signing fixture digest. Reinstall RelDoc from a trusted source"
        | "Cannot stage the public RelDoc signing fixture" => say(
            "Reinstala RelDoc desde una fuente de confianza. No proporciones claves de firma.",
            "أعد تثبيت RelDoc من مصدر موثوق. لا تقدّم مفاتيح توقيع.",
        ),
        "Cannot create a private work directory"
        | "Cannot create private analysis directory"
        | "Cannot prepare analysis directory"
        | "Cannot prepare devices directory" => say(
            "Revisa el espacio y los permisos del directorio temporal.",
            "تحقّق من المساحة وأذونات الكتابة في المجلد المؤقت.",
        ),
        "Invalid device JSON. Supply supportedAbis, supportedLocales, screenDensity and sdkVersion (64 KiB maximum)"
        | "Invalid device values. Check ordered ABI and BCP 47 lists, SDK and density" => say(
            "JSON de dispositivo no válido. Revisa supportedAbis y supportedLocales en orden, screenDensity y sdkVersion (máximo 64 KiB).",
            "ملف JSON للجهاز غير صالح. راجع ترتيب supportedAbis وsupportedLocales وقيم screenDensity وsdkVersion. الحد الأقصى 64 KiB.",
        ),
        "Invalid or duplicate device profile name" | "Device filenames must be UTF-8" => say(
            "Usa nombres de perfil únicos en UTF-8.",
            "استخدم أسماء فريدة لملفات تعريف الأجهزة بترميز UTF-8.",
        ),
        "Cannot read device directory"
        | "Cannot read device profile"
        | "No JSON device profiles found" => say(
            "Indica con --devices un archivo JSON legible o una carpeta de perfiles.",
            "حدّد ملف JSON مقروءًا أو مجلد ملفات أجهزة باستخدام --devices.",
        ),
        "Use at most 64 device profiles"
        | "At most 64 device profiles are allowed"
        | "Device directory has over 1024 entries" => say(
            "Reduce el directorio a un máximo de 1024 entradas y 64 perfiles.",
            "قلّل محتويات المجلد إلى 1024 عنصرًا على الأكثر، منها 64 ملف تعريف كحد أقصى.",
        ),
        "Invalid policy JSON. See reldoc schema policy (1 MiB maximum)"
        | "Use policy schema_version 1 with at most 128 libraries" => say(
            "JSON de política no válido. Consulta reldoc schema policy. Usa schema_version 1, hasta 128 bibliotecas y 1 MiB.",
            "ملف JSON للسياسة غير صالح. راجع reldoc schema policy واستخدم schema_version 1 وبحدّ أقصى 128 مكتبة وحجم 1 MiB.",
        ),
        "Use at most 64 unique device filename stems in required_profiles (1–256 UTF-8 bytes each)" => {
            say(
                "Usa hasta 64 nombres únicos sin .json en required_profiles (1–256 bytes UTF-8).",
                "استخدم في required_profiles حتى 64 اسمًا فريدًا من دون .json، بحجم 1–256 بايت بترميز UTF-8 لكل اسم.",
            )
        }
        "Budget exceeds i64 range" => say(
            "Reduce max_download_growth_bytes al intervalo de i64.",
            "خفّض max_download_growth_bytes إلى نطاق i64.",
        ),
        "Conflicting Flutter preset. Remove the preset for per-ABI overrides" => say(
            "Desactiva flutter para personalizar las reglas por ABI.",
            "عطّل flutter لتخصيص القواعد لكل معمارية ABI.",
        ),
        "Overlapping library requirements" | "Invalid library name, module or ABI in policy" => {
            say(
                "Revisa los nombres, módulos y ABI de las bibliotecas. Elimina reglas superpuestas.",
                "راجع أسماء المكتبات والوحدات والمعماريات واحذف القواعد المتداخلة.",
            )
        }
        "Invalid ownership JSON. See reldoc schema ownership (1 MiB maximum)"
        | "Invalid ownership path, component or version"
        | "Use ownership schema_version 1 with at most 4096 mappings" => say(
            "Revisa el JSON de dependencias con reldoc schema ownership. Usa la versión 1, hasta 4096 asignaciones y 1 MiB.",
            "راجع ملف JSON للتبعيات باستخدام reldoc schema ownership. استخدم الإصدار 1 بحد أقصى 4096 سجلًا وحجم 1 MiB.",
        ),
        "Expected a 64-digit SHA-256" => say(
            "Usa 64 dígitos hexadecimales para SHA-256.",
            "استخدم 64 رقمًا سداسيًا عشريًا لبصمة SHA-256.",
        ),
        "Different application IDs. Supply builds of the same app" => say(
            "Los identificadores no coinciden. Elige versiones de la misma aplicación.",
            "معرّفات التطبيقات مختلفة. اختر إصدارات من التطبيق نفسه.",
        ),
        "Incomparable artifact kinds. Use only standalone APKs or only AABs" => say(
            "Usa solo APK independientes o solo AAB.",
            "استخدم ملفات APK مستقلة فقط أو ملفات AAB فقط.",
        ),
        "Inconsistent declared build variants. Use matching declarations"
        | "conflicting build variants" => say(
            "Selecciona versiones con la misma variante de compilación.",
            "اختر إصدارات من نوع البناء نفسه.",
        ),
        "expected a readable Android artifact file"
        | "expected a regular Android artifact file"
        | "cannot open Android artifact" => say(
            "No se puede abrir el archivo. Comprueba la ruta y los permisos del APK o AAB.",
            "تعذّر فتح الملف. تحقّق من مسار ملف APK أو AAB وأذونات القراءة.",
        ),
        "expected a standalone .apk or Android .aab"
        | "incomplete split APK input. Use a standalone APK or the original AAB" => say(
            "Usa un APK independiente o el AAB original. Un APK dividido no basta.",
            "استخدم ملف APK مستقلًا أو ملف AAB الأصلي. لا يكفي جزء APK منفرد.",
        ),
        "Analysis already running. Retry after it completes" => say(
            "Hay un análisis en curso. Vuelve a intentarlo al terminar.",
            "هناك تحليل قيد التنفيذ. أعد المحاولة عند اكتماله.",
        ),
        "Request cancelled" | "Analysis cancelled" => say("Análisis cancelado.", "أُلغي التحليل."),
        "Android analysis timed out. Try fewer profiles"
        | "Analysis timed out. Try fewer devices"
        | "Too many selected entries. Try fewer profiles"
        | "Too many architectures. Select specific devices" => say(
            "Se alcanzó el límite de análisis. Prueba con menos perfiles.",
            "بلغ التحليل الحد المسموح. أعد المحاولة بعدد أقل من الأجهزة.",
        ),
        "Expected a relative path under --root with no parent traversal"
        | "Use a device JSON file or directory under --root without links"
        | "Choose a readable directory for --root"
        | "Unexpected link or junction" => say(
            "Usa rutas relativas dentro de --root sin enlaces ni segmentos .. y revisa los permisos.",
            "استخدم مسارات نسبية داخل --root دون روابط أو مقاطع .. وراجع أذونات القراءة.",
        ),
        "Unknown RelDoc tool. Check tools/list"
        | "Check the argument names and types in tools/list. Supply baseline and candidate"
        | "Omit optional arguments instead of sending null" => say(
            "Consulta tools/list. Indica baseline y candidate y omite los argumentos nulos.",
            "راجع tools/list. حدّد baseline وcandidate واحذف الحقول الاختيارية ذات القيمة null.",
        ),
        "verify_fix requires fix" | "Use verify_fix or generate_release_report for fix" => say(
            "Usa fix con verify_fix o generate_release_report. verify_fix requiere fix.",
            "استخدم fix مع verify_fix أو generate_release_report. تتطلب verify_fix الحقل fix.",
        ),
        "Only generate_release_report takes format" => say(
            "Usa format solo con generate_release_report.",
            "استخدم format مع generate_release_report فقط.",
        ),
        "Record exceeds the page cap. Use generate_release_report" => say(
            "Registro demasiado grande. Usa generate_release_report.",
            "السجل كبير جدًا. استخدم generate_release_report.",
        ),
        "Invalid locale" => say(
            "Indica un código de idioma válido en locale.",
            "حدّد رمز لغة صالحًا في locale.",
        ),
        "Use an offset from next_offset"
        | "Use next_offset and allow at least four bytes per page"
        | "Offset exceeds the result length" => say(
            "Usa next_offset para continuar y al menos cuatro bytes por página de texto.",
            "تابع باستخدام next_offset وخصّص أربعة بايتات على الأقل لكل صفحة نصية.",
        ),
        "limit is outside the advertised range" | "Result too large. Use a smaller page" => say(
            "Ajusta limit al intervalo de tools/list.",
            "اضبط limit ضمن النطاق المحدّد في tools/list.",
        ),
        "Input changed during analysis" => say(
            "Repite la prueba sin modificar los archivos.",
            "أعد الفحص دون تعديل الملفات.",
        ),
        "Analysis worker failed" | "MCP initialization failed" | "MCP stdio transport failed" => {
            say(
                "No se pudo completar la solicitud. Reinicia el servidor MCP y revisa la conexión por stdio.",
                "تعذّر إكمال الطلب. أعد تشغيل خادم MCP وتحقّق من اتصال stdio.",
            )
        }
        "invalid archive size or archive exceeds 1 GiB" | "decompressed archive exceeds 2 GiB" => {
            say(
                "Comprueba el tamaño del archivo. El límite es 1 GiB comprimido y 2 GiB descomprimido.",
                "تحقّق من حجم الأرشيف. الحد الأقصى 1 GiB قبل فك الضغط و2 GiB بعده.",
            )
        }
        "invalid ABI or empty native library" | "native architecture limit exceeded" => say(
            "Revisa los directorios de ABI y comprueba que las bibliotecas nativas no estén vacías.",
            "راجع مجلدات ABI وتأكد من أن المكتبات الأصلية غير فارغة.",
        ),
        "invalid SDK level"
        | "duplicate uses-sdk"
        | "invalid version name"
        | "module application IDs do not match"
        | "invalid split module name" => say(
            "Revisa AndroidManifest.xml de cada módulo, su versión, identificador y nivel de SDK.",
            "راجع AndroidManifest.xml لكل وحدة وتحقّق من الإصدار والمعرّف ومستوى SDK.",
        ),
        _ if detail.starts_with("minSdk ") || detail.starts_with("get-size total: ") => detail,
        _ if detail.contains("ZIP")
            || detail.contains("archive")
            || detail.contains("variant")
            || detail.contains("manifest")
            || detail.contains("APK")
            || detail.contains("AAB")
            || detail.contains("XML") =>
        {
            say(
                "No se pudo validar el paquete. Comprueba que el APK o AAB esté completo, sin cifrar y dentro de los límites.",
                "تعذّر التحقّق من الحزمة. تأكّد من أن ملف APK أو AAB كامل وغير مشفّر وضمن حدود الحجم.",
            )
        }
        _ => return detail.into(),
    };
    message.into()
}
