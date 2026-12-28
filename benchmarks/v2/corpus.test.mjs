import assert from 'node:assert/strict'
import test from 'node:test'
import { synthesize } from '../fixtures.mjs'
import { dropLibrary, plan, profiles } from './corpus.mjs'
import { audit, read, rows } from './freeze.mjs'
import { catalog, checkFile, digest, validate } from './provision.mjs'

// Only frozen text records and inert, in-memory ZIPs. No provisioned app,
// reference subprocess, analyzer binary or prediction file is needed.
test('the reviewed freeze regenerates byte-for-byte and counts release pairs separately from cases', () => {
  assert.equal(digest(read('freeze.json')), 'a5d0324cc207b0ace763a974d2a2923c2747d37eb7f0dcd7a0e3a9fe8f94b74b')
  const { cases, labels, apks } = audit()
  assert.deepEqual(cases, rows('cases.jsonl'))
  assert.deepEqual(labels, rows('labels.jsonl'))
  assert.deepEqual(labels.map(row => row.id), cases.map(row => row.id))
  assert.equal(Object.keys(apks).length, 33)
  assert.equal(new Set(cases.map(c => c.id)).size, 123)
  assert.equal(new Set(cases.map(c => c.profile)).size, 5)
  const { upstream, modified, generated } = Object.groupBy(cases, c => c.origin)
  assert.deepEqual([upstream.length, modified.length, generated.length], [107, 8, 8])
  assert.equal(new Set(upstream.map(c => c.project)).size, 7)
  assert.equal(new Set(upstream.map(c => c.pair)).size, 14)
})

test('audit rejects an in-memory change to a pinned release even with a well-formed digest', () => {
  const release = catalog.projects[0].versions[0]
  const original = release.sha256
  try {
    release.sha256 = '0'.repeat(64)
    assert.throws(audit, { code: 'ERR_ASSERTION' })
  } finally {
    release.sha256 = original
  }
  assert.doesNotThrow(audit)
})

test('case inputs exclude label fields and preserve the original pair for every real-project verification', () => {
  const cases = plan()
  const fields = new Set(['id', 'project', 'pair', 'origin', 'split', 'profile', 'policy',
    'baseline', 'candidate', 'fix', 'missingProfile'])
  for (const c of cases) {
    assert.deepEqual(Object.keys(c).filter(k => !fields.has(k)), [], c.id)
    assert(Object.hasOwn(profiles, c.profile), c.id)
    assert(Object.keys(c.policy).every(k => ['schema_version', 'flutter', 'required_profiles', 'libraries'].includes(k)), c.id)
    if (c.fix && c.origin !== 'generated') {
      const original = cases.find(other => !other.fix && other.baseline === c.baseline &&
        other.candidate === c.candidate && other.profile === c.profile && other.pair === c.pair)
      assert.deepEqual(original?.policy, c.policy, c.id)
    }
  }
})

test('whole projects, original release IDs and APK hashes remain disjoint across splits', () => {
  const { cases, apks } = audit()
  const hashes = { development: new Set(), 'held-out': new Set() }
  const projects = new Map(catalog.projects.map(p => [p.id, p]))
  for (const c of cases) {
    const inputs = [c.baseline, c.candidate, ...(c.fix ? [c.fix] : [])]
    for (const id of inputs) {
      assert.match(apks[id], /^[a-f0-9]{64}$/)
      hashes[c.split].add(apks[id])
    }
    if (c.origin === 'generated') {
      assert.equal(c.split, 'development')
      assert(!projects.has(c.project))
      continue
    }
    const p = projects.get(c.project)
    assert.equal(c.split, p.split, c.id)
    const originals = inputs.map(id => id.replace(/-no-(app|engine)$/, ''))
    for (const id of originals) assert(p.versions.some(v => v.id === id), c.id)
    assert.equal(c.pair, originals.slice(0, 2).join('/'), c.id)
    assert.equal(c.origin === 'modified', inputs.some((id, i) => id !== originals[i]), c.id)
  }
  assert.equal(hashes.development.intersection(hashes['held-out']).size, 0)
  assert.equal(cases.filter(c => c.split === 'held-out').length, 35)
})

test('source pins bind the repository, tag, filename, size bound and full digest', () => {
  const project = { repo: 'owner/sample' }
  const spec = {
    id: 'sample-1', tag: 'v1.2.3', sha256: 'a'.repeat(64), bytes: 1,
    url: 'https://github.com/owner/sample/releases/download/v1.2.3/release.apk'
  }
  validate(project, spec)
  for (const patch of [
    { id: '../sample-1' }, { tag: 'latest' }, { sha256: 'a'.repeat(63) }, { sha256: 'z'.repeat(64) },
    { bytes: 0 }, { bytes: 1.5 }, { bytes: 150 * 1024 * 1024 + 1 },
    { url: spec.url.replace('https:', 'http:') }, { url: spec.url.replace('owner', 'other') },
    { url: spec.url.replace('v1.2.3', 'v1.2.4') }, { url: spec.url.replace('release.apk', '../other.apk') },
    { url: spec.url + '?extra' }, { url: spec.url + '.zip' }
  ]) assert.throws(() => validate(project, { ...spec, ...patch }), { code: 'ERR_ASSERTION' })
})

test('file validation distinguishes the wrong size from a digest mismatch at the correct size', () => {
  const file = new URL('./profiles.json', import.meta.url)
  const bytes = Buffer.byteLength(read('profiles.json'))
  const spec = { id: 'profiles', bytes, sha256: JSON.parse(read('freeze.json')).inputs['profiles.json'] }
  checkFile(file, spec)
  assert.throws(() => checkFile(file, { ...spec, bytes: bytes + 1 }), /Wrong size/)
  assert.throws(() => checkFile(file, { ...spec, sha256: '0'.repeat(64) }), /SHA-256 mismatch/)
})

const files = ['lib/arm64-v8a/libapp.so', 'lib/arm64-v8a/libflutter.so', 'lib/x86_64/libapp.so']
const archive = (entries = files, fault) => synthesize({ minSdk: 23, files: entries }, 1, fault)

test('dropping exactly one path preserves other ABIs, retained bytes, offsets and the original archive', () => {
  const source = archive()
  for (const path of files) {
    const copy = dropLibrary(source, path)
    assert.deepEqual(copy, archive(files.filter(f => f !== path)))
    assert.deepEqual(source, archive())
    assert.throws(() => dropLibrary(copy, path), /Expected exactly one/)
  }
})

test('ambiguous entries, unsupported layouts and truncated ZIPs fail closed', () => {
  assert.throws(() => dropLibrary(archive(files, 'duplicate-zip'), 'AndroidManifest.xml'), /Expected exactly one/)
  assert.throws(() => dropLibrary(archive(files, 'truncated'), files[0]))
  const split = archive()
  split.writeUInt16LE(1, split.length - 22 + 4)
  assert.throws(() => dropLibrary(split, files[0]), { code: 'ERR_ASSERTION' })
  const descriptor = archive()
  const record = descriptor.lastIndexOf(files[0]) - 46
  assert.equal(descriptor.readUInt32LE(record), 0x02014b50)
  descriptor.writeUInt16LE(descriptor.readUInt16LE(record + 8) | 8, record + 8)
  assert.throws(() => dropLibrary(descriptor, files[0]), /Data descriptors out of scope/)
})
