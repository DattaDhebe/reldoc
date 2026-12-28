import assert from 'node:assert/strict';
import test from 'node:test';
import { label } from './reference.mjs';

const profiles = { phone: { supportedAbis: ['arm64-v8a', 'armeabi-v7a'], sdkVersion: 28 } };
const app = 'lib/arm64-v8a/libapp.so';
const engine = 'lib/arm64-v8a/libflutter.so';
const ok = { package: 'org.example', minSdk: 28, abis: ['arm64-v8a'], libraries: [app, engine] };
const facts = {
  ok,
  noApp: { ...ok, libraries: [engine] },
  noEngine: { ...ok, libraries: [app] },
  newer: { ...ok, minSdk: 29 },
  java: { ...ok, abis: [], libraries: [] },
  other: { ...ok, abis: ['x86_64'], libraries: ['lib/x86_64/libapp.so'] },
  fallback: {
    ...ok, abis: ['armeabi-v7a'],
    libraries: ['lib/armeabi-v7a/libapp.so', 'lib/armeabi-v7a/libflutter.so'],
  },
};

function sample(candidate, fix, { baseline = 'ok', missingProfile = false, policy = { flutter: true } } = {}) {
  return label([{
    id: 'sample', project: 'sample', pair: 'pair', profile: 'phone', origin: 'generated',
    split: 'development', baseline, candidate, fix, missingProfile, policy: { schema_version: 1, ...policy },
  }], facts, profiles)[0];
}

const finding = (stage, id, path = '') => ({ stage, id, profile: 'phone', module: 'base', path });
const native = (stage, path) => finding(stage, 'NATIVE_MISSING', path);

test('native file present, missing, and absent even in the baseline', () => {
  assert.equal(sample('ok').exit, 0);
  const loss = sample('noApp');
  assert.equal(loss.exit, 1);
  assert.equal(loss.cleanBaseline, true);
  assert.deepEqual(loss.blockers, [native('candidate', app)]);
  const existing = sample('noApp', null, { baseline: 'noApp' });
  assert.equal(existing.cleanBaseline, false);
  assert.deepEqual(existing.blockers, loss.blockers);
  const java = sample('java', null, { policy: {}, baseline: 'java' });
  assert.equal(java.exit, 0);
  assert.equal(java.cleanBaseline, true);
  assert.equal(sample('fallback').exit, 0);
});

test('SDK, ABI, required support and missing evidence have distinct labels', () => {
  const policy = { flutter: true, required_profiles: ['phone'] };
  for (const bad of ['newer', 'other']) {
    assert.deepEqual(sample(bad, null, { policy }).blockers, [finding('candidate', 'SUPPORT_LOST')]);
    const unsupported = sample(bad, null, { baseline: bad, policy });
    assert.deepEqual(unsupported.blockers, [finding('candidate', 'PROFILE_UNSUPPORTED')]);
    assert.equal(unsupported.cleanBaseline, false);
    const optional = sample(bad, null, { baseline: bad });
    assert.equal(optional.exit, 0);
    assert.equal(optional.cleanBaseline, false);
  }
  const absent = sample('ok', null, { policy, missingProfile: true });
  assert.equal(absent.exit, 2);
  assert.deepEqual(absent.blockers, []);
  assert.equal(absent.cleanBaseline, false);
});

test('verification keeps both stages and tracks each path independently', () => {
  const repaired = sample('noApp', 'ok');
  assert.equal(repaired.exit, 0);
  assert.deepEqual(repaired.blockers, [native('candidate', app)]);
  assert.equal(repaired.changes[0].state, 'resolved');
  const stillMissing = sample('noApp', 'noApp');
  assert.equal(stillMissing.exit, 1);
  assert.equal(stillMissing.changes[0].state, 'persistent');
  const changed = sample('noApp', 'noEngine');
  assert.equal(changed.exit, 1);
  assert.deepEqual(changed.blockers, [native('candidate', app), native('fix', engine)]);
  assert.deepEqual(changed.changes.map(c => [c.path, c.state]),
    [[app, 'resolved'], [engine, 'newly_introduced']]);
});

test('losing compatibility or switching ABI cannot establish a repair', () => {
  const lost = sample('noApp', 'newer');
  assert.equal(lost.exit, 1);
  assert.deepEqual(lost.blockers, [native('candidate', app), finding('fix', 'SUPPORT_LOST')]);
  assert.deepEqual(lost.changes.map(c => c.state), ['unverified', 'newly_introduced']);
  const changed = sample('noApp', 'fallback');
  assert.equal(changed.exit, 2);
  assert.deepEqual(changed.changes.map(c => c.state), ['unverified']);
});

test('explicit rule uses the selected ABI and out-of-scope policies fail review', () => {
  const policy = { libraries: [{ module: 'base', name: 'libvoice.so', required: true }] };
  const result = sample('fallback', null, { policy });
  assert.deepEqual(result.blockers, [native('candidate', 'lib/armeabi-v7a/libvoice.so')]);
  assert.throws(() => sample('ok', null, { policy: { max_download_growth_bytes: 0 } }));
  policy.libraries[0].required = false;
  assert.throws(() => sample('ok', null, { policy }));
});
