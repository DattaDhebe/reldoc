// Labels come from the sample construction, independent split measurements,
// and deliberate deletions from the pinned LocalSend 1.17.0 ARM64 release.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const profiles = ['arm64-ar', 'arm64-en-fr', 'armv7-es', 'x86_64-ja'];
const json = file => JSON.parse(readFileSync(file, 'utf8'));
const missing = path => 'NATIVE_MISSING:base:' + path;

function pin(file, expected) {
  assert.equal(createHash('sha256').update(readFileSync(file)).digest('hex'), expected,
    'Unexpected SHA-256 for ' + file);
}

function prepare(dir) {
  const { RELDOC_JAVA = 'java', RELDOC_BUNDLETOOL, RELDOC_FLUTTER_APK } = process.env;
  assert(RELDOC_BUNDLETOOL && RELDOC_FLUTTER_APK, 'Set RELDOC_BUNDLETOOL and RELDOC_FLUTTER_APK');
  const jar = resolve(RELDOC_BUNDLETOOL);
  const original = join(dir, 'localsend.apk');
  copyFileSync(RELDOC_FLUTTER_APK, original);
  pin(original, '2c7f5fd4872da25115bb8e5e62f92de94dda47b0f249ff387ac667b13871dc3e');
  pin(jar, 'a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29');
  pin('examples/android/public-test-only.p12', '72fff4516363e141dcea5101b0de0571f4e1032b83abd9fb4e8ca8a73bde7ce4');
  const builds = join(dir, 'android');
  const env = { ...process.env, RELDOC_SAMPLE_DIR: builds, RELDOC_FLUTTER_APK: original };
  for (const args of [['examples/android/Build.java'], ['benchmarks/Reference.java', ...profiles]]) {
    execFileSync(RELDOC_JAVA, ['-Xmx768m', '-cp', jar, ...args], {
      env, windowsHide: true, stdio: 'pipe', timeout: 180_000,
    });
  }
  return { original, builds, measured: json(join(builds, 'reference.json')) };
}

function observation({ size, splits }, abi, removed = false) {
  const expected = ['lib/' + abi + '/libanchor.so'];
  if (!removed) expected.push('lib/' + abi + '/libvoice.so');
  assert.deepEqual(Object.values(splits).flat().sort(), expected);
  const match = /^MIN,MAX\r?\n(\d+),(\d+)$/.exec(size.trim());
  assert(match, 'Expected one bundletool size range per device');
  const min = Number(match[1]), max = Number(match[2]);
  assert(min > 0 && min <= max && Number.isSafeInteger(max));
  return { min, max, splits };
}

export function realCases(dir) {
  const { original, builds, measured } = prepare(dir);
  const file = name => join(builds, name);
  const policy = json('examples/android/policy.json');
  const cases = [];
  for (const profile of profiles) {
    const device = json('examples/devices/' + profile + '.json');
    const [abi] = device.supportedAbis;
    const removed = profile === 'armv7-es';
    const baseline = observation(measured.good[profile], abi);
    const candidate = observation(measured.broken[profile], abi, removed);
    const fix = observation(measured.fixed[profile], abi);
    const growth = observation(measured.growth[profile], abi);
    const initial = removed ? [missing('lib/armeabi-v7a/libvoice.so')] : [];
    const pair = {
      origin: 'real', device, baseline: file('good.aab'), candidate: file('broken.aab'), policy,
    };
    cases.push({
      ...pair, id: 'aab-native-' + profile, family: 'aab-native',
      expect: { exit: removed ? 1 : 0, blockers: initial }, reference: { baseline, candidate },
    }, {
      ...pair, id: 'aab-verify-' + profile, family: 'aab-verify', fix: file('fixed.aab'),
      expect: { exit: 0, blockers: [], initial }, reference: { baseline, candidate, fix },
    });
    if (removed) {
      cases.push({
        ...pair, id: 'aab-missing-java', family: 'incomplete', fault: 'missing-java',
        expect: { exit: 2, blockers: [] },
      });
    }

    const delta = growth.max - baseline.max;
    const arm64 = abi === 'arm64-v8a';
    assert(arm64 ? delta > 60_000 : Math.abs(delta) <= 128, 'Unexpected growth for ' + profile);
    // The 128-byte tolerance is only for unchanged architectures. The positive
    // growth boundary uses the independent measurement down to the byte.
    for (const [test, budget] of arm64 ? [['equal', delta], ['over', delta - 1]] : [['stable', 128]]) {
      cases.push({
        ...pair, id: 'aab-growth-' + test + '-' + profile, family: 'aab-growth',
        candidate: file('growth.aab'), policy: { ...policy, max_download_growth_bytes: budget },
        expect: test === 'over' ? { exit: 1, blockers: ['DOWNLOAD_GROWTH'] } : { exit: 0, blockers: [] },
        reference: { baseline, candidate: growth },
      });
    }
  }

  const app = 'lib/arm64-v8a/libapp.so', engine = 'lib/arm64-v8a/libflutter.so';
  assert(measured.original.includes(app) && measured.original.includes(engine));
  assert(measured.original.includes('lib/arm64-v8a/librhttp.so')); // ABI remains supported
  for (const [test, removed] of Object.entries({ original: [], app: [app], engine: [engine], both: [app, engine] })) {
    assert.deepEqual(measured[test], measured.original.filter(path => !removed.includes(path)));
    cases.push({
      id: 'localsend-' + test, family: 'flutter', origin: removed.length ? 'mutated-real' : 'real',
      baseline: original, candidate: removed.length ? file(test + '.apk') : original,
      device: json('examples/devices/arm64-ar.json'), policy: { schema_version: 1, flutter: true },
      expect: { exit: removed.length ? 1 : 0, blockers: removed.map(missing) },
      reference: { baseline: { libraries: measured.original }, candidate: { libraries: measured[test] } },
    });
  }
  return cases;
}
