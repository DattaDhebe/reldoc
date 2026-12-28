use crate::{Comparison, Observation, Report, archive::Identity};
use display::Display;
use std::fmt::Write;

mod display;
mod summary;
#[cfg(test)]
mod tests;
pub use summary::summary;

/// Format one translated line of prose for the terminal. Keep commands
/// and machine-readable messages free of display-only direction markers.
pub fn inline_prose(locale: &str, text: &str) -> String {
    Display::new(locale, false).prose(text)
}

pub fn inspect_text(id: &Identity, md: bool) -> String {
    inspect_localized(id, md, "en")
}

pub fn inspect_localized(id: &Identity, md: bool, locale: &str) -> String {
    let view = Display::new(locale, md);
    let e = |v: &str| view.data(v);
    let heading = if md { "### " } else { "" };
    let mut s = format!(
        "{heading}{} · {} · {} ({}){}\n\n",
        e(&id.package),
        id.kind,
        e(id.version_name.as_deref().unwrap_or("?")),
        id.version_code,
        view.simulation(id.simulated)
    );
    let sdk = if view.locale == "es" {
        format!("mínimo {} · objetivo {}", id.min_sdk, id.target_sdk)
    } else if view.locale == "ar" {
        format!(
            "الحد الأدنى {} · المستوى المستهدف {}",
            id.min_sdk, id.target_sdk
        )
    } else {
        format!("{} → {}", id.min_sdk, id.target_sdk)
    };
    writeln!(
        s,
        "- SDK {sdk} · {} {} · {} {}",
        id.bytes,
        view.bytes(),
        view.tr("variant", "variante", "نوع الإصدار"),
        e(id.variant.as_deref().unwrap_or("—"))
    )
    .unwrap();
    writeln!(
        s,
        "- ABI {} · {} {}",
        e(&id.abis.join(", ")),
        view.tr("modules", "módulos", "الوحدات"),
        e(&id.modules.join(", "))
    )
    .unwrap();
    if !id.unknown_modules.is_empty() {
        writeln!(
            s,
            "- {} {}",
            view.tr(
                "Unknown delivery",
                "Entrega sin confirmar",
                "وحدات لم يتأكد تسليمها"
            ),
            e(&id.unknown_modules.join(", "))
        )
        .unwrap();
    }
    writeln!(s, "- SHA-256 {}", id.sha256).unwrap();
    s
}

fn observation(obs: &Observation, view: Display) -> String {
    let mut row = format!(
        "{} {}",
        view.label(&obs.status),
        view.data(&format!("({})", obs.abi.as_deref().unwrap_or("—")))
    );
    if let Some(r) = &obs.download {
        write!(
            row,
            " {}{} {}{}",
            view.escape("["),
            view.number(format!("{}–{}", r.min, r.max)),
            view.bytes(),
            view.escape("]")
        )
        .unwrap();
    }
    if let Some(reason) = &obs.reason {
        write!(row, " {}", view.diagnostic(reason)).unwrap();
    }
    if !obs.splits.is_empty() {
        write!(row, " {}", view.data(&obs.splits.join(", "))).unwrap();
    }
    if let Some(tool) = &obs.tool_version {
        write!(row, " {}", view.data(&format!("(bundletool {tool})"))).unwrap();
    }
    row
}

