import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { collect } from './collect.mjs'
import { archiveChecks, comparePeers } from './compare.mjs'
import { validate, validateArchives } from './validate.mjs'

const out = resolve('target/peer-benchmark')
mkdirSync(out, { recursive: true })
const dir = mkdtempSync(join(out, 'inputs-'))
try {
  const measurements = comparePeers(dir, collect(dir))
  const archives = archiveChecks(dir, measurements)
  writeFileSync(join(out, 'archives.json'), JSON.stringify(archives, null, 2) + '\n')
  const file = join(out, 'measurements.json')
  writeFileSync(file, JSON.stringify(measurements, null, 2) + '\n')
  console.log('Raw measurements', file)
  validateArchives(measurements, archives)
  console.log('Matched observations and median process times', validate(measurements))
} finally {
  rmSync(dir, { recursive: true, force: true })
}
