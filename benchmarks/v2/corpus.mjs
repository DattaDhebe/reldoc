// Predeclared cases. No predictions or label information is used to select inputs.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { synthesize } from '../fixtures.mjs'
import { catalog, originals, digest } from './provision.mjs'

const device = name => JSON.parse(readFileSync('examples/devices/' + name + '.json'))
export const profiles = {
  'arm64-ar': device('arm64-ar'),
  'armv7-es': device('armv7-es'),
  'x86_64-ja': device('x86_64-ja'),
  'arm64-api21': { ...device('arm64-ar'), sdkVersion: 21 },
  'arm64-api24': { ...device('arm64-ar'), sdkVersion: 24 }
}

export function plan () {
  const rows = []
  const arm = 'arm64-ar'
  const x86 = 'x86_64-ja'
  for (const { id, split, flutter, versions } of catalog.projects) {
    const [a, b, c] = versions.map(v => v.id)
    const policy = flutter ? { schema_version: 1, flutter } : { schema_version: 1 }
    const common = { project: id, split, origin: 'upstream', policy }
    for (const profile of Object.keys(profiles)) {
      const add = (step, baseline, candidate, fix) => rows.push({
        ...common, id: [id, step, profile].join('-'), pair: baseline + '/' + candidate,
        profile, baseline, candidate, ...(fix ? { fix } : {})
      })
      add('12', a, b)
      add('23', b, c)
      add('123', a, b, c)
    }
    if (!flutter) continue
    rows.push({ ...common, id: id + '-required-x86', pair: a + '/' + b, profile: x86,
      baseline: a, candidate: b, policy: { ...policy, required_profiles: [x86] } })
    const dropped = { ...common, pair: a + '/' + b, origin: 'modified',
      profile: arm, baseline: a, candidate: b + '-no-app' }
    rows.push({ ...dropped, id: id + '-drop' })
    for (const [name, fix] of [['restore', c], ['repeat', c + '-no-app'], ['other', c + '-no-engine']]) {
      rows.push({ ...dropped, id: id + '-' + name, fix })
    }
  }
  const rule = { schema_version: 1, libraries: [{ module: 'base', name: 'libvoice.so', required: true }] }
  const generated = { project: 'fixture', split: 'development', origin: 'generated',
    profile: arm, baseline: 'start', candidate: 'missing', policy: rule }
  for (const [id, options] of Object.entries({
    missing: {}, repair: { fix: 'repair' }, persistent: { fix: 'repeat' },
    lost: { fix: 'lost' }, newly: { candidate: 'intact', fix: 'repeat' },
    absent: { candidate: 'intact', missingProfile: true, policy: { ...rule, required_profiles: [arm] } },
    mandatory: { candidate: 'intact', profile: x86, policy: { ...rule, required_profiles: [x86] } },
    optional: { candidate: 'intact', profile: x86 }
  })) {
    const row = { ...generated, id: 'fixture-' + id, ...options }
    rows.push({ ...row, pair: row.baseline + '/' + row.candidate })
  }
  return rows
}

// Only for the pinned, classic single-disk ZIPs. Remove both the local bytes
// and central record without recompressing the retained entries. Never install
// these copies. Any APK signing data remaining in them is invalid.
export function dropLibrary (input, path) {
  const eocd = input.length - 22
  assert.equal(input.readUInt32LE(eocd), 0x06054b50)
  assert.equal(input.readUInt16LE(eocd + 20), 0)
  assert.equal(input.readUInt32LE(eocd + 4), 0)
  const count = input.readUInt16LE(eocd + 10)
  assert.equal(count, input.readUInt16LE(eocd + 8))
  const start = input.readUInt32LE(eocd + 16)
  assert.equal(start + input.readUInt32LE(eocd + 12), eocd)
  let offset = start
  const entries = Array.from({ length: count }, () => {
    assert.equal(input.readUInt32LE(offset), 0x02014b50)
    const endName = offset + 46 + input.readUInt16LE(offset + 28)
    const end = endName + input.readUInt16LE(offset + 30) + input.readUInt16LE(offset + 32)
    const bytes = Buffer.from(input.subarray(offset, end))
    const name = input.toString('utf8', offset + 46, endName)
    offset = end
    return { bytes, name, pos: bytes.readUInt32LE(42) }
  })
  assert.equal(offset, eocd)
  const targets = entries.filter(e => e.name === path)
  assert.equal(targets.length, 1, 'Expected exactly one ' + path)
  const [{ pos, bytes }] = targets
  assert.equal(input.readUInt32LE(pos), 0x04034b50)
  const header = 30 + input.readUInt16LE(pos + 26) + input.readUInt16LE(pos + 28)
  assert.equal(input.toString('utf8', pos + 30, pos + 30 + input.readUInt16LE(pos + 26)), path)
  const end = pos + header + bytes.readUInt32LE(20)
  assert.ok(end <= start)
  assert.equal(bytes.readUInt16LE(8) & 8, 0, 'Data descriptors out of scope')
  const removed = end - pos
  const kept = entries.filter(e => e.name !== path).map(e => {
    if (e.pos > pos) {
      assert.ok(e.pos >= end)
      e.bytes.writeUInt32LE(e.pos - removed, 42)
    }
    return e.bytes
  })
  const tail = Buffer.from(input.subarray(eocd))
  tail.writeUInt16LE(count - 1, 8)
  tail.writeUInt16LE(count - 1, 10)
  tail.writeUInt32LE(eocd - start - bytes.length, 12)
  tail.writeUInt32LE(start - removed, 16)
  return Buffer.concat([input.subarray(0, pos), input.subarray(end, start), ...kept, tail])
}

export function materialize (dir, projects = catalog.projects) {
  const files = originals(projects)
  function put (id, data) {
    files[id] = join(dir, id + '.apk')
    writeFileSync(files[id], data, { flag: 'wx' })
  }
  for (const p of projects.filter(p => p.flutter)) {
    for (const { id } of p.versions.slice(1)) {
      const apk = readFileSync(files[id])
      put(id + '-no-app', dropLibrary(apk, 'lib/arm64-v8a/libapp.so'))
      if (id.endsWith('-3')) put(id + '-no-engine', dropLibrary(apk, 'lib/arm64-v8a/libflutter.so'))
    }
  }
  for (const [id, version] of Object.entries({ start: 1, missing: 2, intact: 2, repeat: 3, repair: 3, lost: 3 })) {
    const abi = id === 'lost' ? 'armeabi-v7a' : 'arm64-v8a'
    const names = ['missing', 'repeat'].includes(id) ? ['core'] : ['core', 'voice']
    put(id, synthesize({ package: 'org.example.reldoc', minSdk: 23,
      files: names.map(name => 'lib/' + abi + '/lib' + name + '.so') }, version))
  }
  return files
}

export const hashes = files => Object.fromEntries(Object.entries(files).map(([id, path]) => [id, digest(readFileSync(path))]))
export const json = value => JSON.stringify(value, null, 2) + '\n'
export const lines = rows => rows.map(r => JSON.stringify(r) + '\n').join('')
