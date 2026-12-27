//! Original simulated packaging fixtures. The native payloads are inert text.
use crate::{Policy, Requirement};
use anyhow::{Result, ensure};
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

fn apk(path: &Path, version: u32, broken: bool) -> Result<()> {
    let mut zip = ZipWriter::new(File::create_new(path)?);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(zip::DateTime::default());
    zip.start_file("AndroidManifest.xml", options)?;
    zip.write_all(&crate::archive::demo_manifest(
        "org.example.reldoc",
        version,
        23,
    ))?;
    zip.start_file("assets/reldoc-simulated.txt", options)?;
    zip.write_all(b"Simulated packaging fixture. No executable app or libraries.\n")?;
    for abi in ["arm64-v8a", "armeabi-v7a", "x86_64"] {
        // Preserve support for the ABI even when the feature library goes missing.
        for name in ["libcore.so", "libvoice.so"] {
            if broken && abi == "armeabi-v7a" && name == "libvoice.so" {
                continue;
            }
            zip.start_file(format!("lib/{abi}/{name}"), options)?;
            writeln!(zip, "simulated {abi} {name}")?;
        }
    }
    zip.finish()?;
    Ok(())
}

pub fn create(out: &Path) -> Result<()> {
    fs::create_dir_all(out)?;
    ensure!(
        fs::read_dir(out)?.next().is_none(),
        "Demo destination must be empty"
    );
    for (name, version, broken) in [("good", 1, false), ("broken", 2, true), ("fixed", 3, false)] {
        apk(&out.join(format!("{name}.apk")), version, broken)?;
    }
    let policy = Policy {
        schema_version: 1,
        required_profiles: vec![],
        flutter: false,
        deny_warnings: false,
        max_download_growth_bytes: None,
        libraries: vec![Requirement {
            module: "base".into(),
            abis: vec![],
            name: "libvoice.so".into(),
            required: true,
        }],
    };
    serde_json::to_writer_pretty(File::create_new(out.join("policy.json"))?, &policy)?;
    Ok(())
}
