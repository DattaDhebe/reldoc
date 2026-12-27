use crate::{Comparison, Observation, Report, archive::Identity};
use std::fmt::Write;

// Keep script direction and ordinary international text intact. Escape
// formatting controls and isolate inline data from Markdown syntax.
fn safe(s: &str, md: bool) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_control()
            || matches!(c,'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'\u{200e}'|'\u{200f}'|'\u{061c}')
        {
            write!(out, "\\u{{{:x}}}", c as u32).unwrap();
        } else if md && "\\`*_{}[]<>()#+.!|~&".contains(c) {
            out.push('\\');
            out.push(c);
        } else {
            out.push(c)
        }
    }
    out
}

pub fn inspect_text(id: &Identity, md: bool) -> String {
    let e = |v: &str| safe(v, md);
    let label = if md { "### " } else { "" };
    let mut s = format!(
        "{label}{} · {} · {} ({}){}\n\n",
        e(&id.package),
        id.kind,
        e(id.version_name.as_deref().unwrap_or("?")),
        id.version_code,
        if id.simulated { " · SIMULATED" } else { "" }
    );
    writeln!(
        s,
        "- SDK {} → {} · {} bytes · variant {}",
        id.min_sdk,
        id.target_sdk,
        id.bytes,
        e(id.variant.as_deref().unwrap_or("—"))
    )
    .unwrap();
    writeln!(
        s,
        "- ABI {} · modules {}",
        e(&id.abis.join(", ")),
        e(&id.modules.join(", "))
    )
    .unwrap();
    if !id.unknown_modules.is_empty() {
        writeln!(
            s,
            "- Unknown delivery {}",
            e(&id.unknown_modules.join(", "))
        )
        .unwrap();
    }
    writeln!(s, "- SHA-256 {}", id.sha256).unwrap();
    s
}

fn observation(obs: &Observation) -> String {
    let mut row = format!("{} ({})", obs.status, obs.abi.as_deref().unwrap_or("—"));
    if let Some(r) = &obs.download {
        write!(row, " [{}–{} bytes]", r.min, r.max).unwrap();
    }
    if let Some(reason) = &obs.reason {
        write!(row, " {reason}").unwrap();
    }
    if !obs.splits.is_empty() {
        write!(row, " {}", obs.splits.join(", ")).unwrap();
    }
    if let Some(tool) = &obs.tool_version {
        write!(row, " (bundletool {tool})").unwrap();
    }
    row
}

