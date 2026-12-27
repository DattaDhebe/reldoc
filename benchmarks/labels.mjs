// Specification-derived labels. This module has no dependencies or I/O.
// Each experiment describes interventions AND their expected consequences.
// Never inspect generated builds or the tool's output to decide the answers.
const ARM = ['arm64-v8a', 'armeabi-v7a'];
const INTEL = ['x86_64', 'x86'];
const orders = [ARM, ARM.toReversed(), INTEL, INTEL.toReversed()];
const lost = ['SUPPORT_LOST'];
const missing = 'NATIVE_MISSING';
const promoted = 'NATIVE_OPTIONAL';

function device(supportedAbis, sdkVersion = 33) {
  return {supportedAbis, supportedLocales: ['en-US'], screenDensity: 420, sdkVersion};
}

function rule(name, abis, required = true) {
  return {module: 'base', name, required, ...(abis && {abis})};
}

function policy(libraries, extras = {}) {
  return {schema_version: 1, libraries, ...extras};
}

function path(abi, name) {
  return `lib/${abi}/${name}`;
}

function build(files, minSdk = 21) {
  return {minSdk, files: files.toSorted()};
}

// Keep the architecture present when the last library under test disappears.
function native(abi, names = []) {
  return ['libanchor.so', ...names].map(name => path(abi, name));
}

function finding(abi, name, code = missing) {
  return `${code}:base:${path(abi, name)}`;
}

function row(family, parts, inputs, blockers, initial) {
  const expect = {exit: blockers.length ? 1 : 0, blockers};
  if (initial) expect.initial = initial;
  return {id: [family, ...parts].join('-'), family, ...inputs, expect};
}

// The two presence columns are fixture instructions, the last column is
// the independently assigned blocking rule. A pre-existing gap matters here.
const requiredStates = [
  ['kept',    true,  true,  null],
  ['removed', true,  false, missing],
  ['absent',  false, false, missing],
  ['added',   false, true,  null],
];
const optionalStates = [
  ['kept',     true,  true,  null,     false],
  ['warning',  true,  false, null,     false],
  ['denied',   true,  false, promoted, true],
  ['absent',   false, false, null,     true],
  ['added',    false, true,  null,     true],
];

function* scopedLibraries() {
  const a = 'libvoice.so', b = 'libfx.so', c = 'libcamera.so';
  // Neither the non-selected ABI nor an out-of-scope path can add a blocker.
  const controls = [
    ['intact',      [c], [a, b, c]],
    ['other-abi',   [c], []],
    ['other-scope', [],  [a, b, c]],
    ['both',        [],  []],
  ];
  for (const abis of orders) {
    const [first, second] = abis;
    for (const [req, a0, a1, error] of requiredStates)
    for (const [opt, b0, b1, warning, deny_warnings] of optionalStates)
    for (const [control, onFirst, onSecond] of controls) {
      const files = (hasA, hasB, extra, other) => [
        ...native(first, [hasA && a, hasB && b, ...extra].filter(Boolean)),
        ...native(second, other),
      ];
      yield row('scopes', [first, req, opt, control], {
        device: device(abis),
        baseline: build(files(a0, b0, [c], [a, b, c])),
        candidate: build(files(a1, b1, onFirst, onSecond)),
        policy: policy([
          rule(a, [first]), rule(a, [second], false),
          rule(b, [first], false), rule(b, [second]), rule(c, [second]),
        ], {deny_warnings}),
      }, [
        ...(error ? [finding(first, a)] : []),
        ...(warning ? [finding(first, b, promoted)] : []),
      ]);
    }
  }
}

function* flutter() {
  const a = 'libapp.so', b = 'libflutter.so';
  for (const abis of orders) {
    const [first, second] = abis;
    const files = (hasA, hasB) => build([
      ...native(first, [hasA && a, hasB && b].filter(Boolean)),
      ...native(second, [a, b]),
    ]);
    for (const [app, a0, a1, errorA] of requiredStates)
    for (const [engine, b0, b1, errorB] of requiredStates) {
      const appGap = errorA ? [finding(first, a)] : [];
      const engineGap = errorB ? [finding(first, b)] : [];
      // Explicit single-file policies are also controls for the preset.
      for (const [mode, rules, expected] of [
        ['preset', policy([], {flutter: true}), [...appGap, ...engineGap]],
        ['app',    policy([rule(a)]), appGap],
        ['engine', policy([rule(b, [])]), engineGap],
        ['none',   policy([]), []],
      ]) {
        yield row('flutter', [first, app, engine, mode], {
          device: device(abis), baseline: files(a0, b0),
          candidate: files(a1, b1), policy: rules,
        }, expected);
      }
    }
  }
}

