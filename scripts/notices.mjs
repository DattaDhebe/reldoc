// Regenerate with node scripts/notices.mjs after any Cargo.lock change.
import { execFileSync } from 'node:child_process'
import { writeFileSync } from 'node:fs'
const meta = JSON.parse(execFileSync('cargo', ['metadata', '--locked', '--format-version', '1'], { maxBuffer: 16 << 20 }))
const crates = meta.packages.filter(p => p.source).map(p => {
  if (!p.license) throw Error('Check license of ' + p.name)
  return '| [' + p.name + '](https://crates.io/crates/' + p.name + '/' + p.version + ') | ' + p.version + ' | ' + p.license + ' |'
}).sort()
const intro = `# Third-party notices

RelDoc source and original fixtures are covered by the [MIT license](LICENSE). The following inventory covers all resolved Rust packages in [Cargo.lock](Cargo.lock), including test, build and platform-specific dependencies. Each link points to the exact crate version with its authors, repository and licensing information. The expressions come from package metadata.

Use **cargo vendor --locked** to collect source distributions with their copyright and license files for redistribution review. Preserve applicable notices when distributing builds. Regenerate this inventory with **node scripts/notices.mjs** after updating the lockfile.

The Android walkthrough separately uses [Google bundletool](https://github.com/google/bundletool/blob/1.18.3/LICENSE) under Apache-2.0 and [Eclipse Temurin](https://adoptium.net/about) under the OpenJDK distribution terms. Refer to each distribution for its additional notices. No JAR, Android SDK, Flutter SDK or Java runtime is bundled with RelDoc. The public signing fixture is described in [the Android guide](docs/android.md).

The optional [browser tests](scripts/browser/package.json) use [Playwright Core](https://github.com/microsoft/playwright/blob/v1.56.1/LICENSE) 1.56.1 under Apache-2.0 and [axe-core](https://github.com/dequelabs/axe-core/blob/v4.10.3/LICENSE) 4.10.3 under MPL-2.0. The ZIP includes their package manifest and lockfile. The test dependencies and browser are installed separately.

| Crate | Version | Declared license |
| --- | --- | --- |
`
writeFileSync('THIRD_PARTY.md', intro + crates.join('\n') + '\n')
