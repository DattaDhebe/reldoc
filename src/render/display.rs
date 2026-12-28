use crate::{Comparison, Finding, language};
use std::fmt::Write;

#[derive(Clone, Copy)]
pub(super) struct Display {
    pub locale: &'static str,
    pub md: bool,
}

impl Display {
    pub fn new(locale: &str, md: bool) -> Self {
        Self {
            locale: language(locale),
            md,
        }
    }

    pub fn tr<'a>(self, en: &'a str, es: &'a str, ar: &'a str) -> &'a str {
        crate::tr(self.locale, en, es, ar)
    }

    // Match only controlled vocabulary. Values such as download sizes and
    // future status codes pass through without a lossy substitution.
    pub fn label(self, value: &str) -> &str {
        match value {
            "pass" => self.tr(value, "aprobado", "نجاح"),
            "fail" => self.tr(value, "fallo", "فشل"),
            "incomplete" => self.tr(value, "incompleto", "غير مكتمل"),
            "error" => self.tr(value, "error", "خطأ"),
            "warning" => self.tr(value, "advertencia", "تحذير"),
            "supported" => self.tr(value, "compatible", "مدعوم"),
            "unsupported" => self.tr(value, "incompatible", "غير مدعوم"),
            "unknown" => self.tr(value, "sin confirmar", "غير مؤكد"),
            "archive_only" => self.tr("archive only", "solo archivo", "الأرشيف فقط"),
            "not_applicable" => self.tr("not applicable", "no corresponde", "لا ينطبق"),
            "not_configured" => self.tr("not configured", "sin configurar", "غير محدد"),
            "present" => self.tr(value, "presente", "موجودة"),
            "missing" => self.tr(value, "ausente", "مفقودة"),
            "different_abi" => self.tr("different ABI", "otra ABI", "واجهة ABI مختلفة"),
            "resolved" => self.tr(value, "resuelta", "تم حلها"),
            "persistent" => self.tr(value, "persistente", "لا تزال قائمة"),
            "unverified" => self.tr(value, "sin verificar", "لم يتم التحقق منها"),
            "newly_introduced" => self.tr("newly introduced", "nueva", "جديدة"),
            "native" => self.tr(value, "bibliotecas nativas", "المكتبات الأصلية"),
            "resources" => self.tr(value, "recursos", "الموارد"),
            "assets" => self.tr(value, "archivos de la carpeta assets", "ملفات الأصول"),
            "other" => self.tr(value, "otros", "أخرى"),
            "baseline" => self.tr(value, "versión de referencia", "الإصدار المرجعي"),
            "candidate" => self.tr(value, "versión candidata", "الإصدار المرشح"),
            "fix" => self.tr(value, "versión corregida", "الإصدار المصحح"),
            "possible" => self.tr(value, "posible", "محتمل"),
            "verified" => self.tr(value, "verificada", "مؤكد"),
            _ => value,
        }
    }

    pub fn simulation(self, simulated: bool) -> &'static str {
        if simulated {
            self.tr(" · SIMULATED", " · SIMULACIÓN", " · محاكاة")
        } else {
            ""
        }
    }

    pub fn bytes(self) -> &'static str {
        self.tr("bytes", "bytes", "بايت")
    }

    // Keep signs and the compressed/uncompressed order together. Only call
    // this with numbers formatted by the renderer, never user data.
    pub fn number(self, value: String) -> String {
        if self.locale == "ar" {
            format!("\u{2066}{value}\u{2069}")
        } else {
            value
        }
    }

    pub fn transition(self, from: &str, to: &str) -> String {
        if self.locale == "ar" {
            format!("من {from} إلى {to}")
        } else {
            format!("{from} → {to}")
        }
    }

    // Escape untrusted formatting controls *before* adding our own balanced
    // isolates. LTR preserves filename extensions, ABI preferences and signed
    // deltas in RTL prose, even for technical names starting in Arabic.
    pub fn data(self, value: &str) -> String {
        let escaped = self.escape(value);
        if !value.is_empty() && (self.locale == "ar" || !value.is_ascii()) {
            format!("\u{2066}{escaped}\u{2069}")
        } else {
            escaped
        }
    }

    pub fn escape(self, value: &str) -> String {
        let mut out = String::with_capacity(value.len());
        for c in value.chars() {
            if c.is_control()
                || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}' | '\u{061c}')
            {
                write!(out, "\\u{{{:x}}}", c as u32).unwrap();
            } else {
                if self.md && "\\`*_{}[]<>()#+.!|~&".contains(c) {
                    out.push('\\');
                }
                out.push(c);
            }
        }
        out
    }

    pub fn prose(self, text: &str) -> String {
        if self.locale != "ar" || !(text.contains("--") || text.contains(".json")) {
            return self.escape(text);
        }
        // Match the complete inline example before its individual flags.
        // Escape each piece separately so the generated isolates survive
        // Markdown escaping and cannot be closed by user-supplied text.
        const TERMS: &[&str] = &[
            "reldoc doctor --mode aab-device",
            "--format text|json|markdown|summary",
            "--locale en|es|ar",
            "--devices FILE|DIR",
            "--policy FILE",
            "--ownership FILE",
            "--java FILE",
            "--bundletool FILE",
            "--format text",
            "--format",
            "--locale",
            "--policy",
            "--ownership",
            "--flutter",
            "--deny-warnings",
            "--mode",
            "--out",
            "--help",
            "--version",
            "--devices",
            "--root",
            "--java",
            "--bundletool",
            "--temp-dir",
            ".json",
        ];
        let mut out = String::with_capacity(text.len());
        let mut start = 0;
        let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-');
        for (i, initial) in text.char_indices() {
            if i < start
                || text[..i].ends_with(word)
                || (initial == '.' && text[..i].ends_with(char::is_alphanumeric))
            {
                continue;
            }
            if let Some(&term) = TERMS.iter().find(|&&term| text[i..].starts_with(term))
                && !text[i + term.len()..].starts_with(word)
            {
                out.push_str(&self.escape(&text[start..i]));
                out.push_str(&self.data(term));
                start = i + term.len();
            }
        }
        out.push_str(&self.escape(&text[start..]));
        out
    }

    pub fn diagnostic(self, reason: &str) -> String {
        if reason.starts_with("minSdk ") {
            return self.data(reason);
        }
        self.prose(&crate::diagnostic(self.locale, reason))
    }

    // Regression tests and ABI-switch explanations start with a device and
    // path. Split at the final delimiter, since a profile can contain it too.
    pub fn targeted(self, line: &str) -> String {
        match line.rsplit_once(" — ") {
            Some((target, text)) => format!("{} — {}", self.data(target), self.prose(text)),
            None => self.prose(line),
        }
    }

    pub fn error(self, comparison: &Comparison, error: &str) -> String {
        // ABI-switch explanations have a path, even if the profile itself
        // contains ": ". Profile names cannot contain path separators.
        if error.contains(" / ") && error.contains(" — ") {
            return self.targeted(error);
        }
        // Match known names before interpreting the diagnostic. A profile
        // may contain punctuation or even a word like "candidate".
        let parts = comparison
            .devices
            .iter()
            .filter_map(|d| {
                let reason = error.strip_prefix(&d.profile)?.strip_prefix(": ")?;
                Some((d.profile.as_str(), reason))
            })
            .max_by_key(|(name, _)| name.len());
        if let Some((profile, reason)) = parts {
            return format!("{}: {}", self.data(profile), self.diagnostic(reason));
        }
        // An absent required profile in archive-only mode has no device row.
        if let Some((profile, reason)) = error.split_once(": ") {
            return format!("{}: {}", self.data(profile), self.diagnostic(reason));
        }
        self.targeted(error)
    }

    pub fn evidence(self, f: &Finding) -> String {
        if !f.path.is_empty() {
            if let Some(prefix) = f.evidence.strip_suffix(" | AAB archive only") {
                return format!(
                    "{} {} {}",
                    self.data(prefix),
                    self.escape("|"),
                    self.tr("AAB archive only", "solo archivo AAB", "أرشيف AAB فقط")
                );
            }
            if let Some(prefix) = f.evidence.strip_suffix(" … (see device splits)") {
                return format!(
                    "{} … {}",
                    self.data(prefix),
                    self.escape(self.tr(
                        "(see device splits)",
                        "(consulta los APK del dispositivo)",
                        "(راجع ملفات APK الخاصة بالجهاز)"
                    ))
                );
            }
            return self.data(&f.evidence);
        }
        if f.id == "DOWNLOAD_GROWTH" {
            // Arabic words inside the inequality can reverse its visual order
            // even inside an LTR isolate. Put the common unit outside it.
            return if self.locale == "ar" {
                format!(
                    "{} {}",
                    self.data(&f.evidence.replace(" bytes", "")),
                    self.bytes()
                )
            } else {
                self.data(&f.evidence)
            };
        }
        self.diagnostic(&f.evidence)
    }
}
