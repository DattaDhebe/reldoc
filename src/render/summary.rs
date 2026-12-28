//! Human-readable overview. Preserve the engine's decision, including when
//! the original analysis was incomplete but the rebuild alone looks clean.
use super::{label, safe};
use crate::{Comparison, Finding, Report};
use std::fmt::Write;

const MAX_ROWS: usize = 8;

fn current(report: &Report) -> &Comparison {
    report
        .verification
        .as_ref()
        .map_or(&report.comparison, |v| &v.comparison)
}

pub(super) fn overview(report: &Report, md: bool) -> String {
    let es = report.locale == "es";
    let tr = |en: &'static str, sp: &'static str| if es { sp } else { en };
    let c = current(report);
    let stage = if report.verification.is_some() {
        tr("Rebuild", "Versión corregida")
    } else {
        tr("Candidate", "Versión candidata")
    };
    let simulated = report.baseline.simulated
        || report.candidate.simulated
        || report.fix.as_ref().is_some_and(|fix| fix.simulated);
    let mut out = format!(
        "{}RelDoc · {stage} · {} · {} {}{}\n\n",
        if md { "# " } else { "" },
        label(&report.status, es),
        tr("exit", "salida"),
        report.exit_code,
        if simulated {
            tr(" · SIMULATED", " · SIMULACIÓN")
        } else {
            ""
        }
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
        "- {} {blockers} · {} {warnings}{} · Δ ZIP {:+} bytes",
        tr("Blockers", "Bloqueos"),
        tr("Warnings", "Advertencias"),
        if report.deny_warnings && warnings > 0 {
            tr(" (included in blockers)", " (incluidas en los bloqueos)")
        } else {
            ""
        },
        c.sizes.archive_delta
    )
    .unwrap();
    if c.device_profiles_requested() {
        writeln!(
            out,
            "- {} {} · {} {} · {} {}",
            tr("Supported profiles", "Perfiles compatibles"),
            count("supported"),
            tr("Unsupported", "Incompatibles"),
            count("unsupported"),
            tr("Unknown", "Sin confirmar"),
            count("unknown")
        )
        .unwrap();
        if count("supported") == 0 && report.exit_code == 0 {
            writeln!(
                out,
                "- {}",
                tr(
                    "No supplied profile is supported. Review required_profiles before release.",
                    "Ningún perfil es compatible. Revisa required_profiles antes de publicar."
                )
            )
            .unwrap();
        }
    } else {
        writeln!(
            out,
            "- {}",
            tr(
                "Archive only. Device delivery was not checked.",
                "Solo se analizó el archivo. No se comprobó la entrega por dispositivo."
            )
        )
        .unwrap();
    }
    if let Some(v) = &report.verification {
        let changes = |state| v.changes.iter().filter(|r| r.state == state).count();
        writeln!(
            out,
            "- {} {} · {} {} · {} {} · {} {}",
            tr("Resolved", "Resueltas"),
            changes("resolved"),
            tr("Persistent", "Persistentes"),
            changes("persistent"),
            tr("New", "Nuevas"),
            changes("newly_introduced"),
            tr("Unverified", "Sin verificar"),
            changes("unverified")
        )
        .unwrap();
    }
    if report.exit_code == 2 {
        writeln!(out, "- {}", tr("Incomplete check. Restore the missing evidence and rerun before release.",
            "Comprobación incompleta. Recupera las pruebas que faltan y repite el análisis antes de publicar.")).unwrap();
    }
    out
}

fn detail(report: &Report, state: &str, f: &Finding) -> String {
    let es = report.locale == "es";
    let mut line = format!("- [{}] {} · ", label(state, es), f.id);
    if state == "unverified"
        && let Some(reason) = crate::engine::abi_switch(current(report), f, &report.locale)
    {
        line.push_str(&safe(&reason, false));
        return line;
    }
    line.push_str(&safe(&f.profile, false));
    if !f.path.is_empty() {
        write!(
            line,
            " · {} / {}",
            safe(&f.module, false),
            safe(&f.path, false)
        )
        .unwrap();
    } else if state != "resolved" {
        write!(line, " · {}", safe(&f.evidence, false)).unwrap();
    }
    if !matches!(state, "resolved" | "unverified") {
        write!(line, " · {}", safe(&f.next_step, false)).unwrap();
    }
    line
}

pub fn summary(report: &Report) -> String {
    let c = current(report);
    let mut out = overview(report, false);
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
        writeln!(out, "{}", detail(report, state, f)).unwrap();
    }
    let hidden = rows.count();
    if hidden > 0 {
        writeln!(
            out,
            "- {hidden} {}",
            if report.locale == "es" {
                "más. Usa --format text para ver el informe completo."
            } else {
                "more. Use --format text for the full report."
            }
        )
        .unwrap();
    }
    out
}
