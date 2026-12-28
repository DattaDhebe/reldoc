// Node 24, no npm dependencies. Run once as the last command in the step.
import { spawnSync } from 'node:child_process'
import { appendFileSync } from 'node:fs'

const { RELDOC, BASELINE, CANDIDATE, REBUILD, DEVICES, POLICY, GITHUB_STEP_SUMMARY } = process.env
const mode = process.argv[2]
// Match the CLI's language fallback. Only a known language reaches the shell snippet.
const language = (process.env.RELDOC_LOCALE ?? '').split(/[-_]/, 1)[0].toLowerCase()
const locale = ['es', 'ar'].includes(language) ? language : 'en'
const text = (en, es, ar) => ({ en, es, ar })[locale] || en
const verify = '"$RELDOC" verify "$BASELINE" "$CANDIDATE" "$REBUILD" --devices "$DEVICES" --policy "$POLICY" --locale ' + locale
const states = {
  error: text('error', 'error', 'خطأ'),
  warning: text('warning', 'advertencia', 'تحذير'),
  unknown: text('unknown', 'desconocido', 'غير مؤكد'),
  resolved: text('resolved', 'resuelto', 'تم حلها'),
  persistent: text('persistent', 'persistente', 'لا تزال قائمة'),
  newly_introduced: text('newly_introduced', 'nuevo', 'جديدة'),
  unverified: text('unverified', 'sin verificar', 'لم يتم التحقق منها')
}

// Keep punctuation and extensions with each validated name in Arabic prose.
// Never insert directional controls into the copyable shell command.
function inline (value, lang = locale) {
  const code = '`' + value + '`'
  return lang === 'ar' ? '\u2066' + code + '\u2069' : code
}

// Keep the Arabic unit outside the LTR comparison so the inequality keeps
// the same visual order as the CLI. Only allow known numeric expressions.
export function measurement (value, lang) {
  if (/^minSdk \d+ > SDK \d+$/.test(value)) return inline(value, lang)
  if (/^get-size total: \d+ bytes > \d+ bytes$/.test(value)) {
    if (lang === 'ar') return inline(value.replaceAll(' bytes', ''), lang) + ' بايت'
    return inline(value, lang)
  }
}

// Only display public identifiers and library paths inside the app. Diagnostics,
// host paths, arbitrary ZIP entries and signing metadata stay off the summary.
function label (value) {
  if (!/^[\p{L}\p{M}\p{N} ._+-]{1,256}$/u.test(value) || /\.(jks|keystore|p12|pem|pfx|key)$/i.test(value)) {
    return text('(hidden)', '(oculto)', '(مخفي)')
  }
  return inline(value)
}

function evidence (finding, state) {
  const { id, path, module, evidence } = finding
  if (/^lib\/[a-zA-Z0-9_+.-]+\/[a-zA-Z0-9_+.-]+\.so$/.test(path)) {
    let change = state === 'resolved' ? text('restored', 'restaurada', 'تمت استعادتها') : text('missing', 'ausente', 'مفقودة')
    if (state === 'unverified') {
      change = text('missing in candidate, unverified in rebuild. Check the original ABI.',
        'faltaba en la versión candidata, sin verificar en la corrección. Revisa la ABI original.',
        'كانت مفقودة في الإصدار المرشح وتعذّر التحقق منها في الإصدار المصحح. راجع معمارية ABI الأصلية.')
    }
    if (id === 'EVIDENCE_MISSING') change = text('delivery unknown', 'entrega desconocida', 'التسليم غير مؤكد')
    return label(module) + ' ' + inline(path) + ' ' + change
  }
  if (state === 'resolved') {
    return id === 'DOWNLOAD_GROWTH'
      ? text('Rebuild within budget', 'La corrección respeta el límite', 'الإصدار المصحح ضمن حد زيادة التنزيل')
      : text('Device support restored', 'Compatibilidad restaurada', 'تمت استعادة دعم الجهاز')
  }
  if (id === 'SUPPORT_LOST' && finding.baseline === 'unsupported' && finding.abi) {
    return text('Only the candidate supported ', 'Solo la versión candidata admitía ', 'الإصدار المرشح وحده كان يدعم ') + label(finding.abi)
  }
  if (evidence === 'No matching native ABI') {
    return text('No matching native ABI', 'Ninguna ABI nativa compatible', 'لا توجد معمارية ABI أصلية متوافقة')
  }
  const measured = measurement(evidence, locale)
  if (measured) return measured
  if (evidence === 'A download budget needs two bundles, --devices and local bundletool') {
    return text('Budget needs two AABs and local bundletool', 'El límite de descarga requiere dos AAB y bundletool en local',
      'يتطلب فحص حد التنزيل ملفّي AAB وأداة bundletool محليًا')
  }
  if (evidence.startsWith('No valid device JSON')) {
    return text('Supply a valid device JSON file with this name', 'Proporciona un JSON de dispositivo válido con este nombre',
      'قدّم ملف JSON صالحًا للجهاز بهذا الاسم')
  }
  return text('Check profile JSON and delivery evidence', 'Revisa el JSON del perfil y las pruebas de entrega',
    'راجع ملف JSON للجهاز وأدلة التسليم')
}

