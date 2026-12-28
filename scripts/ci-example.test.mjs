// Run after cargo build --locked --release. The wrapper launches the real CLI.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import test from 'node:test'
import { synthesize } from '../benchmarks/fixtures.mjs'
import { measurement } from '../examples/ci/check.mjs'

const bin = process.env.RELDOC_TEST_BIN ?? resolve(process.env.CARGO_TARGET_DIR || 'target',
  'release', process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
const devices = resolve('examples/devices')
const arm = 'lib/armeabi-v7a/libvoice.so'

function demo (t) {
  const dir = mkdtempSync(join(tmpdir(), "ci-private '$ 日本 العربية-"))
  t.after(() => rmSync(dir, { recursive: true, force: true }))
  const result = spawnSync(bin, ['demo', '--out', dir], { encoding: 'utf8' })
  assert.ifError(result.error)
  assert.equal(result.status, 0, result.stderr)
  return {
    RELDOC: bin,
    BASELINE: join(dir, 'good.apk'),
    CANDIDATE: join(dir, 'broken.apk'),
    REBUILD: join(dir, 'fixed.apk'),
    POLICY: join(dir, 'policy.json'),
    DEVICES: devices,
    GITHUB_STEP_SUMMARY: join(dir, 'summary.md')
  }
}

function invoke (mode, inputs) {
  return spawnSync(process.execPath, ['examples/ci/check.mjs', mode], {
    env: { ...process.env, RELDOC_LOCALE: undefined, ...inputs }, encoding: 'utf8'
  })
}

function check (mode, inputs, expected, locale = 'en') {
  const result = invoke(mode, inputs)
  assert.ifError(result.error)
  assert.equal(result.status, expected, result.stderr)
  assert.equal(result.stdout + result.stderr, '')
  const summary = readFileSync(inputs.GITHUB_STEP_SUMMARY, 'utf8')
  const title = {
    en: mode + ' · CLI exit ',
    es: (mode === 'verify' ? 'verificación' : 'comparación') + ' · código de salida de la CLI ',
    ar: (mode === 'verify' ? 'التحقق' : 'المقارنة') + ' · رمز الخروج '
  }[locale]
  assert.ok(summary.startsWith('## RelDoc ' + title + expected), summary)
  assert.ok(summary.includes('"$RELDOC" verify "$BASELINE" "$CANDIDATE" "$REBUILD" --devices "$DEVICES" --policy "$POLICY" --locale ' + locale + '\n'))
  assert.doesNotMatch(summary, /ci-private|\.apk|\.p12|\.keystore|META-INF|\.RSA|[a-f0-9]{64}|[\u0000-\u0009\u061c\u200e\u200f\u2028-\u202e]/iu)
  // Only balanced output isolates around inline code are expected in Arabic.
  const prose = locale === 'ar' ? summary.replace(/\u2066`[^`\n\u2066-\u2069]+`\u2069/gu, '') : summary
  assert.doesNotMatch(prose, /[\u2066-\u2069]/u)
  assert.ok(!summary.includes(devices) && !summary.includes(bin))
  return summary
}

function translated (mode, inputs, expected, locale, tag = locale) {
  return check(mode, {
    ...inputs, RELDOC_LOCALE: tag, GITHUB_STEP_SUMMARY: inputs.GITHUB_STEP_SUMMARY + '.' + mode + '.' + locale
  }, expected, locale)
}

test('P clean candidate passes with device coverage', t => {
  const env = demo(t)
  env.CANDIDATE = env.REBUILD
  const summary = check('compare', env, 0)
  assert.match(summary, /Simulated inputs.*4 supported · 0 unsupported · 0 unknown/)
  const es = translated('compare', env, 0, 'es')
  const ar = translated('compare', env, 0, 'ar')
  assert.match(es, /Datos simulados.*4 compatibles · 0 incompatibles · 0 desconocidos/)
  assert.match(ar, /مدخلات محاكاة.*الأجهزة المدعومة 4 · غير المدعومة 0 · غير المؤكدة 0/)
  for (const text of [summary, es, ar]) assert.doesNotMatch(text, /NATIVE_MISSING/)
})

test('P missing ARMv7 library fails after recording its profile and path', t => {
  const summary = check('compare', demo(t), 1)
  assert.match(summary, /armv7-es.*NATIVE_MISSING.*missing/)
  assert.ok(summary.includes(arm))
})

test('P repaired APK verifies against the original baseline and candidate', t => {
  const summary = check('verify', demo(t), 0)
  assert.match(summary, /armv7-es.*NATIVE_MISSING.*resolved.*restored/)
  assert.ok(summary.includes(arm))
})

test('P Spanish failure and repair preserve the device, rule, path and exits', t => {
  const env = demo(t)
  const failure = check('compare', { ...env, RELDOC_LOCALE: 'es-MX' }, 1, 'es')
  assert.match(failure, /Detén la publicación/)
  assert.match(failure, /Datos simulados.*4 compatibles/)
  assert.match(failure, /Perfil.*Regla.*Estado.*Pruebas/)
  assert.match(failure, /armv7-es.*NATIVE_MISSING.*ausente/)
  const fixed = check('verify', {
    ...env, RELDOC_LOCALE: 'ES_ar', GITHUB_STEP_SUMMARY: env.GITHUB_STEP_SUMMARY + '.fixed'
  }, 0, 'es')
  assert.match(fixed, /Se superaron las comprobaciones/)
  assert.match(fixed, /armv7-es.*NATIVE_MISSING.*resuelto.*restaurada/)
  for (const summary of [failure, fixed]) {
    assert.ok(summary.includes(arm))
    assert.match(summary, /Verifica la corrección/)
    assert.doesNotMatch(summary, /CLI exit|restored|missing|es-MX|ES_ar/)
  }
})

test('P Arabic regional tags keep the ARMv7 evidence and a copyable Bash command', t => {
  const env = demo(t)
  const failure = translated('compare', env, 1, 'ar', 'ar-EG')
  assert.match(failure, /أوقف النشر/)
  assert.match(failure, /ملف الجهاز.*القاعدة.*الحالة.*الأدلة/)
  assert.match(failure, /armv7-es.*NATIVE_MISSING.*خطأ.*مفقودة/)
  const fixed = translated('verify', env, 0, 'ar', 'AR_sa')
  assert.match(fixed, /نجحت الفحوص المطلوبة/)
  assert.match(fixed, /armv7-es.*NATIVE_MISSING.*تم حلها.*تمت استعادتها/)
  for (const summary of [failure, fixed]) {
    assert.ok(summary.includes('\u2066`' + arm + '`\u2069'))
    assert.match(summary, /تحقّق من الإصدار المصحح/)
    assert.doesNotMatch(summary, /CLI exit|restored|missing|ar-EG|AR_sa/)
    const command = summary.split('```sh\n')[1].split('\n```')[0]
    assert.match(command, /^[\x20-\x7e]+ --locale ar$/)
  }
})

test('P language fallback never inserts untrusted locale text in the command', t => {
  const env = demo(t)
  const original = check('compare', env, 1)
  const fallback = check('compare', {
    ...env, RELDOC_LOCALE: 'est-EE', GITHUB_STEP_SUMMARY: env.GITHUB_STEP_SUMMARY + '.fallback'
  }, 1)
  assert.equal(fallback, original)
  assert.equal(translated('compare', env, 1, 'en', 'arbitrary'), original)
  env.CANDIDATE += '.keystore'
  env.GITHUB_STEP_SUMMARY += '.invalid'
  const invalid = check('compare', { ...env, RELDOC_LOCALE: 'es-$(private)\n```' }, 2, 'es')
  assert.match(invalid, /No hay un informe v1 válido/)
  assert.doesNotMatch(invalid, /private/)
  const ar = translated('compare', env, 2, 'ar', 'AR_$(private)\n```')
  assert.match(ar, /لا يوجد تقرير صالح/)
  assert.doesNotMatch(ar, /private/)
})

