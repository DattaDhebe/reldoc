import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { corpus, digest, jsonl, label, readRows } from './corpus.mjs'
import { synthesize } from './fixtures.mjs'
import { observe } from './observe.mjs'
import { score } from './score.mjs'

const args = process.argv.slice(2)
const synthetic = args.length === 1 && args[0] === '--synthetic'
assert(!args.length || synthetic, 'Usage: node benchmarks/run.mjs [--synthetic]')
const out = synthetic ? 'target/benchmark-synthetic' : 'target/benchmark'
const bin = resolve(process.env.CARGO_TARGET_DIR || 'target', 'release',
  process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
const executable = digest(readFileSync(bin))
mkdirSync(out, { recursive: true })
const temp = mkdtempSync(resolve('target/reldoc-benchmark-'))
const files = new Map()
const tuples = new Set()
const builds = new Set()
const sources = Object.fromEntries([
  'benchmarks/fixtures.mjs', 'benchmarks/Reference.java', 'examples/android/Build.java',
  'benchmarks/corpus.mjs', 'benchmarks/labels.mjs', 'benchmarks/real.mjs', 'benchmarks/modules.mjs',
  'benchmarks/observe.mjs', 'benchmarks/run.mjs', 'benchmarks/score.mjs',
  'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml',
  ...readdirSync('src', { recursive: true }).filter(f => f.endsWith('.rs'))
    .map(f => 'src/' + f.replaceAll('\\', '/')).sort()
].map(file => [file, digest(readFileSync(file))]))

async function run ({ id, baseline, candidate, fix, policy, device, fault, reference }, work) {
  const hashes = {}
  function materialize (build, role, version) {
    if (typeof build === 'string') {
      if (!files.has(build)) files.set(build, digest(readFileSync(build)))
      hashes[role] = files.get(build)
      return build
    }
    if (version === 2 && fault === 'missing-build') return join(temp, 'absent.apk')
    const bytes = synthesize(build, version, version === 2 ? fault : undefined)
    hashes[role] = digest(bytes)
    const file = join(temp, hashes[role] + (build.modules ? '.aab' : '.apk'))
    if (!files.has(file)) {
      writeFileSync(file, bytes, { flag: 'wx' })
      files.set(file, hashes[role])
    }
    return file
  }
  const argv = [fix ? 'verify' : 'compare', materialize(baseline, 'baseline', 1),
    materialize(candidate, 'candidate', 2)]
  if (fix) argv.push(materialize(fix, 'fix', 3))
  if (!fault) {
    for (const hash of Object.values(hashes)) builds.add(hash)
    tuples.add(Object.values(hashes).join('/'))
  }
  function config (name, data, invalid) {
    const file = join(work, name + '.json')
    writeFileSync(file, invalid ? '{' : JSON.stringify(data))
    return file
  }
  argv.push('--format', 'json', '--policy', config('policy', policy, fault === 'malformed-policy'))
  if (device) argv.push('--devices', config('profile', device, fault === 'malformed-device'))
  if (fault === 'missing-java') argv.push('--java', join(temp, 'no-java.exe'))
  const proc = await new Promise((resolve, reject) => {
    execFile(bin, argv, {
      encoding: 'utf8', windowsHide: true, timeout: 180000, maxBuffer: 2 * 1024 * 1024
    }, (error, stdout, stderr) => {
      if (error && (error.killed || ![1, 2].includes(error.code))) reject(error)
      else resolve({ status: error?.code ?? 0, stdout, stderr })
    })
  })
  return observe({ id, device, policy, baseline, candidate, fix, fault, reference, hashes }, proc)
}

try {
  const realDir = join(temp, 'reference')
  if (!synthetic) mkdirSync(realDir)
  console.log('Checking frozen labels before running', bin, executable)
  const plans = corpus(synthetic ? undefined : realDir)
  const labels = readRows('benchmarks/v1/labels.jsonl').filter(row => !synthetic || row.origin === 'synthetic')
  assert.equal(plans.length, labels.length)
  plans.forEach((row, i) => assert.deepEqual(label(row), labels[i], 'Label drift ' + row.id))
  const predictions = new Array(plans.length)
  let completed = 0
  // Separate configuration files per worker. Keep Java concurrency bounded
  // independently of the lighter standalone CLI calls. Preserve label order.
  for (const [group, concurrency] of [['synthetic', 4], ['delivery', 2]]) {
    const tasks = plans.entries().filter(([, row]) => (row.origin === 'synthetic') === (group === 'synthetic'))
    async function worker () {
      const work = mkdtempSync(join(temp, 'worker-'))
      for (const [index, row] of tasks) {
        const prediction = await run(row, work)
        if (prediction.issues.length) console.warn(row.id, prediction.issues)
        predictions[index] = prediction
        completed++
        if (!(completed % 250) || row.origin !== 'synthetic') {
          console.log(completed, '/', plans.length, row.id, 'exit', prediction.exit)
        }
      }
    }
    const workers = await Promise.allSettled(Array.from({ length: concurrency }, worker))
    for (const w of workers) {
      if (w.status === 'rejected') throw w.reason
    }
  }
  assert.equal(digest(readFileSync(bin)), executable, 'Executable changed during benchmark')
  const summary = score(labels, predictions)
  const provenance = {
    executable, platform: process.platform, arch: process.arch, node: process.version,
    distinctArtifacts: builds.size, distinctBuildTuples: tuples.size, sources
  }
  if (!synthetic) {
    provenance.bundletool = digest(readFileSync(process.env.RELDOC_BUNDLETOOL))
  }
  writeFileSync(join(out, 'predictions.jsonl'), jsonl(predictions))
  for (const [name, value] of Object.entries({ summary, provenance })) {
    writeFileSync(join(out, name + '.json'), JSON.stringify(value, null, 2) + '\n')
  }
  console.log(out, summary.all, summary.gates, summary.mismatches.slice(0, 5))
  if (!summary.passed && !(synthetic && Object.entries(summary.gates)
    .every(([key, ok]) => key === 'realAndSynthetic' || ok))) process.exitCode = 1
} finally {
  rmSync(temp, { recursive: true, force: true })
}
