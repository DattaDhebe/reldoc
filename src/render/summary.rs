//! Human-readable overview. Preserve the engine's decision, including when
//! the original analysis was incomplete but the rebuild alone looks clean.
use super::Display;
use crate::{Comparison, Finding, Report};
use std::fmt::Write;

const MAX_ROWS: usize = 8;

fn current(report: &Report) -> &Comparison {
    report
        .verification
        .as_ref()
        .map_or(&report.comparison, |v| &v.comparison)
}

pub(super) fn overview(report: &Report, view: Display) -> String {
    let c = current(report);
    let stage = if report.verification.is_some() {
        view.tr("Rebuild", "Versión corregida", "الإصدار المصحح")
    } else {
        view.tr("Candidate", "Versión candidata", "الإصدار المرشح")
    };
    let simulated = report.baseline.simulated
        || report.candidate.simulated
        || report.fix.as_ref().is_some_and(|fix| fix.simulated);
    let mut out = format!(
        "{}RelDoc · {stage} · {} · {} {}{}\n\n",
        if view.md { "# " } else { "" },
        view.label(&report.status),
        view.tr("exit", "salida", "رمز الخروج"),
        report.exit_code,
        view.simulation(simulated)
    );
    let blockers = c
        .findings
        .iter()
        .filter(|f| f.blocks(report.deny_warnings))
        .count();
    let warnings = c
        .findings
        .iter()
        .filter(|f| f.severity == "warning")
        .count();
    let count = |state| {
        c.devices
            .iter()
            .filter(|d| d.candidate.status == state)
            .count()
    };
    writeln!(
        out,
        "- {} {blockers} · {} {warnings}{} · Δ ZIP {} {}",
        view.tr("Blockers", "Bloqueos", "موانع الإصدار"),
        view.tr("Warnings", "Advertencias", "التحذيرات"),
        if report.deny_warnings && warnings > 0 {
            view.tr(
                " (included in blockers)",
                " (incluidas en los bloqueos)",
                " (تُحتسب ضمن موانع الإصدار)",
            )
        } else {
            ""
        },
        view.number(format!("{:+}", c.sizes.archive_delta)),
        view.bytes()
    )
    .unwrap();
    if c.device_profiles_requested() {
        writeln!(
            out,
            "- {} {} · {} {} · {} {}",
            view.tr(
                "Supported profiles",
                "Perfiles compatibles",
                "ملفات تعريف الأجهزة المدعومة"
            ),
            count("supported"),
            view.tr("Unsupported", "Incompatibles", "غير المدعومة"),
            count("unsupported"),
            view.tr("Unknown", "Sin confirmar", "غير المؤكدة"),
            count("unknown")
        )
        .unwrap();
        if count("supported") == 0 && report.exit_code == 0 {
            writeln!(
                out,
                "- {}",
                view.tr(
                    "No supplied profile is supported. Review required_profiles before release.",
                    "Ningún perfil es compatible. Revisa required_profiles antes de publicar.",
                    "لا يدعم هذا الإصدار أيًا من الأجهزة المحددة. راجع required_profiles قبل النشر."
                )
            )
            .unwrap();
        }
    } else {
        writeln!(
            out,
            "- {}",
            view.tr(
                "Archive only. Device delivery was not checked.",
                "Solo se analizó el archivo. No se comprobó la entrega por dispositivo.",
                "اقتصر الفحص على الأرشيف. لم يُفحص التسليم لكل جهاز."
            )
        )
        .unwrap();
    }
    if let Some(v) = &report.verification {
        let changes = |state| v.changes.iter().filter(|r| r.state == state).count();
        writeln!(
            out,
            "- {} {} · {} {} · {} {} · {} {}",
            view.tr("Resolved", "Resueltas", "تم حلها"),
            changes("resolved"),
            view.tr("Persistent", "Persistentes", "لا تزال قائمة"),
            changes("persistent"),
            view.tr("New", "Nuevas", "جديدة"),
            changes("newly_introduced"),
            view.tr("Unverified", "Sin verificar", "لم يتم التحقق منها"),
            changes("unverified")
        )
        .unwrap();
    }
    if report.exit_code == 2 {
        writeln!(out, "- {}", view.tr("Incomplete check. Restore the missing evidence and rerun before release.",
            "Comprobación incompleta. Recupera las pruebas que faltan y repite el análisis antes de publicar.", "الفحص غير مكتمل. وفّر الأدلة الناقصة وأعد الفحص قبل النشر.")).unwrap();
    }
    out
}

fn detail(report: &Report, state: &str, f: &Finding, view: Display) -> String {
    let mut line = format!("- [{}] {} · ", view.label(state), f.id);
    if state == "unverified"
        && let Some(reason) = crate::engine::abi_switch(current(report), f, view.locale)
    {
        line.push_str(&view.targeted(&reason));
        return line;
    }
    line.push_str(&view.data(&f.profile));
    if !f.path.is_empty() {
        write!(line, " · {} / {}", view.data(&f.module), view.data(&f.path)).unwrap();
    } else if state != "resolved" {
        write!(line, " · {}", view.evidence(f)).unwrap();
    }
    if !matches!(state, "resolved" | "unverified") {
        write!(line, " · {}", view.prose(&f.next_step)).unwrap();
    }
    line
}

pub fn summary(report: &Report) -> String {
    let c = current(report);
    let view = Display::new(&report.locale, false);
    let mut out = overview(report, view);
    let changes = report.verification.iter().flat_map(|v| &v.changes);
    // Prefer current evidence to the original copy in verification.changes.
    // A persistent blocker can now have a different size or split selection.
    let active = c.findings.iter().map(|f| (f.severity.as_str(), f));
    let blockers = active
        .clone()
        .filter(|(_, f)| f.blocks(report.deny_warnings));
    let gaps = active.clone().filter(|(s, _)| *s == "unknown");
    let warnings = active.filter(|(s, _)| *s == "warning" && !report.deny_warnings);
    let changes = changes.map(|r| (r.state.as_str(), &r.finding));
    let current_gaps: std::collections::BTreeSet<_> = gaps
        .clone()
        .map(|(_, f)| (&f.profile, &f.module, &f.path))
        .collect();
    let unverified = changes.clone().filter(|(s, f)| {
        *s == "unverified"
            && (f.severity != "unknown"
                || !current_gaps.contains(&(&f.profile, &f.module, &f.path)))
    });
    let resolved = changes.filter(|(s, _)| *s == "resolved");
    let mut rows = blockers
        .chain(gaps)
        .chain(unverified)
        .chain(warnings)
        .chain(resolved);
    for (state, f) in rows.by_ref().take(MAX_ROWS) {
        writeln!(out, "{}", detail(report, state, f, view)).unwrap();
    }
    let hidden = rows.count();
    if hidden > 0 {
        writeln!(
            out,
            "- {hidden} {}",
            view.prose(view.tr(
                "more. Use --format text for the remaining findings.",
                "más. Usa --format text para ver las demás incidencias.",
                "نتائج إضافية. استخدم --format text لعرض سائر المشكلات."
            ))
        )
        .unwrap();
    }
    out
}
