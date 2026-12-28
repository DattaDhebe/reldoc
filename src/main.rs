use anyhow::{Context, Result};
use clap::{
    Args, CommandFactory, Parser, Subcommand, ValueEnum,
    error::{ContextKind, ErrorKind},
};
use reldoc::{self as rd, Request, delivery::Tools};
use std::{path::PathBuf, process::ExitCode, sync::atomic::AtomicBool};

#[derive(Parser)]
#[command(version,about,disable_help_subcommand=true,color=clap::ColorChoice::Never)]
struct Cli {
    /// Display language (en, es-MX, ar-EG). Unrecognized languages use English.
    #[arg(long, global = true, default_value = "en")]
    locale: String,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Write Android and Flutter example policies and device profiles to an empty directory.
    Init {
        #[arg(long)]
        out: PathBuf,
    },
    /// Check local prerequisites without inspecting an app or issuing a release verdict.
    Doctor {
        #[arg(long, value_enum)]
        mode: Mode,
        /// Check temporary storage in this directory (AAB device mode only).
        #[arg(long)]
        temp_dir: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "text")]
        format: DiagnosticFormat,
        #[command(flatten)]
        tools: Config,
    },
    /// Generate simulated, deterministic APK fixtures in a new or empty directory.
    Demo {
        #[arg(long)]
        out: PathBuf,
    },
    /// Read manifest identity and archive metadata.
    Inspect {
        file: PathBuf,
        #[arg(long, value_enum, default_value = "text")]
        format: InspectFormat,
    },
    /// Compare a known-good baseline with a candidate.
    Compare(Compare),
    /// Repeat the comparison on a rebuilt fix and check for new blockers.
    Verify {
        #[command(flatten)]
        compare: Compare,
        fix: PathBuf,
    },
    /// Serve the eight read-only tools on standard input and output.
    Mcp {
        #[arg(long)]
        root: PathBuf,
        #[command(flatten)]
        tools: Config,
    },
    /// Emit JSON Schema or the MCP list of tools with input/output schemas.
    Schema {
        #[arg(value_enum)]
        name: Schema,
    },
}
#[derive(Args)]
struct Config {
    /// Local bundletool 1.18.3 jar.
    #[arg(long, env = "RELDOC_BUNDLETOOL", hide_env_values = true)]
    bundletool: Option<PathBuf>,
    /// Trusted local Java 17 executable.
    #[arg(long, env = "RELDOC_JAVA", hide_env_values = true)]
    java: Option<PathBuf>,
}
impl From<Config> for Tools {
    fn from(c: Config) -> Self {
        Self {
            java: c.java,
            bundletool: c.bundletool,
        }
    }
}
#[derive(Clone, Copy, ValueEnum)]
enum Mode {
    Apk,
    AabDevice,
}
#[derive(Clone, Copy, ValueEnum)]
enum DiagnosticFormat {
    Text,
    Json,
}
#[derive(Clone, Copy, ValueEnum)]
enum InspectFormat {
    Text,
    Json,
    Markdown,
}
#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
    Markdown,
    /// Brief decision, current coverage and up to eight prioritized findings.
    Summary,
}
#[derive(Clone, Copy, ValueEnum)]
enum Schema {
    Doctor,
    Policy,
    Device,
    Report,
    Ownership,
    Inspect,
    Mcp,
}
#[derive(Args)]
struct Compare {
    baseline: PathBuf,
    candidate: PathBuf,
    #[arg(long)]
    policy: Option<PathBuf>,
    /// One JSON device spec or directory of specs.
    #[arg(long)]
    devices: Option<PathBuf>,
    /// Map packaged files to the components that provided them.
    #[arg(long)]
    ownership: Option<PathBuf>,
    /// Require Flutter release libraries in base.
    #[arg(long)]
    flutter: bool,
    #[arg(long)]
    deny_warnings: bool,
    #[arg(long, value_enum, default_value = "text")]
    format: Format,
    #[command(flatten)]
    tools: Config,
}
impl Compare {
    fn run(self, fix: Option<PathBuf>, locale: String) -> Result<u8> {
        let req = Request {
            baseline: self.baseline,
            candidate: self.candidate,
            fix,
            policy: self.policy,
            devices: self.devices,
            ownership: self.ownership,
            flutter: self.flutter,
            deny_warnings: self.deny_warnings,
            locale,
        };
        let report = rd::analyze(&req, &self.tools.into(), &AtomicBool::new(false))?;
        match self.format {
            Format::Text => print!("{}", rd::text(&report)),
            Format::Summary => print!("{}", rd::summary(&report)),
            Format::Markdown => print!("{}", rd::markdown(&report)),
            Format::Json => println!("{}", serde_json::to_string_pretty(&report)?),
        }
        Ok(report.exit_code)
    }
}
fn run(Cli { command, locale }: Cli) -> Result<u8> {
    match command {
        Command::Init { out } => println!("{}", rd::init::create(&out, &locale)?),
        Command::Doctor {
            mode,
            temp_dir,
            format,
            tools,
        } => {
            let diagnostic = rd::doctor::check(
                &tools.into(),
                matches!(mode, Mode::AabDevice),
                temp_dir.as_deref(),
                &locale,
            );
            match format {
                DiagnosticFormat::Text => print!("{}", diagnostic.text()),
                DiagnosticFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&diagnostic)?)
                }
            }
            return Ok(diagnostic.exit_code);
        }
        Command::Demo { out } => {
            rd::demo::create(&out).context(rd::tr(&locale,
                "Cannot create demo. Choose a new or empty writable directory",
                "No se pudo crear la demostración. Elige una carpeta nueva o vacía con permiso de escritura.",
                "تعذّر إنشاء المثال. اختر مجلدًا جديدًا أو فارغًا يسمح بالكتابة."
            ))?;
            println!(
                "{}",
                rd::tr(
                    &locale,
                    "Simulated APKs created. Compare good.apk with broken.apk, then verify fixed.apk using policy.json.",
                    "Se crearon APK simulados. Compara good.apk con broken.apk y verifica fixed.apk con policy.json.",
                    "أُنشئت ملفات APK للمحاكاة. قارن good.apk مع broken.apk ثم تحقّق من الإصلاح في fixed.apk باستخدام policy.json."
                )
            );
        }
        Command::Inspect { file, format } => {
            let identity = rd::archive::read(&file)?.identity;
            match format {
                InspectFormat::Json => println!(
                    "{}",
                    serde_json::to_string_pretty(&rd::Inspection {
                        schema_version: 1,
                        identity
                    })?
                ),
                _ => print!(
                    "{}",
                    rd::inspect_localized(
                        &identity,
                        matches!(format, InspectFormat::Markdown),
                        &locale
                    )
                ),
            }
        }
        Command::Compare(c) => return c.run(None, locale),
        Command::Verify { compare, fix } => return compare.run(Some(fix), locale),
        Command::Mcp { root, tools } => rd::mcp::run(&root, tools.into())?,
        Command::Schema { name } => {
            use schemars::schema_for;
            let schema = match name {
                Schema::Doctor => serde_json::to_value(schema_for!(rd::doctor::Diagnostic))?,
                Schema::Policy => serde_json::to_value(schema_for!(rd::Policy))?,
                Schema::Device => serde_json::to_value(schema_for!(rd::Device))?,
                Schema::Report => serde_json::to_value(schema_for!(rd::Report))?,
                Schema::Ownership => serde_json::to_value(schema_for!(rd::Ownership))?,
                Schema::Inspect => serde_json::to_value(schema_for!(rd::Inspection))?,
                Schema::Mcp => rd::mcp::schemas(),
            };
            println!("{}", serde_json::to_string_pretty(&schema)?);
        }
    }
    Ok(0)
}

