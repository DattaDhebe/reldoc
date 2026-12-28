// Frozen APK review procedure. No RelDoc modules, predictions or prior labels.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { isAbsolute, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';

const helper = fileURLToPath(new URL('./Reference.java', import.meta.url));
const android = fileURLToPath(new URL('../../.reldoc/android/', import.meta.url));
const bundledJava = join(android, 'jdk-17.0.21.1+2', 'bin', process.platform === 'win32' ? 'java.exe' : 'java');

function run(command, args, input) {
  const { status, error, stderr, stdout } = spawnSync(command, args, {
    input, encoding: 'utf8', timeout: 120_000, maxBuffer: 16 << 20, windowsHide: true,
  });
  if (error) throw error;
  assert.equal(status, 0, command + ' failed: ' + stderr.slice(0, 2048));
  return stdout;
}

function manifest(record) {
  const pkg = /^package: name='([\w.]+)' versionCode='(\d+)'/.exec(record);
  const sdk = [...record.matchAll(/^sdkVersion:'(\d+)'/gm)];
  assert(pkg && sdk.length === 1, 'Expected a single numeric minSdk and APK package + version code');
  return { package: pkg[1], versionCode: Number(pkg[2]), minSdk: Number(sdk[0][1]) };
}

// Files are the pinned corpus and local fixtures only. No app code is loaded.
export function inspect(files, {
  java = process.env.RELDOC_JAVA || (existsSync(bundledJava) ? bundledJava : 'java'),
  bundletool = process.env.RELDOC_BUNDLETOOL || join(android, 'bundletool.jar'),
} = {}) {
  const binary = { win32: 'windows/aapt2.exe', linux: 'linux/aapt2', darwin: 'macos/aapt2' }[process.platform];
  assert(binary, 'Need Linux, macOS or Windows AAPT2');
  const entries = Object.entries(files);
  assert(entries.length && entries.every(([, path]) => isAbsolute(path) && !/[\r\n]/.test(path)));
  const dir = mkdtempSync(join(tmpdir(), 'reldoc-review-'));
  try {
    const tool = join(dir, process.platform === 'win32' ? 'aapt2.exe' : 'aapt2');
    const names = run(java, ['-Xmx256m', helper, bundletool, binary, tool],
      entries.map(([, path]) => path + '\n').join('')).split(/\r?\n/);
    assert.equal(names.length, entries.length + 1);
    chmodSync(tool, 0o700);

    const facts = [];
    for (let i = 0; i < entries.length; i += 16) {
      const group = entries.slice(i, i + 16);
      const output = run(tool, ['dump', 'badging', ...group.map(([, path]) => path)]);
      const records = output.split(/(?=^package: name=)/m);
      assert.equal(records.length, group.length, 'AAPT2 must report each manifest exactly once');
      group.forEach(([id], j) => {
        const libraries = names[i + j] ? names[i + j].split('\t') : [];
        const abis = [...new Set(libraries.map(path => path.split('/')[1]))].sort();
        facts.push([id, { ...manifest(records[j]), abis, libraries }]);
      });
    }
    return Object.fromEntries(facts);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// Only the predeclared standalone, single-device policy subset is in scope.
function requirements(policy, profile) {
  const { schema_version, flutter, libraries = [], required_profiles = [], ...other } = policy;
  assert.equal(schema_version, 1);
  assert.deepEqual(other, {});
  assert(required_profiles.every(name => name === profile));
  const required = new Set(flutter ? ['libapp.so', 'libflutter.so'] : []);
  for (const rule of libraries) {
    assert.deepEqual(rule, { module: 'base', name: rule.name, required: true });
    required.add(rule.name);
  }
  return [...required].sort();
}

function check(apk, device, required) {
  const abi = device.supportedAbis.find(a => !apk.abis.length || apk.abis.includes(a));
  if (!abi || device.sdkVersion < apk.minSdk) return { supported: false };
  const missing = required.map(name => 'lib/' + abi + '/' + name)
    .filter(path => !apk.libraries.includes(path));
  return { supported: true, abi, missing };
}

// Both stages use the original baseline. Unsupported profiles have no path observation.
function compare(profile, baseline, next, mandatory) {
  const finding = (id, path = '') => ({ id, profile, module: 'base', path });
  if (next.supported) return next.missing.map(path => finding('NATIVE_MISSING', path));
  if (baseline.supported) return [finding('SUPPORT_LOST')];
  return mandatory ? [finding('PROFILE_UNSUPPORTED')] : [];
}

function changesFor(first, second, fix) {
  const same = (a, b) => a.id === b.id && a.path === b.path;
  const changes = first.map(issue => {
    const unresolved = issue.id === 'NATIVE_MISSING'
      && (!fix.supported || issue.path.split('/')[1] !== fix.abi);
    const state = second.some(item => same(issue, item)) ? 'persistent'
      : unresolved ? 'unverified' : 'resolved';
    return { ...issue, state };
  });
  for (const issue of second) {
    if (!first.some(item => same(issue, item))) changes.push({ ...issue, state: 'newly_introduced' });
  }
  return changes;
}

export function label(cases, facts, profiles) {
  assert.equal(new Set(cases.map(c => c.id)).size, cases.length, 'Duplicate case ID');
  return cases.map(c => {
    const { id, project, pair, profile, origin, split, policy } = c;
    const row = { id, project, pair, profile, origin, split };
    const required = requirements(policy, profile);
    const mandatory = policy.required_profiles?.includes(profile);
    const baseline = facts[c.baseline];
    assert.equal(baseline.package, facts[c.candidate].package);
    if (c.fix) assert.equal(baseline.package, facts[c.fix].package);
    if (c.missingProfile) {
      assert(mandatory && !c.fix);
      return { ...row, cleanBaseline: false, exit: 2, blockers: [], changes: [] };
    }

    const evaluate = apk => check(apk, profiles[profile], required);
    const base = evaluate(baseline);
    const cleanBaseline = base.supported && !base.missing.length;
    const first = compare(profile, base, evaluate(facts[c.candidate]), mandatory);
    const blockers = first.map(issue => ({ stage: 'candidate', ...issue }));
    if (!c.fix) return { ...row, cleanBaseline, exit: first.length ? 1 : 0, blockers, changes: [] };

    const fix = evaluate(facts[c.fix]);
    const second = compare(profile, base, fix, mandatory);
    blockers.push(...second.map(issue => ({ stage: 'fix', ...issue })));
    const changes = changesFor(first, second, fix);
    const gap = changes.some(change => change.state === 'unverified')
      && !second.some(issue => issue.id === 'SUPPORT_LOST');
    return { ...row, cleanBaseline, exit: gap ? 2 : second.length ? 1 : 0, blockers, changes };
  });
}

export async function review(cases, files, profiles) {
  const facts = inspect(files);
  return { labels: label(cases, facts, profiles), facts };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { values, positionals } = parseArgs({
    options: { java: { type: 'string' }, bundletool: { type: 'string' } }, allowPositionals: true,
  });
  assert.equal(positionals.length, 2, 'Usage: node benchmarks/v2/reference.mjs files.json facts.json');
  const facts = inspect(JSON.parse(readFileSync(positionals[0], 'utf8').replace(/^\uFEFF/, '')), values);
  writeFileSync(positionals[1], JSON.stringify(facts, null, 2) + '\n', { flag: 'wx' });
}
