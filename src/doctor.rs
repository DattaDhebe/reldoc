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
    #[schemars(extend("enum" = ["en", "es"]))]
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
    let tr = |en: &'static str, es: &'static str| if locale == "es" { es } else { en };
    let checks = if device_mode {
        let setup = probe_setup(tools, temp_dir);
        let row = |id, probe, success, failure, remedy| {
            let (status, message, next_step) = match probe {
                Probe::Ok => (
                    Status::Ok,
                    success,
                    tr("No action needed.", "No se requiere ninguna acción."),
                ),
                Probe::Error | Probe::Missing => (Status::Error, failure, remedy),
                Probe::Skipped => (
                    Status::Skipped,
                    match id {
                        "BUNDLETOOL_VERSION" => tr(
                            "Requires JAVA and BUNDLETOOL_JAR.",
                            "Requiere JAVA y BUNDLETOOL_JAR.",
                        ),
                        "AAPT2" => tr("Requires BUNDLETOOL_JAR.", "Requiere BUNDLETOOL_JAR."),
                        _ => tr("Requires TEMP_DIR.", "Requiere TEMP_DIR."),
                    },
                    tr(
                        "Fix the listed errors and rerun doctor.",
                        "Corrige los errores indicados y vuelve a ejecutar doctor.",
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
                ),
                tr(
                    "Cannot create or clean up temporary files.",
                    "No se pueden crear o eliminar archivos temporales.",
                ),
                tr(
                    "Choose a writable system temp directory with free space. Test it with --temp-dir.",
                    "Elige una carpeta temporal del sistema con espacio y permiso de escritura. Pruébala con --temp-dir.",
                ),
            ),
            row(
                "JAVA",
                setup.java,
                tr("Java 17 is available.", "Java 17 está disponible."),
                if setup.java == Probe::Missing {
                    tr("Java was not found.", "No se encontró Java.")
                } else {
                    tr(
                        "Java failed to start or did not report version 17.",
                        "Java no se inició o no indicó la versión 17.",
                    )
                },
                tr(
                    "Set RELDOC_JAVA or --java to the trusted java executable from a 64-bit JDK 17.",
                    "Indica en RELDOC_JAVA o --java el ejecutable java de un JDK 17 de 64 bits de confianza.",
                ),
            ),
            row(
                "BUNDLETOOL_JAR",
                setup.jar,
                tr(
                    "The bundletool JAR matches the pinned SHA-256.",
                    "El SHA-256 del JAR de bundletool coincide con el esperado.",
                ),
                if setup.jar == Probe::Missing {
                    tr(
                        "The bundletool JAR was not found.",
                        "No se encontró el JAR de bundletool.",
                    )
                } else {
                    tr(
                        "Cannot stage the JAR or confirm its SHA-256.",
                        "No se pudo copiar el JAR temporalmente o confirmar su SHA-256.",
                    )
                },
                tr(
                    "Point RELDOC_BUNDLETOOL or --bundletool to the official bundletool-all-1.18.3.jar.",
                    "Indica en RELDOC_BUNDLETOOL o --bundletool la ruta del archivo oficial bundletool-all-1.18.3.jar.",
                ),
            ),
            row(
                "BUNDLETOOL_VERSION",
                setup.version,
                tr(
                    "bundletool reports version 1.18.3.",
                    "bundletool indica la versión 1.18.3.",
                ),
                tr(
                    "bundletool failed to run or reported an unexpected version.",
                    "No se pudo ejecutar bundletool o indicó una versión inesperada.",
                ),
                tr(
                    "Allow Java to read the staged JAR and run bundletool 1.18.3.",
                    "Permite que Java lea el JAR temporal y ejecute bundletool 1.18.3.",
                ),
            ),
            row(
                "AAPT2",
                setup.aapt2,
                tr(
                    "AAPT2 ran in the temporary directory.",
                    "AAPT2 se ejecutó en la carpeta temporal.",
                ),
                tr(
                    "Cannot run the bundled AAPT2.",
                    "No se pudo ejecutar el AAPT2 incluido.",
                ),
                tr(
                    "Check host compatibility and allow AAPT2 execution on the temporary volume.",
                    "Comprueba la compatibilidad del sistema y permite ejecutar AAPT2 en el volumen temporal.",
                ),
            ),
            row(
                "SIGNING_FIXTURE",
                setup.fixture,
                tr(
                    "The embedded public test fixture matches its SHA-256.",
                    "El SHA-256 del archivo público de prueba integrado coincide con el esperado.",
                ),
                tr(
                    "Unexpected public test fixture digest.",
                    "La huella del archivo público de prueba es incorrecta.",
                ),
                tr(
                    "Reinstall RelDoc from a trusted source. Never supply a signing key.",
                    "Vuelve a instalar RelDoc desde una fuente de confianza. Nunca proporciones una clave de firma.",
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
            ),
            next_step: tr(
                "Run reldoc compare with two standalone APKs.",
                "Ejecuta reldoc compare con dos APK independientes.",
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
        let es = self.locale == "es";
        let heading = match (es, self.ready) {
            (false, true) => "Setup ready. No build was analyzed.",
            (false, false) => "Setup incomplete. No build was analyzed.",
            (true, true) => "Configuración lista. No se analizó ninguna compilación.",
            (true, false) => "Configuración incompleta. No se analizó ninguna compilación.",
        };
        let mut output = format!("{} · {heading}\n", self.mode);
        for check in &self.checks {
            let status = match check.status {
                Status::Ok => "OK",
                Status::Error => "ERROR",
                Status::Skipped if es => "OMITIDO",
                Status::Skipped => "SKIPPED",
            };
            writeln!(output, "[{status}] {}  {}", check.id, check.message).unwrap();
            if check.status == Status::Error || check.id == "APK_READER" {
                writeln!(output, "  {}", check.next_step).unwrap();
            }
        }
        if let Some(skipped) = self
            .checks
            .iter()
            .find(|check| check.status == Status::Skipped)
        {
            writeln!(output, "{}", skipped.next_step).unwrap();
        }
        output
    }
}
