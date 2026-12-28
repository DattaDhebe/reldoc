// One-time pre-prediction freeze. No analyzer binary is needed or invoked.
import assert from 'node:assert/strict'
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { hashes, json, lines, materialize, plan, profiles } from './corpus.mjs'
import { digest, catalog, validate } from './provision.mjs'
import { label, review } from './reference.mjs'

export const dir = 'benchmarks/v2'
export const read = name => readFileSync(join(dir, name), 'utf8')
export const rows = name => read(name).trimEnd().split('\n').map(line => JSON.parse(line))

function inputs () {
  const sources = ['sources.json', 'corpus.mjs', 'provision.mjs', '../fixtures.mjs', 'reference.mjs',
    'Reference.java', 'cases.jsonl', 'profiles.json', 'facts.json', 'labels.jsonl']
  return Object.fromEntries(sources.map(name => [name, digest(read(name))]))
}

export function audit () {
  const frozen = JSON.parse(read('freeze.json'))
  const facts = JSON.parse(read('facts.json'))
  const cases = plan()
  assert.deepEqual(inputs(), frozen.inputs)
  assert.equal(read('cases.jsonl'), lines(cases))
  assert.equal(read('profiles.json'), json(profiles))
  const labels = label(cases, facts, profiles)
  assert.equal(read('labels.jsonl'), lines(labels))
  const ids = new Set(cases.flatMap(c => [c.baseline, c.candidate, ...(c.fix ? [c.fix] : [])]))
  assert.deepEqual(new Set(Object.keys(frozen.apks)), ids)
  assert.deepEqual(new Set(Object.keys(facts)), ids)
  const projects = catalog.projects
  assert.ok(projects.length >= 6 && projects.filter(p => p.flutter).length >= 2)
  const hold = projects.filter(p => p.split === 'held-out')
  assert.ok(hold.length >= 2 && hold.some(p => p.flutter))
  assert.equal(new Set(projects.map(p => p.repo.split('/')[0].toLowerCase())).size, projects.length)
  for (const p of projects) {
    assert.ok(p.license && ['development', 'held-out'].includes(p.split))
    assert.equal(p.versions.length, 3)
    let previous = 0
    for (const [i, v] of p.versions.entries()) {
      validate(p, v)
      assert.equal(v.id, p.id + '-' + (i + 1))
      assert.equal(frozen.apks[v.id], v.sha256)
      assert.ok(facts[v.id].versionCode > previous)
      previous = facts[v.id].versionCode
    }
  }
  return { cases, labels, facts, apks: frozen.apks }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const outputs = ['cases.jsonl', 'profiles.json', 'facts.json', 'labels.jsonl', 'freeze.json']
  assert(!outputs.some(name => existsSync(join(dir, name))), 'Refusing to overwrite the frozen corpus')
  const save = (name, data) => writeFileSync(join(dir, name), data, { flag: 'wx' })
  mkdirSync('target', { recursive: true })
  const temp = mkdtempSync(resolve('target/freeze-'))
  try {
    const files = materialize(temp)
    const cases = plan()
    const { labels, facts } = await review(cases, files, profiles)
    save('cases.jsonl', lines(cases))
    save('profiles.json', json(profiles))
    save('facts.json', json(facts))
    save('labels.jsonl', lines(labels))
    save('freeze.json', json({ inputs: inputs(), apks: hashes(files) }))
    audit()
    console.log('Frozen', cases.length, 'cases and', Object.keys(files).length, 'APKs')
  } finally {
    rmSync(temp, { recursive: true, force: true })
  }
}