fn review(out: &mut String, c: &Comparison, md: bool, es: bool) {
    let h = if md { "### " } else { "" };
    let e = |v: &str| safe(v, md);
    let section = |out: &mut String, en: &str, sp: &str| {
        writeln!(out, "\n{h}{}\n", if es { sp } else { en }).unwrap()
    };
    section(out, "Findings", "Resultados");
    if c.findings.is_empty() {
        writeln!(
            out,
            "{}",
            if es {
                "Sin incidencias."
            } else {
                "No findings."
            }
        )
        .unwrap();
    }
    for f in &c.findings {
        writeln!(
            out,
            "- [{}] {} · {} · {} / {} / {} · {} → {}\n  - {}\n  - {}\n  - {}",
            f.severity,
            f.id,
            e(&f.message),
            e(&f.profile),
            e(&f.module),
            e(&f.abi),
            e(&f.baseline),
            e(&f.candidate),
            e(&f.evidence),
            e(&f.next_step),
            e(&f.test)
        )
        .unwrap();
    }
    section(
        out,
        "Coverage and estimated downloads",
        "Cobertura y descargas estimadas",
    );
    for d in &c.devices {
        let mut name = e(&d.profile);
        if let (Some(sdk), Some(dpi)) = (d.sdk_version, d.screen_density) {
            write!(
                name,
                " · SDK {sdk} · {dpi} dpi · {} · {}",
                e(&d.supported_abis.join(", ")),
                e(&d.supported_locales.join(", "))
            )
            .unwrap();
        }
        writeln!(
            out,
            "- {name} · {} → {}",
            e(&observation(&d.baseline)),
            e(&observation(&d.candidate))
        )
        .unwrap();
        if let Some(delta) = d.download_delta {
            writeln!(out, "  - Δ max {delta:+} bytes").unwrap();
        }
        if let Some(limit) = d.max_download_growth_bytes {
            writeln!(
                out,
                "  - {} {limit} bytes · {}",
                if es { "Límite" } else { "Budget" },
                d.budget
            )
            .unwrap();
        }
    }
    if !c.libraries.is_empty() {
        section(out, "Native libraries", "Bibliotecas nativas");
        for lib in &c.libraries {
            writeln!(
                out,
                "- {} · {} · {} / {} · {} → {}",
                e(&lib.profile),
                match (es, lib.required) {
                    (true, true) => "obligatoria",
                    (true, false) => "opcional",
                    (false, true) => "required",
                    (false, false) => "optional",
                },
                e(&lib.module),
                e(&lib.path),
                lib.baseline,
                lib.candidate
            )
            .unwrap();
        }
    }
    section(
        out,
        "Archive · compressed / uncompressed deltas in bytes",
        "Archivo · cambios en bytes comprimidos / sin comprimir",
    );
    writeln!(out, "Δ ZIP {:+} bytes\n", c.sizes.archive_delta).unwrap();
    for group in &c.sizes.categories {
        writeln!(
            out,
            "- {} {:+} / {:+}",
            group.category, group.compressed_delta, group.uncompressed_delta
        )
        .unwrap();
    }
    if !c.sizes.entries.is_empty() {
        section(
            out,
            "Largest entry changes (up to 20)",
            "Mayores cambios por archivo (hasta 20)",
        );
        for delta in c.sizes.entries.iter().take(20) {
            writeln!(
                out,
                "- {} {:+} / {:+}",
                e(&delta.path),
                delta.compressed_delta,
                delta.uncompressed_delta
            )
            .unwrap();
        }
    }
    if !c.ownership.is_empty() {
        section(out, "Ownership evidence", "Pruebas de procedencia");
        for row in &c.ownership {
            write!(out, "- {} · {} · {}", e(&row.path), row.build, row.status).unwrap();
            if !row.candidates.is_empty() {
                write!(out, " {}", e(&row.candidates.join(", "))).unwrap();
            }
            out.push('\n');
            if let (Some(component), Some(version)) = (&row.component, &row.version) {
                writeln!(
                    out,
                    "  - {}@{} · SHA-256 {} / {}",
                    e(component),
                    e(version),
                    row.artifact_sha256,
                    row.entry_sha256
                )
                .unwrap();
            }
        }
    }
}

fn render(report: &Report, md: bool) -> String {
    let es = report.locale == "es";
    let h = if md { "## " } else { "" };
    let mut out = format!(
        "{}RelDoc · {} · exit {}\n\n",
        if md { "# " } else { "" },
        report.status,
        report.exit_code
    );
    out.push_str(&inspect_text(&report.baseline, md));
    writeln!(
        out,
        "\n{h}{}\n",
        if es {
            "Versión candidata"
        } else {
            "Candidate"
        }
    )
    .unwrap();
    out.push_str(&inspect_text(&report.candidate, md));
    review(&mut out, &report.comparison, md, es);
    if let (Some(fix), Some(v)) = (&report.fix, &report.verification) {
        writeln!(
            out,
            "\n{h}{}\n",
            if es { "Verificación" } else { "Verification" }
        )
        .unwrap();
        out.push_str(&inspect_text(fix, md));
        for r in &v.changes {
            let f = &r.finding;
            writeln!(
                out,
                "- {} · {} · {} / {} / {}",
                r.state,
                f.id,
                safe(&f.profile, md),
                safe(&f.module, md),
                safe(&f.path, md)
            )
            .unwrap();
        }
        review(&mut out, &v.comparison, md, es);
    }
    writeln!(out,"\n{}",if es{"La presencia de archivos no demuestra que la aplicación arranque ni que funcione el audio. Prueba la versión en el dispositivo."}
        else{"File presence cannot prove startup or playback. Test the release on the device."}).unwrap();
    out
}

pub fn markdown(report: &Report) -> String {
    render(report, true)
}
pub fn text(report: &Report) -> String {
    render(report, false)
}