test('P a different selected ABI leaves the original file unverified, not a current blocker', t => {
  const env = demo(t)
  const device = JSON.parse(readFileSync(join(devices, 'armv7-es.json'), 'utf8'))
  env.DEVICES = join(dirname(env.POLICY), 'dual.json')
  writeFileSync(env.DEVICES, JSON.stringify({ ...device, supportedAbis: ['armeabi-v7a', 'arm64-v8a'] }))
  writeFileSync(env.REBUILD, synthesize({
    package: 'org.example.reldoc', minSdk: 23, files: ['lib/arm64-v8a/libvoice.so']
  }, 3))
  const summary = check('verify', env, 2)
  assert.match(summary, /dual.*NATIVE_MISSING.*unverified.*missing in candidate, unverified in rebuild/)
  assert.ok(summary.includes(arm))
  assert.doesNotMatch(summary, /Confirmed blockers|restored/)
  const ar = translated('verify', env, 2, 'ar')
  assert.match(ar, /dual.*NATIVE_MISSING.*لم يتم التحقق منها.*كانت مفقودة في الإصدار المرشح/)
  assert.ok(ar.includes(arm))
  assert.doesNotMatch(ar, /مشكلات مؤكدة|تمت استعادتها/)
})

test('P persistent support loss uses the reason from the rebuild', t => {
  const env = demo(t)
  env.DEVICES = join(devices, 'armv7-es.json')
  writeFileSync(env.CANDIDATE, synthesize({ package: 'org.example.reldoc', minSdk: 29, files: [arm] }, 2))
  writeFileSync(env.REBUILD, synthesize({
    package: 'org.example.reldoc', minSdk: 23, files: ['lib/arm64-v8a/libvoice.so']
  }, 3))
  const summary = check('verify', { ...env, RELDOC_LOCALE: 'es' }, 1, 'es')
  assert.match(summary, /armv7-es.*SUPPORT_LOST.*persistente.*Ninguna ABI nativa compatible/)
  assert.doesNotMatch(summary, /minSdk 29/)
  const ar = translated('verify', env, 1, 'ar')
  assert.match(ar, /armv7-es.*SUPPORT_LOST.*لا تزال قائمة.*لا توجد معمارية ABI/)
  assert.doesNotMatch(ar, /minSdk 29/)
})

