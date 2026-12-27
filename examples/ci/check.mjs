// Node 24, no npm dependencies. Run once as the last command in the step.
import { spawnSync } from 'node:child_process'
import { appendFileSync } from 'node:fs'

const { RELDOC, BASELINE, CANDIDATE, REBUILD, DEVICES, POLICY, GITHUB_STEP_SUMMARY } = process.env
const mode = process.argv[2]
const verify = '"$RELDOC" verify "$BASELINE" "$CANDIDATE" "$REBUILD" --devices "$DEVICES" --policy "$POLICY"'

// Only display public identifiers and library paths inside the app. Diagnostics,
// host paths, arbitrary ZIP entries and signing metadata stay off the summary.
function label (value) {
  if (!/^[\p{L}\p{M}\p{N} ._+-]{1,256}$/u.test(value) || /\.(jks|keystore|p12|pem|pfx|key)$/i.test(value)) return '(hidden)'
  return '`' + value + '`'
}

function evidence (finding, state) {
  const { id, path, module, evidence } = finding
  if (/^lib\/[a-zA-Z0-9_+.-]+\/[a-zA-Z0-9_+.-]+\.so$/.test(path)) {
    let change = state === 'resolved' ? 'restored' : 'missing'
    if (state === 'unverified') change = 'initially missing'
    if (id === 'EVIDENCE_MISSING') change = 'unknown'
    return label(module) + ' `' + path + '` ' + change
  }
  if (/^(minSdk \d+ > SDK \d+|No matching native ABI|get-size total: \d+ bytes > \d+ bytes)$/.test(evidence)) {
    return '`' + evidence + '`'
  }
  if (evidence === 'A download budget needs two bundles, --devices and local bundletool') {
    return 'Budget needs two AABs and local bundletool'
  }
  if (evidence.startsWith('No valid device JSON')) return 'Supply a valid device JSON file with this name'
  return 'Check profile JSON and delivery evidence'
}

function details (report, status) {
  const { verification } = report
  if (report.schema_version !== 1 || report.exit_code !== status ||
      Boolean(verification) !== (mode === 'verify')) throw new Error('Unexpected report')

  const { devices, findings } = verification?.comparison ?? report.comparison
  const count = name => devices.filter(d => d.candidate.status === name).length
  const simulated = [report.baseline, report.candidate, report.fix].some(build => build?.simulated)
  const lines = [
    (simulated ? '**Simulated inputs** · ' : '') +
    count('supported') + ' supported · ' + count('unsupported') + ' unsupported · ' + count('unknown') + ' unknown'
  ]
  const rows = verification?.changes ?? findings.map(finding => ({ finding, state: finding.severity }))
  if (rows.length) {
    // Give confirmed blockers priority even when many checks are incomplete.
    const priority = row => row.state === 'resolved' ? 2 : row.finding.severity === 'error' ? 0 : 1
    rows.sort((a, b) => priority(a) - priority(b))
    lines.push('', '| Profile | Rule | State | Evidence |', '| --- | --- | --- | --- |')
    for (const { finding, state } of rows.slice(0, 12)) {
      lines.push('| ' + [label(finding.profile), label(finding.id), label(state), evidence(finding, state)].join(' | ') + ' |')
    }
    if (rows.length > 12) lines.push('', (rows.length - 12) + ' more findings. Run locally for the full report.')
  }
  return lines
}

function run () {
  const files = mode === 'verify' ? [BASELINE, CANDIDATE, REBUILD] : [BASELINE, CANDIDATE]
  if (!['compare', 'verify'].includes(mode) || ![RELDOC, DEVICES, POLICY, ...files].every(Boolean)) {
    console.error('Set the build paths, RELDOC, DEVICES and POLICY. Choose compare or verify.')
    return 2
  }
  const args = [mode, ...files, '--devices', DEVICES, '--policy', POLICY, '--format', 'json']
  const { status, stdout } = spawnSync(RELDOC, args, {
    encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], maxBuffer: 64 * 1024 * 1024, windowsHide: true
  })
  let code = status ?? 2
  let body
  try {
    body = details(JSON.parse(stdout), status)
  } catch {
    body = ['No usable v1 report. Check the executable, builds and JSON inputs locally.']
    code ||= 2
  }
  const advice = [
    'Requested checks passed.',
    'Stop release. Repair the blockers and rebuild.',
    'Stop release. Restore missing evidence or correct the inputs and rerun.'
  ]
  const summary = [
    '## RelDoc ' + mode + ' · CLI exit ' + (status ?? 'unavailable'),
    '', advice[code] ?? 'Stop release. Check the CLI process locally.', '', ...body,
    '', 'Verify the rebuild with the same environment (Bash)', '', '```sh', verify, '```', ''
  ].join('\n')
  try {
    if (GITHUB_STEP_SUMMARY) appendFileSync(GITHUB_STEP_SUMMARY, summary)
    else process.stdout.write(summary)
  } catch {
    console.error('Could not write the RelDoc summary.')
    code ||= 2
  }
  return code
}

process.exitCode = run()