// Clap can stop at --help before reaching --locale. Read only the requested
// language here. Successful analyses always use the parsed arguments.
fn help_locale() -> &'static str {
    let mut next = false;
    for arg in std::env::args_os().skip(1) {
        let Some(arg) = arg.to_str() else { continue };
        if arg == "--" {
            break;
        }
        if next {
            return rd::language(arg);
        }
        if let Some(tag) = arg.strip_prefix("--locale=") {
            return rd::language(tag);
        }
        next = arg == "--locale";
    }
    "en"
}

fn localized_help(locale: &str) -> String {
    let words = |es: &'static str, ar: &'static str| rd::tr(locale, "", es, ar);
    let mut out = format!(
        "RelDoc · {}\n\n",
        words(
            "Comprueba versiones de Android y Flutter sin subir tus archivos.",
            "افحص إصدارات Android وFlutter محليًا دون رفع الملفات."
        )
    );
    for command in Cli::command().get_subcommands() {
        let (args, about) = match command.get_name() {
            "init" => (
                "--out DIR",
                words(
                    "Crea políticas y perfiles de ejemplo en una carpeta vacía.",
                    "أنشئ أمثلة للسياسات وملفات الأجهزة في مجلد فارغ.",
                ),
            ),
            "doctor" => (
                "--mode apk|aab-device [--temp-dir DIR] [--format text|json]",
                words(
                    "Revisa los requisitos sin analizar una aplicación.",
                    "تحقّق من المتطلبات من دون تحليل تطبيق.",
                ),
            ),
            "demo" => (
                "--out DIR",
                words(
                    "Crea APK simulados en una carpeta vacía.",
                    "أنشئ ملفات APK للمحاكاة في مجلد فارغ.",
                ),
            ),
            "inspect" => (
                "FILE [--format text|json|markdown]",
                words(
                    "Consulta los datos del APK o AAB.",
                    "اعرض بيانات ملف APK أو AAB.",
                ),
            ),
            "compare" => (
                "BASELINE CANDIDATE",
                words(
                    "Compara la versión candidata con la referencia.",
                    "قارن الإصدار المرشّح بالإصدار المرجعي.",
                ),
            ),
            "verify" => (
                "BASELINE CANDIDATE FIX",
                words(
                    "Comprueba la corrección y los problemas nuevos.",
                    "تحقّق من الإصلاح وابحث عن مشكلات جديدة.",
                ),
            ),
            "mcp" => (
                "--root DIR",
                words(
                    "Ofrece ocho herramientas de solo lectura por stdio.",
                    "شغّل ثماني أدوات للقراءة فقط عبر stdio.",
                ),
            ),
            "schema" => (
                "doctor|policy|device|report|ownership|inspect|mcp",
                words("Muestra el esquema JSON.", "اعرض مخطط JSON."),
            ),
            _ => continue,
        };
        out.push_str(&format!(
            "reldoc {} {args}\n  {about}\n",
            command.get_name()
        ));
    }
    out.push_str(words(
        "\nOpciones de compare y verify\n  --devices FILE|DIR  Perfiles de dispositivo\n  --policy FILE  Reglas JSON\n  --ownership FILE  Relaciona los archivos empaquetados con sus componentes\n  --flutter  Exige las bibliotecas de Flutter\n  --deny-warnings  Bloquea la publicación si hay advertencias\n  --format text|json|markdown|summary\n\nPara AAB con dispositivos, usa --java FILE y --bundletool FILE.\nIdioma de salida: --locale en|es|ar. Las traducciones están pendientes de revisión humana.\nSalida de análisis: 0 aprobado, 1 bloqueado, 2 incompleto o no válido.\n",
        "\nخيارات compare وverify\n  --devices FILE|DIR  ملفات تعريف الأجهزة\n  --policy FILE  قواعد JSON\n  --ownership FILE  ربط الملفات المضمّنة بمكوّناتها\n  --flutter  اشتراط مكتبات Flutter\n  --deny-warnings  منع الإصدار عند وجود تحذيرات أيضًا\n  --format text|json|markdown|summary\n\nلفحص ملفات AAB حسب الجهاز، استخدم --java FILE و--bundletool FILE.\nاختر لغة العرض باستخدام --locale en|es|ar. الترجمة بانتظار المراجعة البشرية.\nرمز الخروج 0 للنجاح و1 لمنع الإصدار و2 لفحص غير مكتمل أو مدخل غير صالح.\n"
    ));
    if locale == "ar" {
        out = out
            .split_inclusive('\n')
            .map(|line| {
                if line.starts_with("reldoc ") {
                    return line.to_owned();
                }
                let mut text = rd::inline_prose(locale, line.trim_end_matches('\n'));
                if line.ends_with('\n') {
                    text.push('\n');
                }
                text
            })
            .collect();
    }
    out
}