fn review(out: &mut String, c: &Comparison, view: Display) {
    let h = if view.md { "### " } else { "" };
    let e = |v: &str| view.data(v);
    let section = |out: &mut String, en: &str, es: &str, ar: &str| {
        writeln!(out, "\n{h}{}\n", view.tr(en, es, ar)).unwrap()
    };
    let change = |from: &str, to: &str| {
        view.transition(&view.escape(view.label(from)), &view.escape(view.label(to)))
    };
    section(out, "Findings", "Resultados", "النتائج");
    if c.findings.is_empty() && c.errors.is_empty() {
        writeln!(
            out,
            "{}",
            view.tr("No findings.", "Sin incidencias.", "لم تُرصد أي مشكلات.")
        )
        .unwrap();
    }
    for f in &c.findings {
        writeln!(
            out,
            "- [{}] {} · {} · {} / {} / {} · {}\n  - {}\n  - {}\n  - {}",
            view.label(&f.severity),
            f.id,
            view.prose(&f.message),
            e(&f.profile),
            e(&f.module),
            e(&f.abi),
            change(&f.baseline, &f.candidate),
            view.evidence(f),
            view.prose(&f.next_step),
            view.targeted(&f.test)
        )
        .unwrap();
    }
    if !c.errors.is_empty() {
        section(
            out,
            "Incomplete checks",
            "Comprobaciones incompletas",
            "فحوص غير مكتملة",
        );
        for error in &c.errors {
            writeln!(out, "- {}", view.error(c, error)).unwrap();
        }
    }
    section(
        out,
        "Coverage and estimated downloads",
        "Cobertura y descargas estimadas",
        "تغطية الأجهزة وأحجام التنزيل المقدرة",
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
            "- {name} · {}",
            view.transition(
                &observation(&d.baseline, view),
                &observation(&d.candidate, view)
            )
        )
        .unwrap();
        if let Some(delta) = d.download_delta {
            writeln!(
                out,
                "  - {} {} {}",
                view.tr("Δ max", "Δ máx.", "تغير الحد الأقصى"),
                view.number(format!("{delta:+}")),
                view.bytes()
            )
            .unwrap();
        }
        if let Some(limit) = d.max_download_growth_bytes {
            writeln!(
                out,
                "  - {} {limit} {} · {}",
                view.tr("Budget", "Límite", "حد الزيادة"),
                view.bytes(),
                view.label(&d.budget)
            )
            .unwrap();
        }
    }
    if !c.libraries.is_empty() {
        section(
            out,
            "Native libraries",
            "Bibliotecas nativas",
            "المكتبات الأصلية",
        );
        for lib in &c.libraries {
            writeln!(
                out,
                "- {} · {} · {} / {} · {}",
                e(&lib.profile),
                if lib.required {
                    view.tr("required", "obligatoria", "إلزامية")
                } else {
                    view.tr("optional", "opcional", "اختيارية")
                },
                e(&lib.module),
                e(&lib.path),
                change(&lib.baseline, &lib.candidate)
            )
            .unwrap();
        }
    }
    section(
        out,
        "Archive · compressed / uncompressed deltas in bytes",
        "Archivo · cambios en bytes comprimidos / sin comprimir",
        "الأرشيف · تغير الحجم بالبايت بعد الضغط / قبل الضغط",
    );
    writeln!(
        out,
        "Δ ZIP {} {}\n",
        view.number(format!("{:+}", c.sizes.archive_delta)),
        view.bytes()
    )
    .unwrap();
    for group in &c.sizes.categories {
        writeln!(
            out,
            "- {} {}",
            view.label(&group.category),
            view.number(format!(
                "{:+} / {:+}",
                group.compressed_delta, group.uncompressed_delta
            ))
        )
        .unwrap();
    }
    if !c.sizes.entries.is_empty() {
        section(
            out,
            "Largest entry changes (up to 20)",
            "Mayores cambios por archivo (hasta 20)",
            "أكبر التغيرات في أحجام الملفات (حتى 20 ملفًا)",
        );
        for delta in c.sizes.entries.iter().take(20) {
            writeln!(
                out,
                "- {} {}",
                e(&delta.path),
                view.number(format!(
                    "{:+} / {:+}",
                    delta.compressed_delta, delta.uncompressed_delta
                ))
            )
            .unwrap();
        }
    }
    if !c.ownership.is_empty() {
        section(
            out,
            "Ownership evidence",
            "Pruebas de procedencia",
            "أدلة مصدر الملفات",
        );
        for row in &c.ownership {
            write!(
                out,
                "- {} · {} · {}",
                e(&row.path),
                view.label(&row.build),
                view.label(&row.status)
            )
            .unwrap();
            if !row.candidates.is_empty() {
                write!(out, " {}", e(&row.candidates.join(", "))).unwrap();
            }
            out.push('\n');
            if let (Some(component), Some(version)) = (&row.component, &row.version) {
                writeln!(
                    out,
                    "  - {} · SHA-256 {} / {}",
                    e(&format!("{component}@{version}")),
                    row.artifact_sha256,
                    row.entry_sha256
                )
                .unwrap();
            }
        }
    }
}

fn render(report: &Report, md: bool) -> String {
    let view = Display::new(&report.locale, md);
    let h = if md { "## " } else { "" };
    let mut out = summary::overview(report, view);
    writeln!(
        out,
        "\n{h}{}\n",
        view.tr("Baseline", "Versión de referencia", "الإصدار المرجعي")
    )
    .unwrap();
    out.push_str(&inspect_localized(&report.baseline, md, &report.locale));
    writeln!(
        out,
        "\n{h}{}\n",
        if report.verification.is_some() {
            view.tr(
                "Original candidate",
                "Versión candidata original",
                "الإصدار المرشح الأصلي",
            )
        } else {
            view.tr("Candidate", "Versión candidata", "الإصدار المرشح")
        }
    )
    .unwrap();
    out.push_str(&inspect_localized(&report.candidate, md, &report.locale));
    review(&mut out, &report.comparison, view);
    if let (Some(fix), Some(v)) = (&report.fix, &report.verification) {
        writeln!(
            out,
            "\n{h}{}\n",
            view.tr("Verification", "Verificación", "التحقق")
        )
        .unwrap();
        out.push_str(&inspect_localized(fix, md, &report.locale));
        for r in &v.changes {
            let f = &r.finding;
            writeln!(
                out,
                "- {} · {} · {} / {} / {}",
                view.label(&r.state),
                f.id,
                view.data(&f.profile),
                view.data(&f.module),
                view.data(&f.path)
            )
            .unwrap();
        }
        review(&mut out, &v.comparison, view);
    }
    writeln!(out, "\n{}", view.tr(
        "File presence cannot prove startup or playback. Test the release on the device.",
        "La presencia de archivos no demuestra que la aplicación arranque ni que funcione el audio. Prueba la versión en el dispositivo.",
        "وجود الملفات لا يضمن تشغيل التطبيق أو سماع الصوت. اختبر الإصدار على الجهاز.",
    )).unwrap();
    out
}

pub fn markdown(report: &Report) -> String {
    render(report, true)
}
pub fn text(report: &Report) -> String {
    render(report, false)
}
