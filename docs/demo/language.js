// Keep the display locale independent of the ordered locales in each device.
export function resolveLocale (locale) {
  const base = locale?.split(/[-_]/, 1)[0].toLowerCase()
  return base === 'es' || base === 'ar' ? base : 'en'
}

export function translations (locale) {
  const lang = resolveLocale(locale)
  const tr = (en, es, ar) => (lang === 'ar' ? ar : lang === 'es' ? es : en) || en
  const fmt = new Intl.NumberFormat(tr('en-US', 'es-ES', 'ar-EG'), { useGrouping: 'always' }).format
  const names = {
    ar: tr('Arabic', 'Árabe', 'العربية'),
    en: tr('English', 'Inglés', 'الإنجليزية'),
    fr: tr('French', 'Francés', 'الفرنسية'),
    es: tr('Spanish', 'Español', 'الإسبانية'),
    ja: tr('Japanese', 'Japonés', 'اليابانية')
  }
  const language = row => row.locales.map(code => names[code] ?? code).join(' + ')
  const dir = lang === 'ar' ? 'rtl' : 'ltr'
  const query = lang === 'en' ? '' : '?lang=' + lang
  return { lang, dir, query, tr, fmt, language }
}

export function bindLanguage (render) {
  const selector = document.getElementById('language')
  const preview = document.getElementById('preview')
  const strings = [...document.querySelectorAll('[data-es], [data-ar]')].map(el => [el, el.innerHTML])
  const url = new URL(location.href)
  function apply () {
    const copy = translations(selector.value)
    document.documentElement.lang = copy.lang
    document.documentElement.dir = copy.dir
    selector.setAttribute('aria-label', copy.tr('Language', 'Idioma', 'اللغة'))
    // English includes responsive spans. All markup comes from the local page.
    for (const [el, en] of strings) el.innerHTML = copy.tr(en, el.dataset.es, el.dataset.ar)
    preview.hidden = copy.lang === 'en'
    if (preview.hidden) selector.removeAttribute('aria-describedby')
    else selector.setAttribute('aria-describedby', 'preview')
    render(copy)
  }
  selector.value = resolveLocale(url.searchParams.get('lang'))
  selector.addEventListener('change', () => {
    if (selector.value === 'en') url.searchParams.delete('lang')
    else url.searchParams.set('lang', selector.value)
    history.replaceState(null, '', url)
    apply()
  })
  apply()
}

// Numeric keyboards may produce Arabic-Indic or Eastern Arabic-Indic digits.
// Reject fractions, exponents and separators before converting to JSON bytes.
export function readLimit (text) {
  const digits = text.trim().replace(/[٠-٩۰-۹]/g, d => String(d.charCodeAt(0) - (d <= '٩' ? 0x0660 : 0x06f0)))
  return /^[0-9]+$/.test(digits) && Number(digits) <= 100000 ? Number(digits) : null
}
