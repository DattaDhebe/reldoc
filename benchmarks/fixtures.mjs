// Short, inert test archives, encoded without using the production readers.
// No executable payload or app signing material. Node 24 supplies CRC-32.
import { crc32, deflateRawSync } from 'node:zlib'
import assert from 'node:assert/strict'

const join = (...parts) => Buffer.concat(parts.flat())
const bytes = text => Buffer.from(String(text), 'utf8')
function u16 (...values) {
  const b = Buffer.alloc(2 * values.length)
  values.forEach((n, i) => b.writeUInt16LE(n, 2 * i))
  return b
}
function u32 (...values) {
  const b = Buffer.alloc(4 * values.length)
  values.forEach((n, i) => b.writeUInt32LE(n, 4 * i))
  return b
}

// A tiny classic ZIP writer allows deliberate duplicate records and unsafe
// names for the negative fixtures. Nothing is ever extracted from these files.
function archive (entries) {
  const local = []
  const records = []
  let pos = 0
  for (const [path, content] of entries) {
    const name = bytes(path)
    const payload = Buffer.isBuffer(content) ? content : bytes(content)
    const compressed = deflateRawSync(payload, { level: 0 })
    const properties = join(u16(20, 2048, 8, 0, 33), u32(crc32(payload), compressed.length, payload.length), u16(name.length, 0))
    const entry = join(u32(0x04034b50), properties, name, compressed)
    records.push(join(u32(0x02014b50), u16(20), properties, u16(0, 0, 0), u32(0, pos), name))
    local.push(entry)
    pos += entry.length
  }
  const directory = join(records)
  return join(local, directory, u32(0x06054b50), u16(0, 0, records.length, records.length), u32(directory.length, pos), u16(0))
}

const android = 'http://schemas.android.com/apk/res/android'
const dist = 'http://schemas.android.com/apk/distribution'
const app = 'org.example.benchmark'

// AOSP binary XML with a short UTF-8 string pool and typed SDK attributes.
function manifest (build, version, fault) {
  const none = 0xffffffff
  const strings = ['minSdkVersion', 'targetSdkVersion', 'versionCode', 'manifest', android,
    'android', 'uses-sdk', 'application', 'package', build.package ?? app, 'split', 'config.de']
  const offsets = []
  let position = 0
  const text = strings.map(s => {
    const data = bytes(s)
    assert.ok(data.length < 128)
    offsets.push(position)
    position += data.length + 3
    return join(Buffer.from([s.length, data.length]), data, Buffer.from([0]))
  })
  const chunk = (type, size, payload) => join(u16(type, size), u32(8 + payload.length), payload)
  const node = (type, payload) => chunk(type, 16, join(u32(1, none), payload))
  const open = (name, ...attrs) => node(258, join(u32(none, name), u16(20, 20, attrs.length, 0, 0, 0), attrs))
  const close = name => node(259, u32(none, name))
  const int = (key, value) => u32(4, key, none, 0x10000008, value)
  const string = (key, value) => u32(none, key, value, 0x03000008, value)
  const root = [int(2, version), string(8, 9)]
  if (fault === 'partial-split') root.push(string(10, 11))
  return chunk(3, 8, join(
    chunk(1, 28, join(u32(text.length, 0, 256, 28 + text.length * 4, 0, ...offsets), text, Buffer.alloc((4 - position % 4) % 4))),
    chunk(384, 8, u32(0x0101020c, 0x01010270, 0x0101021b)),
    node(256, u32(5, 4)), open(3, ...root), open(6, int(0, build.minSdk), int(1, 35)), close(6),
    open(7), close(7), close(3), node(257, u32(5, 4))))
}

function varint (n) {
  const parts = []
  while (n > 127) { parts.push((n & 127) | 128); n >>>= 7 }
  return Buffer.from([...parts, n])
}
function field (tag, value) {
  const data = Buffer.isBuffer(value) ? value : bytes(value)
  return join(varint(tag * 8 + 2), varint(data.length), data)
}
function xml (name, attrs = [], children = [], ns = '') {
  return field(1, join(field(2, ns), field(3, name),
    attrs.map(([key, value, uri = '']) => field(4, join(field(1, uri), field(2, key), field(3, value)))),
    children.map(n => field(5, n))))
}
function moduleManifest (name, delivery, sdk, version) {
  const attrs = [['package', app], ['versionCode', version, android]]
  const children = [xml('uses-sdk', [['minSdkVersion', sdk, android], ['targetSdkVersion', 35, android]])]
  if (name !== 'base') {
    attrs.push(['split', name])
    const mode = delivery === 'conditional'
      ? xml('install-time', [], [xml('conditions', [], [
          xml('min-sdk', [['value', '29', dist]], [], dist)
        ], dist)], dist)
      : xml(delivery, [], [], dist)
    children.push(xml('module', [], [xml('delivery', [], [mode], dist)], dist))
  }
  return xml('manifest', attrs, children)
}

// Only the supplied input facts and fault affect fixture construction.
// In particular, this function has no access to expected labels or predictions.
export function synthesize (build, version, fault) {
  assert.ok(Number.isInteger(build.minSdk) && build.minSdk > 0)
  assert.equal(new Set(build.files).size, build.files.length)
  const files = build.files.map(path => [path, 'inert test payload for ' + path])
  if (build.modules) {
    const manifests = Object.entries(build.modules).map(([module, delivery]) =>
      [module + '/manifest/AndroidManifest.xml', moduleManifest(module, delivery, build.minSdk, version)])
    return archive([['BundleConfig.pb', ''], ['base/assets/reldoc-simulated.txt', 'benchmark'], ...manifests, ...files])
  }
  if (fault === 'mismatched-id') build = { ...build, package: 'other.application.id' }
  const xml = fault === 'invalid-manifest' ? bytes('invalid') : manifest(build, version, fault)
  const entries = [['AndroidManifest.xml', xml], ['assets/reldoc-simulated.txt', 'benchmark'],
    ['reldoc-variant.txt', fault === 'invalid-variant' ? 'debug' : 'release'], ...files]
  if (fault === 'duplicate-zip') entries.push(entries[0])
  if (fault === 'invalid-path') entries.push(['../forbidden', 'invalid path'])
  const data = archive(entries)
  return fault === 'truncated' ? data.subarray(0, -13) : data
}