function* preference() {
  const a = 'libplayer.so', b = 'libcodec.so';
  const all = [a, b];
  // Fixture roles, independent of physical archive order. Each topology
  // specifies which slot to mutate, including a change in either direction.
  const setups = [
    ['preferred', true,  true,  0],
    ['fallback',  true,  false, 1],
    ['upgrade',   false, true,  0],
    ['secondary', false, false, 1],
  ];
  // Files left in the mutated slot, then exact losses for each policy below.
  const changes = [
    ['neither', [a,b], [],    [],  [],  []],
    ['player',  [b],   [a],   [a], [],  []],
    ['codec',   [a],   [b],   [],  [b], []],
    ['both',    [],    [a,b], [a], [b], []],
  ];
  for (const abis of orders) {
    const [first, second] = abis;
    for (const [setup, hadFirst, keepFirst, slot] of setups) {
      const target = abis[slot], other = abis[1 - slot];
      const policies = [
        ['all',    [rule(a), rule(b)]],
        ['player', [rule(a, [target]), rule(b, [other])]],
        ['codec',  [rule(a, [other]), rule(b, [target])]],
        ['other',  [rule(a, [other]), rule(b, [other])]],
      ];
      const baseline = build([...(hadFirst ? native(first, all) : []), ...native(second, all)]);
      for (const [change, kept, ...effects] of changes)
      for (const [i, [mode, libraries]] of policies.entries()) {
        yield row('preference', [first, setup, change, mode], {
          device: device(abis), policy: policy(libraries), baseline,
          candidate: build([...native(target, kept), ...(keepFirst ? native(other, all) : [])]),
        }, effects[i].map(name => finding(target, name)));
      }
    }
  }
}

function* sdkBoundaries() {
  // Offsets from the profile SDK. Class is the effect of the SDK intervention
  // alone, including both directions across the exact equality boundary.
  const transitions = [
    [-1, -1, 'check'], [-1, 0, 'check'], [-1, 1, 'loss'],
    [ 0, -1, 'check'], [ 0, 0, 'check'], [ 0, 1, 'loss'],
    [ 1, -1, 'check'], [ 1, 0, 'check'], [ 1, 1, 'unsupported'],
  ];
  const a = 'libreader.so', b = 'libwriter.so';
  const [arm, v7] = ARM, [x64, x86] = INTEL;
  const single = policy([rule(a)]);
  const pair = (one, two, names) => [...native(one, names), ...native(two, [a])];
  const fixtures = [
    ['java',   [v7],  policy([]), [], [], []],
    ['intact', [arm], single, native(arm, [a]), native(arm, [a]), []],
    ['gap',    [arm], single, native(arm, [a]), native(arm), [finding(arm, a)]],
    ['dual',   INTEL, single, pair(x64,x86,[a]), pair(x64,x86,[]), [finding(x64, a)]],
    ['decoy',  INTEL, single, pair(x64,x86,[a]), [...native(x64,[a]), ...native(x86)], []],
    ['double', [v7],  policy([rule(a), rule(b)]), native(v7, [a,b]), native(v7),
      [finding(v7, a), finding(v7, b)]],
  ];
  const offset = ['below', 'equal', 'above'];
  for (const sdk of [23, 29, 34])
  for (const [before, after, effect] of transitions)
  for (const [fixture, abis, rules, base, next, gaps] of fixtures) {
    yield row('sdk', [sdk, offset[before+1], offset[after+1], fixture], {
      device: device(abis, sdk), policy: rules,
      baseline: build(base, sdk + before), candidate: build(next, sdk + after),
    }, {check: gaps, loss: lost, unsupported: []}[effect]);
  }
}

function* architectures() {
  // Index 2 is an architecture outside both entries on the device.
  const transitions = [
    [0, 0, 'check'], [0, 1, 'check'], [0, 2, 'loss'],
    [1, 0, 'check'], [1, 1, 'check'], [1, 2, 'loss'],
    [2, 0, 'check'], [2, 1, 'check'], [2, 2, 'unsupported'],
  ];
  const a = 'libscanner.so';
  for (const abis of orders) {
    const slots = [...abis, ARM.includes(abis[0]) ? INTEL[0] : ARM[0]];
    for (const [from, to, effect] of transitions)
    for (const [event, names, expected] of [
      ['intact', [a], []],
      ['gap', [], [finding(slots[to], a)]],
    ]) {
      yield row('architecture', [abis[0], from, to, event], {
        device: device(abis), policy: policy([rule(a)]),
        baseline: build(native(slots[from], [a])),
        candidate: build(native(slots[to], names)),
      }, {check: expected, loss: lost, unsupported: []}[effect]);
    }
  }
}

