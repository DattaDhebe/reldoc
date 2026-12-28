// Run from the repository root on 64-bit Windows. Benchmark inputs are public samples.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { cpus, totalmem, release, arch } from 'node:os'
import { resolve, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const [label, path, android, alternate] = process.argv.slice(2)
assert.equal(process.platform, 'win32', 'This runner measures Windows job commit. See docs/performance.md.')
assert.ok(path && android && /^[a-zA-Z0-9_-]+$/.test(label), 'Usage: node benchmarks/performance/run.mjs LABEL BINARY SAMPLE_DIR [ALTERNATE_BINARY]')
const bin = resolve(path)
const dir = resolve('target/performance', label)
const policy = resolve('examples/android/policy.json')
const get = file => readFileSync(file, 'utf8')
const sha = file => createHash('sha256').update(readFileSync(file)).digest('hex')
const version = (exe, arg) => execFileSync(exe, [arg], { encoding: 'utf8' }).split(/\r?\n/)[0]
const write = (file, data) => writeFileSync(file, JSON.stringify(data, null, 2) + '\n')
const aab = ['good', 'broken'].map(name => resolve(android, name + '.aab'))
const templates = ['armv7-es', 'arm64-ar', 'arm64-en-fr', 'x86_64-ja'].map(name => JSON.parse(get('examples/devices/' + name + '.json')))
const meta = {
  version: version(bin, '--version'), binary: sha(bin), aab: aab.map(sha), policy: sha(policy),
  java: version(process.env.RELDOC_JAVA, '--version'), jar: sha(process.env.RELDOC_BUNDLETOOL),
  os: 'Windows ' + release(), arch: arch(), cpu: cpus()[0].model.trim(),
  logicalCpus: cpus().length, ramBytes: totalmem(), node: process.version
}
mkdirSync(resolve('target/performance'), { recursive: true })
mkdirSync(dir) // never mix in an earlier run
const runs = []
function add (mode, count, files, specs, expected, warm) {
  const args = ['compare', ...files, '--policy', policy, '--format', 'json']
  if (specs) args.push('--devices', specs)
  for (let sample = 0; sample <= warm; ++sample) {
    runs.push({
      mode, profiles: count, phase: sample ? 'warm' : 'cold', sample, expected,
      report: join(dir, [mode, count, sample].join('-') + '.json'),
      args: args.map(s => '"' + s + '"').join(' ')
    })
  }
}
const profiles = {}
for (const count of [1, 4, 16, 64]) {
  const sub = join(dir, 'devices-' + count)
  mkdirSync(sub)
  for (let i = 0; i < count; ++i) {
    const d = { ...templates[i % 4] }
    d.screenDensity += 10 * Math.floor(i / 4)
    write(join(sub, 'profile-' + String(i).padStart(2, '0') + '.json'), d)
  }
  profiles[count] = sub
}
const plan = join(dir, 'plan.json')
const monitor = fileURLToPath(new URL('./windows.ps1', import.meta.url))
function measure (dir, bin, runs) {
  write(plan, { bin, samples: join(dir, 'samples.jsonl'), runs })
  execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-File', monitor, plan], { stdio: 'inherit' })
}
if (alternate) {
  // Independent same-host cross-check. Reverse the order of every other pair.
  add('delivery', 16, aab, profiles[16], 1, 3)
  const builds = [bin, resolve(alternate)].map((exe, i) => {
    const sub = join(dir, i ? 'after' : 'before')
    mkdirSync(sub)
    write(join(sub, 'machine.json'), { ...meta, version: version(exe, '--version'), binary: sha(exe) })
    return { sub, exe }
  })
  for (const job of runs) {
    for (const i of job.sample % 2 ? [1, 0] : [0, 1]) {
      const { sub, exe } = builds[i]
      console.log('Pair', job.sample, i ? 'after' : 'before')
      measure(sub, exe, [{ ...job, report: join(sub, 'delivery-16-' + job.sample + '.json') }])
    }
  }
} else {
  write(join(dir, 'machine.json'), meta)
  const apkDir = join(dir, 'apk')
  execFileSync(bin, ['demo', '--out', apkDir])
  const apk = ['good', 'broken'].map(name => join(apkDir, name + '.apk'))
  // AAB archive-only has no profile dimension. Measure it separately once.
  add('archive', 0, aab, null, 1, 3)
  for (const n of [1, 4, 16, 64]) add('apk', n, apk, profiles[n], 1, 3)
  for (const n of [1, 4, 16, 64]) add('delivery', n, aab, profiles[n], 1, n === 16 ? 3 : 1)
  measure(dir, bin, runs)
}