fn usage_error(locale: &str, err: &clap::Error) -> String {
    let say = |es: &'static str, ar: &'static str| rd::tr(locale, "", es, ar);
    let reason = match err.kind() {
        ErrorKind::MissingRequiredArgument => say(
            "Faltan argumentos obligatorios.",
            "بعض الوسائط المطلوبة مفقودة.",
        ),
        ErrorKind::InvalidValue | ErrorKind::ValueValidation | ErrorKind::TooFewValues => say(
            "Falta un valor o el valor no es válido.",
            "قيمة الخيار مفقودة أو غير صالحة.",
        ),
        ErrorKind::UnknownArgument => {
            say("Opción o argumento desconocido.", "خيار أو وسيط غير معروف.")
        }
        ErrorKind::InvalidSubcommand | ErrorKind::MissingSubcommand => {
            say("Elige un comando válido.", "اختر أمرًا صالحًا.")
        }
        ErrorKind::ArgumentConflict => say(
            "Hay opciones repetidas o incompatibles.",
            "توجد خيارات مكررة أو متعارضة.",
        ),
        _ => say(
            "Revisa el comando, las opciones y los valores indicados.",
            "تحقّق من الأمر والخيارات والقيم المطلوبة.",
        ),
    };
    let mut message = format!("reldoc: {reason}");
    // Only print known option names and enumerations. Never echo supplied
    // paths, unknown option values or terminal controls from the command line.
    if let Some(arg) = err.get(ContextKind::InvalidArg) {
        let arg = arg.to_string();
        let flag = arg.split('=').next().unwrap_or_default();
        let known = matches!(
            err.kind(),
            ErrorKind::MissingRequiredArgument
                | ErrorKind::InvalidValue
                | ErrorKind::ValueValidation
                | ErrorKind::ArgumentConflict
        );
        if known {
            message.push_str(&format!("\n{arg}"));
        } else if flag.starts_with('-')
            && flag.len() <= 64
            && flag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            message.push_str(&format!("\n{flag}"));
        }
    }
    if let Some(values) = err.get(ContextKind::ValidValue) {
        message.push_str(&format!(
            "\n{}\n{values}",
            say("Valores permitidos", "القيم المسموح بها")
        ));
    }
    if let Some(usage) = err.get(ContextKind::Usage) {
        let usage = usage.to_string();
        let syntax = usage.strip_prefix("Usage: ").unwrap_or(&usage);
        message.push_str(&format!("\n{syntax}"));
    }
    message.push_str("\nreldoc --locale ");
    message.push_str(locale);
    message.push_str(" --help");
    message
}

fn main() -> ExitCode {
    let cli = Cli::try_parse().unwrap_or_else(|err| {
        let locale = help_locale();
        if locale == "en" || err.kind() == ErrorKind::DisplayVersion {
            err.exit();
        }
        if err.kind() == ErrorKind::DisplayHelp {
            print!("{}", localized_help(locale));
            std::process::exit(0);
        }
        eprintln!("{}", usage_error(locale, &err));
        std::process::exit(2);
    });
    let locale = rd::language(&cli.locale);
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!(
                "reldoc: {}",
                rd::inline_prose(locale, &rd::diagnostic(locale, &e.to_string()))
            );
            ExitCode::from(2)
        }
    }
}
