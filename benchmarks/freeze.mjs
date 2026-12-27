import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { corpus, digest, jsonl, label } from './corpus.mjs'

// A separate entry point with no analyzer dependency. Never replaces the
// reviewed snapshot. Review and version new test plans before evaluating.
mkdirSync('target/benchmark', { recursive: true })
const temp = mkdtempSync(resolve('target/reference-'))
try {
  const rows = corpus(temp).map(label)
  const file = jsonl(rows)
  writeFileSync('target/benchmark/labels.jsonl', file)
  console.log(rows.length, 'labels. SHA-256', digest(file))
} finally {
  rmSync(temp, { recursive: true, force: true })
}
