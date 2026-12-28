import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { profiles, review, exportDemo, cli, measures, requiredLimit } from '../docs/demo/model.js'
import { readLimit, resolveLocale, translations } from '../docs/demo/language.js'
import { check } from '../docs/challenge/check.js'
import { completion, drawCard } from '../docs/challenge/card.js'

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8')
const log = read('docs/evidence/windows-2026-12-27.txt').split(/\r?\n/)
const record = prefix => JSON.parse(log.find(line => line.startsWith(prefix)).slice(prefix.length))
const finding = record('B ')
const sizes = new Map()
for (const line of log) {
  const match = line.match(/^E (\S+) (\{.+\}) -> (\{.+\}) \(\+(\d+) bytes\)$/)
  if (!match) continue
  const [, id, before, after, delta] = match
  sizes.set(id, { before: JSON.parse(before).max, after: JSON.parse(after).max, delta: Number(delta) })
}

function checkIds (rows) {
  assert.deepEqual(rows.map(row => row.id).sort(), [...sizes.keys()].sort())
}

test('each profile matches its device specification and the measured bundle sizes', () => {
  assert.equal(sizes.size, 4)
  checkIds(profiles)
  for (const p of profiles) {
    const spec = JSON.parse(read(`examples/devices/${p.id}.json`))
    assert.deepEqual([p.abi], spec.supportedAbis)
    assert.deepEqual(p.locales, spec.supportedLocales)
    assert.equal(p.sdk, spec.sdkVersion)
    assert.equal(p.dpi, spec.screenDensity)
    assert.equal(p.before, sizes.get(p.id).before)
    assert.equal(p.after, sizes.get(p.id).after)
    assert.equal(p.missing, p.id === finding.profile)
  }
})

test('only the affected profile loses the library and the rebuilt bundle restores it', () => {
  const selection = record('Real AAB selection ')
  const verification = record('Real AAB verification ')
  assert.equal(finding.id, 'NATIVE_MISSING')
  assert.equal(finding.profile, 'armv7-es')
  assert.equal(verification.items[0].state, 'resolved')
  const broken = review('compare')
  const fixed = review('verify')
  assert.equal(broken.exitCode, selection.exit_code)
  assert.equal(fixed.exitCode, verification.exit_code)
  checkIds(broken.rows)
  checkIds(fixed.rows)
  for (const row of broken.rows) {
    const missing = row.id === finding.profile
    assert.equal(row.pass, !missing)
    assert.equal(row.state, missing ? 'missing' : 'present')
  }
  for (const row of fixed.rows) {
    assert.equal(row.pass, true)
    assert.equal(row.state, row.id === finding.profile ? 'restored' : 'present')
  }
})

test('per-device growth fails only above the budget, including the one-byte boundary', () => {
  assert.deepEqual(review('size'), review('size', 65536))
  for (const limit of [0, 65536, 66395, 66396, 100000]) {
    const result = review('size', limit)
    checkIds(result.rows)
    assert.equal(result.exitCode, limit < 66396 ? 1 : 0)
    for (const row of result.rows) {
      const { delta } = sizes.get(row.id)
      assert.equal(row.delta, delta)
      assert.equal(row.pass, delta <= limit)
      assert.equal(row.state, delta <= limit ? 'within' : 'over')
    }
  }
})

test('exports describe the selected experiment without mixing measurements', () => {
  const selection = record('Real AAB selection ').items[0]
  assert.equal(selection.profile, measures.profile)
  assert.equal(selection.baseline.download.max, measures.before)
  assert.equal(selection.candidate.download.max, measures.broken)
  assert.deepEqual(selection.candidate.splits, measures.splits)
  const report = exportDemo('compare')
  const device = report.profiles.find(row => row.id === measures.profile)
  assert.equal(device.path, finding.path)
  assert.equal(device.broken_build_bytes - device.baseline_bytes, -446)
  assert.equal(device.growth_bytes, undefined)
  assert.equal(exportDemo('verify').exit_code, 0)
  const size = exportDemo('size', requiredLimit)
  assert.equal(size.policy.max_download_growth_bytes, 66396)
  assert.equal(size.profiles[0].broken_build_bytes, undefined)
  assert.match(cli('size'), /growth\.aab .*--policy budget\.json/)
  assert.match(cli('verify'), /verify .*fixed\.aab .*--policy examples\/android\/policy\.json/)
  assert.throws(() => review('size', -1), RangeError)
})

test('challenge accepts only the affected profile and a packaging-only conclusion', () => {
  assert.equal(check('inspect', ''), 'select')
  for (const { id } of profiles) {
    assert.equal(check('inspect', id), id === finding.profile ? 'correct' : 'present')
  }
  assert.equal(check('verify', 'playback'), 'runtime')
  assert.equal(check('verify', 'blocked'), 'oldBuild')
  assert.equal(check('verify', ''), 'select')
  assert.equal(check('verify', 'delivery'), 'correct')
})

