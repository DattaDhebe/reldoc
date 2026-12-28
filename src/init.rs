//! Project setup is an explicit CLI operation, never exposed by the MCP server.
use anyhow::{Context, Result, ensure};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use std::{fs, io::Write, path::Path};

const PROFILES: &[(&str, &[u8])] = &[
    (
        "arm64-ar.json",
        include_bytes!("../examples/devices/arm64-ar.json"),
    ),
    (
        "arm64-en-fr.json",
        include_bytes!("../examples/devices/arm64-en-fr.json"),
    ),
    (
        "armv7-es.json",
        include_bytes!("../examples/devices/armv7-es.json"),
    ),
    (
        "x86_64-ja.json",
        include_bytes!("../examples/devices/x86_64-ja.json"),
    ),
];

fn write_example(dir: &Dir, name: &str, bytes: &[u8]) -> Result<()> {
    let mut out = dir.open_with(name, OpenOptions::new().create_new(true).write(true))?;
    out.write_all(bytes)?;
    Ok(())
}

fn initialize(out: &Path) -> Result<()> {
    ensure!(!out.as_os_str().is_empty(), "Missing destination");
    fs::create_dir_all(out)?;
    // Refuse a redirected destination. Anchor subsequent operations to the
    // directory handle and create every entry exclusively, even after preflight.
    let metadata = fs::symlink_metadata(out)?;
    ensure!(metadata.is_dir(), "Expected a directory");
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        ensure!(
            metadata.file_attributes() & REPARSE_POINT == 0,
            "Redirected directory"
        );
    }
    let dir = Dir::open_ambient_dir(out, ambient_authority())?;
    ensure!(dir.entries()?.next().is_none(), "Directory must be empty");
    dir.create_dir("devices")?;
    let devices = dir.open_dir("devices")?;
    for (name, bytes) in PROFILES {
        write_example(&devices, name, bytes)?;
    }
    write_example(
        &dir,
        "android.json",
        include_bytes!("../examples/init/android.json"),
    )?;
    write_example(
        &dir,
        "flutter.json",
        include_bytes!("../examples/init/flutter.json"),
    )?;
    Ok(())
}

pub fn create(out: &Path, locale: &str) -> Result<&'static str> {
    use crate::messages::tr;
    initialize(out).context(tr(locale,
        "Cannot initialize the project. Choose a new or empty writable directory without links. Existing files are never overwritten.",
        "No se pudo inicializar el proyecto. Elige una carpeta nueva o vacía, con permiso de escritura y sin enlaces. No se sobrescriben archivos.",
        "تعذّر إعداد المشروع. اختر مجلدًا جديدًا أو فارغًا يسمح بالكتابة ولا يحتوي على روابط. لن تُستبدل الملفات الموجودة."
    ))?;
    Ok(tr(
        locale,
        "Created android.json, flutter.json and four profiles in devices/. These are examples. Review libvoice.so, required_profiles and the devices before using a policy in CI.",
        "Se crearon android.json, flutter.json y cuatro perfiles en devices/. Son ejemplos. Revisa libvoice.so, required_profiles y los dispositivos antes de usar la política en CI.",
        "أُنشئ الملفان android.json وflutter.json وأربعة ملفات تعريف في devices/. هذه أمثلة. راجع libvoice.so وrequired_profiles والأجهزة قبل استخدام السياسة في التكامل المستمر.",
    ))
}
