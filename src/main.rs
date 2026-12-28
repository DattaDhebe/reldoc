use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand, ValueEnum};
use reldoc::{self as rd, Request, delivery::Tools};
use std::{path::PathBuf, process::ExitCode, sync::atomic::AtomicBool};

#[derive(Parser)]
#[command(version,about,disable_help_subcommand=true,color=clap::ColorChoice::Never)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Write Android and Flutter example policies and device profiles to an empty directory.
    Init {
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "en")]
        locale: String,
    },
    /// Check local prerequisites without inspecting an app or issuing a release verdict.
    Doctor {
        #[arg(long, value_enum)]
        mode: Mode,
        /// Check temporary storage in this directory (AAB device mode only).
        #[arg(long)]
        temp_dir: Option<PathBuf>,
        #[arg(long, default_value = "en")]
        locale: String,
        #[arg(long, value_enum, default_value = "text")]
        format: DiagnosticFormat,
        #[command(flatten)]
        tools: Config,
    },
    /// Generate simulated, deterministic APK fixtures in a new or empty directory.
    Demo {
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "en")]
        locale: String,
    },
    /// Read manifest identity and archive metadata.
    Inspect {
        file: PathBuf,
        #[arg(long, value_enum, default_value = "text")]
        format: InspectFormat,
        #[arg(long, default_value = "en")]
        locale: String,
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
    #[arg(long)]
    ownership: Option<PathBuf>,
    /// Require Flutter release libraries in base.
    #[arg(long)]
    flutter: bool,
    #[arg(long)]
    deny_warnings: bool,
    /// Finding language, for example en or es-MX.
    #[arg(long, default_value = "en")]
    locale: String,
    #[arg(long, value_enum, default_value = "text")]
    format: Format,
    #[command(flatten)]
    tools: Config,
}
impl Compare {
    fn run(self, fix: Option<PathBuf>) -> Result<u8> {
        let req = Request {
            baseline: self.baseline,
            candidate: self.candidate,
            fix,
            policy: self.policy,
            devices: self.devices,
            ownership: self.ownership,
            flutter: self.flutter,
            deny_warnings: self.deny_warnings,
            locale: self.locale,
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
fn run() -> Result<u8> {
    match Cli::parse().command {
        Command::Init { out, locale } => println!("{}", rd::init::create(&out, &locale)?),
        Command::Doctor {
            mode,
            temp_dir,
            locale,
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
        Command::Demo { out, locale } => {
            let es = rd::language(&locale) == "es";
            rd::demo::create(&out).context(if es {
                "No se pudo crear la demostración. Elige una carpeta nueva o vacía con permiso de escritura."
            } else {
                "Cannot create demo. Choose a new or empty writable directory"
            })?;
            println!(
                "{}",
                if es {
                    "Se crearon APK simulados. Compara good.apk con broken.apk y verifica fixed.apk con policy.json."
                } else {
                    "Simulated APKs created. Compare good.apk with broken.apk, then verify fixed.apk using policy.json."
                }
            );
        }
        Command::Inspect {
            file,
            format,
            locale,
        } => {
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
        Command::Compare(c) => return c.run(None),
        Command::Verify { compare, fix } => return compare.run(Some(fix)),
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

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("reldoc: {e}");
            ExitCode::from(2)
        }
    }
}