test('display locale falls back by language and missing messages fall back to English', () => {
  for (const [requested, expected] of [
    ['es-MX', 'es'], ['ES_ar', 'es'], ['AR-eg', 'ar'], ['ar_SA', 'ar'],
    ['en-GB', 'en'], ['fr', 'en'], ['arabic', 'en'], ['', 'en'], [null, 'en']
  ]) {
    assert.equal(resolveLocale(requested), expected)
    const { tr, dir, lang, query } = translations(requested)
    assert.equal(lang, expected)
    assert.equal(dir, expected === 'ar' ? 'rtl' : 'ltr')
    assert.equal(query, expected === 'en' ? '' : '?lang=' + expected)
    assert.equal(tr('en', 'es', 'ar'), expected)
    assert.equal(tr('Missing', undefined, ''), 'Missing')
  }
})

test('both pages provide all static translations and a native language selector', () => {
  for (const file of ['docs/index.html', 'docs/challenge/index.html']) {
    const page = read(file)
    assert.match(page, /<select id="language" aria-label="Language">/)
    assert.deepEqual([...page.matchAll(/<option value="(\w+)"/g)].map(m => m[1]), ['en', 'es', 'ar'])
    assert.match(page, /id="preview" hidden data-es="[^"]+" data-ar="[^"]+"/)
    for (const [tag] of page.matchAll(/<[^>]*\bdata-(?:es|ar)=[^>]+>/g)) {
      assert.match(tag, /data-es="[^"]+"/)
      assert.match(tag, /data-ar="[^"]*\p{Script=Arabic}[^"]*"/u)
    }
  }
})

test('localized display names keep device locale order and byte input preserves machine evidence', () => {
  const row = profiles.find(p => p.id === 'arm64-en-fr')
  const report = JSON.stringify(exportDemo('size', requiredLimit))
  for (const [locale, label, digits] of [
    ['en', 'English + French', '66396'],
    ['es-MX', 'Inglés + Francés', '66396'],
    ['ar-EG', 'الإنجليزية + الفرنسية', '٦٦٣٩٦'],
    ['ar', 'الإنجليزية + الفرنسية', '۶۶۳۹۶']
  ]) {
    assert.equal(translations(locale).language(row), label)
    assert.deepEqual(row.locales, ['en', 'fr'])
    const limit = readLimit(digits)
    assert.equal(limit, requiredLimit)
    assert.equal(JSON.stringify(exportDemo('size', limit)), report)
    assert.equal(check('budget', digits), 'correct')
  }
  assert.equal(check('budget', '٦٦٣٩٥'), 'low')
  assert.equal(check('budget', '٦٦٣٩٧'), 'high')
  for (const text of ['٦٦٬٣٩٦', '٦٦٣٩٦٫٠', '١٠٠٠٠١', '٠xFF', '٦٦\u202e٣٩٦']) {
    assert.equal(readLimit(text), null)
    assert.equal(check('budget', text), 'invalid')
  }
})

test('completion cards link to a fresh localized challenge without revealing answers', () => {
  const url = 'https://dattadhebe.github.io/reldoc/challenge/'
  for (const [locale, query, result, title, opening] of [
    ['en', '', '3 of 3 solved', 'Release challenge', 'I solved'],
    ['es-MX', '?lang=es', '3 de 3 resueltos', 'Reto de lanzamiento', 'He resuelto'],
    ['ar-EG', '?lang=ar', 'أكملت ٣ من ٣ خطوات', 'تحدّي الإصدار', 'أكملت']
  ]) {
    const card = completion(locale)
    assert.equal(card.url, url + query)
    assert.equal(card.result, result)
    assert.equal(card.title, title)
    assert.ok(card.message.startsWith(opening))
    assert.ok(card.message.endsWith('\n' + card.url))
    assert.doesNotMatch(card.message, /armv7|libvoice|66[., ]?396|٦٦[٬ ]?٣٩٦|playback|reproducción|تشغيل الصوت/i)
  }
  assert.equal(completion('unknown?debug=1').url, url)
})

test('Arabic card aligns its title on the right and preserves the LTR brand and URL', () => {
  const card = completion('ar')
  const printed = []
  const noop = () => {}
  drawCard({
    save: noop, restore: noop, beginPath: noop, moveTo: noop, lineTo: noop, fill: noop,
    stroke: noop, roundRect: noop, translate: noop, rotate: noop, quadraticCurveTo: noop,
    fillText (text) { printed.push([text, this.direction, this.textAlign]) }
  }, card)
  assert.deepEqual(printed, [
    ['RelDoc', 'ltr', 'right'], ['ANDROID', 'ltr', 'right'], [card.title, 'rtl', 'right'],
    ['٣/٣', 'ltr', 'right'], [card.url.slice('https://'.length), 'ltr', 'right']
  ])
})

test('challenge separates invalid answers, overly strict budgets and passing limits with slack', () => {
  for (const text of ['', '-1', '1.5', '1e4', '66396B', '100001', '  ']) {
    assert.equal(check('budget', text), 'invalid')
  }
  assert.equal(check('budget', '0'), 'low')
  assert.equal(check('budget', '66395'), 'low')
  assert.equal(check('budget', '66396'), 'correct')
  assert.equal(check('budget', '66397'), 'high')
  assert.equal(check('budget', '100000'), 'high')
})
