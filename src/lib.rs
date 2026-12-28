//! Shared offline analysis for the CLI and MCP server.
pub mod archive;
pub mod delivery;
pub mod demo;
pub mod doctor;
mod engine;
pub mod init;
mod input;
pub mod mcp;
mod messages;
mod render;
use archive::{Identity, Sizes};
pub use engine::analyze;
pub use input::{Device, Mapping, Ownership, Policy, Requirement};
pub use messages::{language, tr};
mod diagnostics;
pub use diagnostics::diagnostic;
pub use render::{inline_prose, inspect_localized, inspect_text, markdown, summary, text};
use schemars::JsonSchema;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize, JsonSchema)]
pub struct Inspection {
    #[schemars(range(min = 1, max = 1))]
    pub schema_version: u32,
    pub identity: Identity,
}

#[derive(Debug, Clone, Default)]
pub struct Request {
    pub baseline: PathBuf,
    pub candidate: PathBuf,
    pub fix: Option<PathBuf>,
    pub devices: Option<PathBuf>,
    pub policy: Option<PathBuf>,
    pub ownership: Option<PathBuf>,
    pub locale: String,
    pub flutter: bool,
    pub deny_warnings: bool,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Report {
    #[schemars(range(min = 1, max = 1))]
    pub schema_version: u32,
    pub status: String,
    #[schemars(range(min = 0, max = 2))]
    pub exit_code: u8,
    pub locale: String,
    pub baseline: Identity,
    pub candidate: Identity,
    pub fix: Option<Identity>,
    pub comparison: Comparison,
    pub verification: Option<Verification>,
    pub deny_warnings: bool,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Comparison {
    pub findings: Vec<Finding>,
    pub devices: Vec<DeviceResult>,
    pub libraries: Vec<Library>,
    pub sizes: Sizes,
    pub ownership: Vec<Attribution>,
    pub errors: Vec<String>,
}

impl Comparison {
    pub(crate) fn device_profiles_requested(&self) -> bool {
        // Missing required profiles have no spec. Synthetic archive rows
        // always have exactly one ABI and never have an SDK.
        self.devices
            .iter()
            .any(|d| d.sdk_version.is_some() || d.supported_abis.is_empty())
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Finding {
    pub id: String,
    pub severity: String,
    pub profile: String,
    pub module: String,
    pub abi: String,
    pub path: String,
    pub baseline: String,
    pub candidate: String,
    pub message: String,
    pub evidence: String,
    pub next_step: String,
    pub test: String,
}

impl Finding {
    pub(crate) fn blocks(&self, deny_warnings: bool) -> bool {
        self.severity == "error" || (deny_warnings && self.severity == "warning")
    }
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct DeviceResult {
    pub profile: String,
    pub sdk_version: Option<u32>,
    pub screen_density: Option<u32>,
    pub supported_abis: Vec<String>,
    pub supported_locales: Vec<String>,
    pub baseline: Observation,
    pub candidate: Observation,
    pub download_delta: Option<i64>,
    pub max_download_growth_bytes: Option<u64>,
    pub budget: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Observation {
    pub status: String,
    pub abi: Option<String>,
    pub modules: Vec<String>,
    pub unknown_modules: Vec<String>,
    pub splits: Vec<String>,
    pub download: Option<delivery::Range>,
    pub tool_version: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Library {
    pub profile: String,
    pub module: String,
    pub abi: String,
    pub path: String,
    pub required: bool,
    pub baseline: String,
    pub candidate: String,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Attribution {
    pub path: String,
    pub build: String,
    pub status: String,
    pub component: Option<String>,
    pub version: Option<String>,
    pub candidates: Vec<String>,
    pub artifact_sha256: String,
    pub entry_sha256: String,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Verification {
    pub comparison: Comparison,
    pub changes: Vec<Resolution>,
}

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Resolution {
    pub state: String,
    pub finding: Finding,
}