test('P rebuilding without candidate-only support names the original ABI', t => {
  const env = demo(t)
  env.DEVICES = join(devices, 'armv7-es.json')
  const excluded = { package: 'org.example.reldoc', minSdk: 23, files: ['lib/arm64-v8a/libvoice.so'] }
  writeFileSync(env.BASELINE, synthesize(excluded, 1))
  writeFileSync(env.REBUILD, synthesize(excluded, 3))
  const result = check('verify', env, 1)
  assert.match(result, /SUPPORT_LOST.*Only the candidate supported .*armeabi-v7a/)
  assert.match(result, /NATIVE_MISSING.*unverified/)
  assert.match(translated('verify', env, 1, 'ar'), /SUPPORT_LOST.*الإصدار المرشح وحده كان يدعم.*armeabi-v7a/)
})

test('P restored ARMv7 with a new x86-64 support loss still fails', t => {
  const env = demo(t)
  writeFileSync(env.REBUILD, synthesize({
    package: 'org.example.reldoc', minSdk: 23,
    files: [arm, 'lib/arm64-v8a/libvoice.so', 'META-INF/fixture.RSA']
  }, 3))
  const summary = check('verify', env, 1)
  assert.match(summary, /armv7-es.*NATIVE_MISSING.*resolved/)
  assert.match(summary, /x86_64-ja.*SUPPORT_LOST.*newly_introduced.*No matching native ABI/)
  const es = translated('verify', env, 1, 'es')
  const ar = translated('verify', env, 1, 'ar')
  assert.match(es, /x86_64-ja.*SUPPORT_LOST.*nuevo.*Ninguna ABI nativa compatible/)
  assert.match(ar, /x86_64-ja.*SUPPORT_LOST.*جديدة.*لا توجد معمارية ABI/)
  for (const text of [summary, es, ar]) {
    assert.ok(text.indexOf('SUPPORT_LOST') < text.indexOf('NATIVE_MISSING'))
    assert.ok(text.includes(arm))
  }
})

test('P Arabic budget comparisons keep the inequality in one LTR run and the unit outside', () => {
  const value = 'get-size total: 66396 bytes > 65536 bytes'
  assert.equal(measurement(value, 'ar'), '\u2066`get-size total: 66396 > 65536`\u2069 بايت')
  for (const locale of ['en', 'es']) assert.equal(measurement(value, locale), '`' + value + '`')
  assert.equal(measurement('minSdk 23 > SDK 22', 'ar'), '\u2066`minSdk 23 > SDK 22`\u2069')
  assert.equal(measurement(value + ' `unsafe`', 'ar'), undefined)
})

test('P incomplete budget check preserves the confirmed blocker and returns 2', t => {
  const env = demo(t)
  const policy = JSON.parse(readFileSync(env.POLICY, 'utf8'))
  writeFileSync(env.POLICY, JSON.stringify({ ...policy, max_download_growth_bytes: 0 }))
  const summary = check('compare', env, 2)
  assert.match(summary, /Confirmed blockers remain/)
  assert.match(summary, /EVIDENCE_MISSING.*Budget needs two AABs/)
  assert.match(summary, /armv7-es.*NATIVE_MISSING/)
  assert.ok(summary.includes(arm))
  const verify = check('verify', {
    ...env, REBUILD: env.CANDIDATE, RELDOC_LOCALE: 'es', GITHUB_STEP_SUMMARY: env.GITHUB_STEP_SUMMARY + '.es'
  }, 2, 'es')
  assert.match(verify, /Quedan bloqueos confirmados/)
  assert.match(verify, /armv7-es.*NATIVE_MISSING.*persistente.*ausente/)
  assert.match(verify, /EVIDENCE_MISSING.*sin verificar.*dos AAB/)
  assert.ok(verify.indexOf('NATIVE_MISSING') < verify.indexOf('EVIDENCE_MISSING'))
  const ar = translated('verify', { ...env, REBUILD: env.CANDIDATE }, 2, 'ar')
  assert.match(ar, /مشكلات مؤكدة تمنع النشر/)
  assert.match(ar, /armv7-es.*NATIVE_MISSING.*لا تزال قائمة.*مفقودة/)
  assert.match(ar, /EVIDENCE_MISSING.*لم يتم التحقق منها.*AAB/)
  assert.ok(ar.indexOf('NATIVE_MISSING') < ar.indexOf('EVIDENCE_MISSING'))
})