// Changes contain the original evidence for persistent findings. Show the
// rebuild's actual findings first, retaining resolved and unchecked originals.
function reviewRows (findings, verification) {
  if (!verification) return findings.map(finding => ({ finding, state: finding.severity }))
  const key = f => JSON.stringify([f.id, f.profile, f.module, f.path])
  const changes = new Map(verification.changes.map(row => [key(row.finding), row.state]))
  const current = new Set(findings.map(key))
  return [
    ...findings.map(finding => ({ finding, state: changes.get(key(finding)) })),
    ...verification.changes.filter(row => !current.has(key(row.finding)))
  ]
}

function details (report, status) {
  const { verification } = report
  if (report.schema_version !== 1 || report.locale !== locale || report.exit_code !== status ||
      Boolean(verification) !== (mode === 'verify')) throw new Error('Unexpected report')

  const { devices, findings } = verification?.comparison ?? report.comparison
  const count = (name, en, es, ar) => {
    const n = devices.filter(d => d.candidate.status === name).length
    return text(n + ' ' + en, n + ' ' + (n === 1 ? es : es + 's'), ar + ' ' + n)
  }
  const simulated = [report.baseline, report.candidate, report.fix].some(build => build?.simulated)
  const lines = [
    (simulated ? text('**Simulated inputs** · ', '**Datos simulados** · ', '**مدخلات محاكاة** · ') : '') +
    [count('supported', 'supported', 'compatible', 'الأجهزة المدعومة'),
      count('unsupported', 'unsupported', 'incompatible', 'غير المدعومة'),
      count('unknown', 'unknown', 'desconocido', 'غير المؤكدة')].join(' · ')
  ]
  const blocks = f => f.severity === 'error' || (report.deny_warnings && f.severity === 'warning')
  if (status === 2 && findings.some(blocks)) {
    lines.unshift(text('Confirmed blockers remain. Fix them before release.', 'Quedan bloqueos confirmados. Corrígelos antes de publicar.',
      'لا تزال هناك مشكلات مؤكدة تمنع النشر. أصلحها قبل إصدار التطبيق.'), '')
  }
  const rows = reviewRows(findings, verification)
  if (rows.length) {
    // Give confirmed blockers priority even when many checks are incomplete.
    const priority = row => {
      if (row.state === 'resolved') return 2
      return row.state !== 'unverified' && blocks(row.finding) ? 0 : 1
    }
    rows.sort((a, b) => priority(a) - priority(b))
    lines.push('', text('| Profile | Rule | State | Evidence |', '| Perfil | Regla | Estado | Pruebas |',
      '| ملف الجهاز | القاعدة | الحالة | الأدلة |'), '| --- | --- | --- | --- |')
    for (const { finding, state } of rows.slice(0, 12)) {
      const stateLabel = states[state] ?? state
      lines.push('| ' + [label(finding.profile), label(finding.id), label(stateLabel), evidence(finding, state)].join(' | ') + ' |')
    }
    if (rows.length > 12) {
      const extra = rows.length - 12
      lines.push('', text(extra + ' more findings. Run locally for the full report.',
        extra + ' hallazgos más. Ejecuta la comprobación en local para ver el informe completo.',
        'عدد النتائج الإضافية ' + extra + '. شغّل الفحص محليًا لعرض التقرير الكامل.'))
    }
  }
  return lines
}

