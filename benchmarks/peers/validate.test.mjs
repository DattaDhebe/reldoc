import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { median, validate, validateArchives } from './validate.mjs'

const json = path => JSON.parse(readFileSync('benchmarks/peers/v1/' + path + '.json', 'utf8'))
const archives = json('archives')

test('both batches match every recorded peer and all seven archive-only checks', () => {
  for (const batch of ['run-1', 'run-2']) {
    const evidence = json(batch)
    const { bundletool, diffuse, apkeditor } = validate(evidence)
    assert.deepEqual([bundletool, diffuse, apkeditor], [16, 7, 24])
    validateArchives(evidence, archives)
  }
})
test('a duplicated delivery cannot replace a different profile or build', () => {
  const data = json('run-1')
  data.devices[3] = data.devices[0]
  assert.throws(() => validate(data))
})
test('a one-byte error, omitted native library or wrong module fails comparison', () => {
  for (const corrupt of [
    d => { d.devices[0].bundletool.min++ },
    d => { d.devices[0].apkeditor = d.devices[0].apkeditor.filter(s => !s.endsWith('libvoice.so')) },
    d => { d.flutter[3].diffuse.removed.pop() },
    d => { d.aab[0].missing[0] = 'other/lib/armeabi-v7a/libvoice.so' }
  ]) {
    const data = json('run-1')
    corrupt(data)
    assert.throws(() => validate(data))
  }
})
test('device-aware results cannot substitute for missing archive evidence', () => {
  const data = json('run-2')
  assert.throws(() => validateArchives(data, archives.slice(1)))
  const wrong = structuredClone(archives)
  wrong[0].candidate = wrong[0].baseline
  assert.throws(() => validateArchives(data, wrong))
})
test('median uses both central samples and rejects partial or invalid batches', () => {
  const times = Array.from({ length: 12 }, (_, i) => 12 - i)
  assert.equal(median(times), 6.5)
  assert.throws(() => median(times.slice(1)))
  times[1] = 0
  assert.throws(() => median(times))
})
