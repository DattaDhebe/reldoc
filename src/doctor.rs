//! Offline setup checks. These results say nothing about a particular app.
use crate::{
    delivery::{Probe, Tools, probe_setup},
    messages,
};
use schemars::JsonSchema;
use serde::Serialize;
use std::{fmt::Write, path::Path};

#[derive(Debug, Serialize, JsonSchema)]
pub struct Diagnostic {
    #[schemars(range(min = 1, max = 1))]
    pub schema_version: u32,
    #[schemars(extend("enum" = ["apk", "aab-device"]))]
    pub mode: &'static str,
    #[schemars(extend("enum" = ["en", "es", "ar"]))]
    pub locale: &'static str,
    pub ready: bool,
    #[schemars(extend("enum" = [0, 2]))]
    pub exit_code: u8,
    #[schemars(length(min = 1))]
    pub checks: Vec<Check>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Check {
    pub id: &'static str,
    pub status: Status,
    pub message: &'static str,
    pub next_step: &'static str,
}

#[derive(Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Ok,
    Error,
    Skipped,
}

pub fn check(
    tools: &Tools,
    device_mode: bool,
    temp_dir: Option<&Path>,
    locale: &str,
) -> Diagnostic {
    let locale = messages::language(locale);
    let tr =
        |en: &'static str, es: &'static str, ar: &'static str| messages::tr(locale, en, es, ar);
    let checks = if device_mode {
        let setup = probe_setup(tools, temp_dir);
        let row = |id, probe, success, failure, remedy| {
            let (status, message, next_step) = match probe {
                Probe::Ok => (
                    Status::Ok,
                    success,
                    tr(
                        "No action needed.",
                        "No se requiere ninguna acción.",
                        "لا يلزم اتخاذ أي إجراء.",
                    ),
                ),
                Probe::Error | Probe::Missing => (Status::Error, failure, remedy),
                Probe::Skipped => (
                    Status::Skipped,
                    match id {
                        "BUNDLETOOL_VERSION" => tr(
                            "Requires JAVA and BUNDLETOOL_JAR.",
                            "Requiere JAVA y BUNDLETOOL_JAR.",
                            "يتطلب هذا الفحص نجاح JAVA وBUNDLETOOL_JAR.",
                        ),
                        "AAPT2" => tr(
                            "Requires BUNDLETOOL_JAR.",
                            "Requiere BUNDLETOOL_JAR.",
                            "يتطلب هذا الفحص نجاح BUNDLETOOL_JAR.",
                        ),
                        _ => tr(
                            "Requires TEMP_DIR.",
                            "Requiere TEMP_DIR.",
                            "يتطلب هذا الفحص نجاح TEMP_DIR.",
                        ),
                    },
                    tr(
                        "Fix the listed errors and rerun doctor.",
                        "Corrige los errores indicados y vuelve a ejecutar doctor.",
                        "صحّح الأخطاء المذكورة ثم أعد تشغيل doctor.",
                    ),
                ),
            };
            Check {
                id,
                status,
                message,
                next_step,
            }
        };
        vec![
            row(
                "TEMP_DIR",
                setup.temp_dir,
                tr(
                    "Created and removed private temporary files.",
                    "Se crearon y eliminaron archivos temporales privados.",
                    "أُنشئت الملفات المؤقتة الخاصة وحُذفت بنجاح.",
                ),
                tr(
                    "Cannot create or clean up temporary files.",
                    "No se pueden crear o eliminar archivos temporales.",
                    "تعذّر إنشاء الملفات المؤقتة أو حذفها.",
                ),
                tr(
                    "Choose a writable system temp directory with free space. Test it with --temp-dir.",
                    "Elige una carpeta temporal del sistema con espacio y permiso de escritura. Pruébala con --temp-dir.",
                    "اختر مجلدًا مؤقتًا للنظام يتوفر فيه حيز كافٍ وإذن بالكتابة. اختبره باستخدام --temp-dir.",
                ),
            ),
            row(
                "JAVA",
                setup.java,
                tr(
                    "Java 17 is available.",
                    "Java 17 está disponible.",
                    "Java 17 متاح.",
                ),
                if setup.java == Probe::Missing {
                    tr(
                        "Java was not found.",
                        "No se encontró Java.",
                        "تعذّر العثور على Java.",
                    )
                } else {
                    tr(
                        "Java failed to start or did not report version 17.",
                        "Java no se inició o no indicó la versión 17.",
                        "تعذّر تشغيل Java أو كان الإصدار مختلفًا عن 17.",
                    )
                },
                tr(
                    "Set RELDOC_JAVA or --java to the trusted java executable from a 64-bit JDK 17.",
                    "Indica en RELDOC_JAVA o --java el ejecutable java de un JDK 17 de 64 bits de confianza.",
                    "حدّد مسار برنامج java الموثوق من JDK 17 بنظام 64 بت باستخدام RELDOC_JAVA أو --java.",
                ),
            ),
            row(
                "BUNDLETOOL_JAR",
                setup.jar,
                tr(
                    "The bundletool JAR matches the pinned SHA-256.",
                    "El SHA-256 del JAR de bundletool coincide con el esperado.",
                    "تطابق ملف JAR الخاص بأداة bundletool مع بصمة SHA-256 المحددة.",
                ),
                if setup.jar == Probe::Missing {
                    tr(
                        "The bundletool JAR was not found.",
                        "No se encontró el JAR de bundletool.",
                        "تعذّر العثور على ملف JAR الخاص بأداة bundletool.",
                    )
                } else {
                    tr(
                        "Cannot stage the JAR or confirm its SHA-256.",
                        "No se pudo copiar el JAR temporalmente o confirmar su SHA-256.",
                        "تعذّر نسخ ملف JAR مؤقتًا أو التأكد من بصمة SHA-256.",
                    )
                },
                tr(
                    "Point RELDOC_BUNDLETOOL or --bundletool to the official bundletool-all-1.18.3.jar.",
                    "Indica en RELDOC_BUNDLETOOL o --bundletool la ruta del archivo oficial bundletool-all-1.18.3.jar.",
                    "حدّد مسار الملف الرسمي bundletool-all-1.18.3.jar باستخدام RELDOC_BUNDLETOOL أو --bundletool.",
                ),
            ),
            row(
                "BUNDLETOOL_VERSION",
                setup.version,
                tr(
                    "bundletool reports version 1.18.3.",
                    "bundletool indica la versión 1.18.3.",
                    "إصدار bundletool هو 1.18.3.",
                ),
                tr(
                    "bundletool failed to run or reported an unexpected version.",
                    "No se pudo ejecutar bundletool o indicó una versión inesperada.",
                    "تعذّر تشغيل bundletool أو أن الإصدار غير متوقع.",
                ),
                tr(
                    "Allow Java to read the staged JAR and run bundletool 1.18.3.",
                    "Permite que Java lea el JAR temporal y ejecute bundletool 1.18.3.",
                    "اسمح لبرنامج Java بقراءة ملف JAR المؤقت وتشغيل bundletool 1.18.3.",
                ),
            ),
            row(
                "AAPT2",
                setup.aapt2,
                tr(
                    "AAPT2 ran in the temporary directory.",
                    "AAPT2 se ejecutó en la carpeta temporal.",
                    "عملت أداة AAPT2 في المجلد المؤقت.",
                ),
                tr(
                    "Cannot run the bundled AAPT2.",
                    "No se pudo ejecutar el AAPT2 incluido.",
                    "تعذّر تشغيل أداة AAPT2 المضمّنة.",
                ),
                tr(
                    "Check host compatibility and allow AAPT2 execution on the temporary volume.",
                    "Comprueba la compatibilidad del sistema y permite ejecutar AAPT2 en el volumen temporal.",
                    "تحقّق من توافق النظام واسمح بتشغيل AAPT2 من المجلد المؤقت.",
                ),
            ),
            row(
                "SIGNING_FIXTURE",
                setup.fixture,
                tr(
                    "The embedded public test fixture matches its SHA-256.",
                    "El SHA-256 del archivo público de prueba integrado coincide con el esperado.",
                    "تطابق ملف الاختبار العام المضمّن مع بصمة SHA-256.",
                ),
                tr(
                    "Unexpected public test fixture digest.",
                    "La huella del archivo público de prueba es incorrecta.",
                    "بصمة ملف الاختبار العام غير متوقعة.",
                ),
                tr(
                    "Reinstall RelDoc from a trusted source. Never supply a signing key.",
                    "Vuelve a instalar RelDoc desde una fuente de confianza. Nunca proporciones una clave de firma.",
                    "أعد تثبيت RelDoc من مصدر موثوق. لا تقدّم مفتاح توقيع أبدًا.",
                ),
            ),
        ]
    } else {
        vec![Check {
            id: "APK_READER",
            status: Status::Ok,
            message: tr(
                "The built-in standalone APK reader needs no Java or bundletool.",
                "El lector integrado de APK independientes funciona sin Java ni bundletool.",
                "يقرأ RelDoc ملفات APK المستقلة من دون Java أو bundletool.",
            ),
            next_step: tr(
                "Run reldoc compare with two standalone APKs.",
                "Ejecuta reldoc compare con dos APK independientes.",
                "شغّل reldoc compare مع ملفّي APK مستقلّين.",
            ),
        }]
    };
    let ready = checks.iter().all(|c| c.status == Status::Ok);
    Diagnostic {
        schema_version: 1,
        mode: if device_mode { "aab-device" } else { "apk" },
        locale,
        ready,
        exit_code: if ready { 0 } else { 2 },
        checks,
    }
}