function run () {
  const files = mode === 'verify' ? [BASELINE, CANDIDATE, REBUILD] : [BASELINE, CANDIDATE]
  if (!['compare', 'verify'].includes(mode) || ![RELDOC, DEVICES, POLICY, ...files].every(Boolean)) {
    console.error(text('Set the build paths, RELDOC, DEVICES and POLICY. Choose compare or verify.',
      'Define las rutas de las compilaciones, RELDOC, DEVICES y POLICY. Elige compare o verify.',
      'اضبط مسارات الإصدارات ومتغيرات RELDOC وDEVICES وPOLICY. اختر compare أو verify.'))
    return 2
  }
  const args = [mode, ...files, '--devices', DEVICES, '--policy', POLICY, '--locale', locale, '--format', 'json']
  const { status, stdout } = spawnSync(RELDOC, args, {
    encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], maxBuffer: 64 * 1024 * 1024, windowsHide: true
  })
  let code = status ?? 2
  let body
  try {
    body = details(JSON.parse(stdout), status)
  } catch {
    body = [text('No usable v1 report. Check the executable, builds and JSON inputs locally.',
      'No hay un informe v1 válido. Revisa el ejecutable, las compilaciones y los archivos JSON en local.',
      'لا يوجد تقرير صالح بالإصدار v1. راجع الملف التنفيذي والإصدارات وملفات JSON محليًا.')]
    code ||= 2
  }
  const advice = [
    text('Requested checks passed.', 'Se superaron las comprobaciones solicitadas.', 'نجحت الفحوص المطلوبة.'),
    text('Stop release. Repair the blockers and rebuild.', 'Detén la publicación. Corrige los bloqueos y vuelve a compilar.',
      'أوقف النشر. أصلح المشكلات المانعة وأعد بناء التطبيق.'),
    text('Stop release. Restore missing evidence or correct the inputs and rerun.',
      'Detén la publicación. Recupera las pruebas que faltan o corrige los datos y repite la comprobación.',
      'أوقف النشر. وفّر الأدلة الناقصة أو صحّح المدخلات ثم أعد الفحص.')
  ]
  const title = mode === 'verify' ? text(mode, 'verificación', 'التحقق') : text(mode, 'comparación', 'المقارنة')
  const summary = [
    '## RelDoc ' + title + text(' · CLI exit ', ' · código de salida de la CLI ', ' · رمز الخروج ') +
      (status ?? text('unavailable', 'no disponible', 'غير متاح')),
    '', advice[code] ?? text('Stop release. Check the CLI process locally.', 'Detén la publicación. Revisa la CLI en local.',
      'أوقف النشر. راجع عملية سطر الأوامر محليًا.'), '', ...body,
    '', text('Verify the rebuild with the same environment (Bash)', 'Verifica la corrección con el mismo entorno (Bash)',
      'تحقّق من الإصدار المصحح بمتغيرات البيئة نفسها (Bash)'),
    '', '```sh', verify, '```', ''
  ].join('\n')
  try {
    if (GITHUB_STEP_SUMMARY) appendFileSync(GITHUB_STEP_SUMMARY, summary)
    else process.stdout.write(summary)
  } catch {
    console.error(text('Could not write the RelDoc summary.', 'No se pudo escribir el resumen de RelDoc.',
      'تعذّرت كتابة ملخص RelDoc.'))
    code ||= 2
  }
  return code
}

if (import.meta.main !== false) process.exitCode = run()