function* repairs() {
  // Author changes in terms of their intended blocker lifetimes. Build
  // each stage by withholding just the paths assigned to that stage.
  const states = [
    ['clean',      false, false],
    ['resolved',   true,  false],
    ['persistent', true,  true],
    ['new',        false, true],
  ];
  const a = 'libmap.so', b = 'libroute.so', c = 'libterrain.so';
  for (const abis of orders) {
    const [first, second] = abis;
    const issues = [finding(first, a), finding(first, b), finding(first, c, promoted)];
    const archive = (x, y, z) => build([
      ...native(first, [!x && a, !y && b, !z && c].filter(Boolean)),
      ...native(second, [a, b, c]),
    ]);
    for (const [map, x0, x1] of states)
    for (const [route, y0, y1] of states)
    for (const [terrain, z0, z1] of states) {
      if (!x0 && !y0 && !z0) continue; // Always supply a failing middle build.
      yield row('repair', [first, map, route, terrain], {
        device: device(abis),
        policy: policy([rule(a), rule(b, [first]), rule(c, [], false)], {deny_warnings: true}),
        baseline: archive(false, false, false),
        candidate: archive(x0, y0, z0), fix: archive(x1, y1, z1),
      }, issues.filter((_, i) => [x1, y1, z1][i]), issues.filter((_, i) => [x0, y0, z0][i]));
    }
  }
}

function* coverageRepairs() {
  const a = 'libapp.so', b = 'libflutter.so';
  for (const abis of orders) {
    const [first] = abis;
    const other = ARM.includes(first) ? INTEL[0] : ARM[0];
    const good = native(first, [a, b]);
    const app = finding(first, a), engine = finding(first, b);
    const above = build(good, 34), incompatible = build(native(other, [a, b]));
    for (const [failure, candidate, initial] of [
      ['app', build(native(first, [b])), [app]],
      ['both', build(native(first)), [app, engine]],
      ['sdk', above, lost],
      ['abi', incompatible, lost],
    ])
    for (const [repair, fix, final] of [
      ['restored', build(good), []],
      ['boundary', build(good, 33), []],
      ['engine', build(native(first, [a])), [engine]],
      ['sdk', above, lost],
      ['abi', incompatible, lost],
    ]) {
      yield row('coverage', [first, failure, repair], {
        device: device(abis), policy: policy([], {flutter: true}),
        baseline: build(good), candidate, fix,
      }, final, initial);
    }
  }
}

function* incomplete() {
  const a = 'libapp.so', b = 'libflutter.so', c = 'libcamera.so';
  const budget = {max_download_growth_bytes: 0};
  // A standalone APK cannot supply the requested device download estimate.
  // The explicit table preserves every independently knowable file failure.
  for (const abis of orders) {
    const [first] = abis;
    const app = finding(first, a), engine = finding(first, b);
    const camera = finding(first, c, promoted);
    const policies = [
      ['flutter', policy([], {...budget, flutter: true})],
      ['app', policy([rule(a)], budget)],
      ['engine', policy([rule(b)], budget)],
      ['camera', policy([rule(c, [], false)], {...budget, deny_warnings: true})],
    ];
    for (const [change, names, ...effects] of [
      ['intact', [a,b,c], [],            [],    [],       []],
      ['app',    [b,c],   [app],         [app], [],       []],
      ['engine', [a,c],   [engine],      [],    [engine], []],
      ['camera', [a,b],   [],            [],    [],       [camera]],
      ['both',   [c],     [app,engine],  [app], [engine], []],
      ['all',    [],      [app,engine],  [app], [engine], [camera]],
    ])
    for (const [i, [mode, rules]] of policies.entries()) {
      yield {
        id: `budget-${first}-${change}-${mode}`, family: 'budget',
        device: device(abis), policy: rules, baseline: build(native(first, [a,b,c])),
        candidate: build(native(first, names)), expect: {exit: 2, blockers: effects[i]},
      };
    }
  }
}

function* invalid() {
  const faults = [
    'truncated', 'malformed-policy', 'malformed-device', 'mismatched-id',
    'missing-build', 'duplicate-zip', 'partial-split', 'invalid-manifest',
    'invalid-path', 'invalid-variant',
  ];
  const a = 'libstereo.so';
  for (const fault of faults) {
    yield {
      id: `invalid-${fault}`, family: 'invalid', fault,
      device: device(ARM), policy: policy([rule(a)]),
      baseline: build(native(ARM[0], [a])), candidate: build(native(ARM[0])),
      expect: {exit: 2, blockers: []},
    };
  }
}

export function syntheticCases() {
  // Keep a consumer's fixture edits isolated to its copy of a single case.
  return [
    ...scopedLibraries(), ...flutter(), ...preference(), ...sdkBoundaries(),
    ...architectures(), ...repairs(), ...coverageRepairs(), ...incomplete(), ...invalid(),
  ].map(item => structuredClone(item));
}