impl Diagnostic {
    pub fn text(&self) -> String {
        let heading = if self.ready {
            messages::tr(
                self.locale,
                "Setup ready. No build was analyzed.",
                "Configuración lista. No se analizó ninguna compilación.",
                "الإعداد جاهز. لم يُحلّل أي إصدار.",
            )
        } else {
            messages::tr(
                self.locale,
                "Setup incomplete. No build was analyzed.",
                "Configuración incompleta. No se analizó ninguna compilación.",
                "الإعداد غير مكتمل. لم يُحلّل أي إصدار.",
            )
        };
        let mut output = format!("{} · {heading}\n", self.mode);
        for check in &self.checks {
            let status = match check.status {
                Status::Ok => messages::tr(self.locale, "OK", "OK", "نجاح"),
                Status::Error => messages::tr(self.locale, "ERROR", "ERROR", "خطأ"),
                Status::Skipped => messages::tr(self.locale, "SKIPPED", "OMITIDO", "تم التخطي"),
            };
            writeln!(
                output,
                "[{status}] {}  {}",
                check.id,
                crate::inline_prose(self.locale, check.message)
            )
            .unwrap();
            if check.status == Status::Error || check.id == "APK_READER" {
                writeln!(
                    output,
                    "  {}",
                    crate::inline_prose(self.locale, check.next_step)
                )
                .unwrap();
            }
        }
        if let Some(skipped) = self
            .checks
            .iter()
            .find(|check| check.status == Status::Skipped)
        {
            writeln!(
                output,
                "{}",
                crate::inline_prose(self.locale, skipped.next_step)
            )
            .unwrap();
        }
        output
    }
}