test('P distinguish an incompatible required device from an absent profile', t => {
  const env = demo(t)
  env.DEVICES = join(dirname(env.POLICY), 'older.json')
  const device = JSON.parse(readFileSync(join(devices, 'armv7-es.json'), 'utf8'))
  writeFileSync(env.DEVICES, JSON.stringify({ ...device, sdkVersion: 22 }))
  writeFileSync(env.POLICY, JSON.stringify({ schema_version: 1, required_profiles: ['older', 'absent'] }))
  const summary = check('compare', env, 2)
  assert.match(summary, /1 unsupported · 1 unknown/)
  assert.match(summary, /older.*PROFILE_UNSUPPORTED.*minSdk 23 > SDK 22/)
  assert.match(summary, /absent.*EVIDENCE_MISSING.*device JSON/)
  const ar = translated('compare', env, 2, 'ar')
  assert.match(ar, /غير المدعومة 1 · غير المؤكدة 1/)
  assert.match(ar, /older.*PROFILE_UNSUPPORTED.*minSdk 23 > SDK 22/)
  assert.match(ar, /absent.*EVIDENCE_MISSING.*غير مؤكد.*ملف JSON/)
})

test('P invalid private input has no JSON and still records the exit', t => {
  const env = demo(t)
  env.CANDIDATE += '.keystore'
  assert.match(check('compare', env, 2), /No usable v1 report/)
})

test('P failed summary write blocks a clean run and keeps existing CLI failures', t => {
  const env = demo(t)
  env.GITHUB_STEP_SUMMARY = dirname(env.POLICY)
  assert.equal(invoke('compare', env).status, 1)
  assert.equal(invoke('verify', env).status, 2)
  assert.equal(invoke('compare', { ...env, POLICY: env.POLICY + '.absent' }).status, 2)
  const ar = invoke('verify', { ...env, RELDOC_LOCALE: 'ar' })
  assert.equal(ar.status, 2)
  assert.match(ar.stderr, /تعذّرت كتابة ملخص RelDoc/)
})

test('P example pins tools, reads the checkout and lets the check determine step status', () => {
  const workflow = readFileSync('examples/ci/release.yml', 'utf8')
  assert.match(workflow, /^permissions:\s+contents: read\s+jobs:/m)
  assert.match(workflow, /persist-credentials: false/)
  assert.match(workflow, /options: \[en, es, ar\]/)
  assert.ok(workflow.includes('RELDOC_LOCALE: ${{ inputs.locale }}'))
  const actions = workflow.match(/uses: .+/g)
  assert.ok(actions.length >= 2)
  for (const action of actions) assert.match(action, /@[0-9a-f]{40} /)
  assert.match(workflow, /node-version: '\d+\.\d+\.\d+'/)
  assert.match(workflow, /cargo \+\d+\.\d+\.\d+ build --frozen --release/)
  assert.doesNotMatch(workflow, /continue-on-error|upload-artifact|\|\| true|: write/)
  assert.ok(workflow.trimEnd().endsWith('run: node "$RELDOC_ROOT/examples/ci/check.mjs" "$MODE"'))
})

test('P hide Markdown and formatting controls in profile names, keep ordinary Unicode', t => {
  const env = demo(t)
  const original = join(devices, 'armv7-es.json')
  const name = '試験 café العربية'
  env.DEVICES = join(dirname(env.POLICY), name + '.json')
  copyFileSync(original, env.DEVICES)
  assert.ok(check('compare', env, 1).includes(name))
  assert.ok(translated('compare', env, 1, 'ar').includes('\u2066`' + name + '`\u2069'))
  env.DEVICES = join(dirname(env.POLICY), '`![image](private)\u2028@mention.json')
  copyFileSync(original, env.DEVICES)
  env.GITHUB_STEP_SUMMARY += '.unsafe'
  const summary = check('compare', env, 1)
  assert.doesNotMatch(summary, /image|mention/)
  assert.match(summary, /hidden.*NATIVE_MISSING/)
  const ar = translated('compare', env, 1, 'ar')
  assert.doesNotMatch(ar, /image|mention/)
  assert.match(ar, /مخفي.*NATIVE_MISSING/)
})
