// Check the DLLs linked by our own x64 PE32+ build, without loading the program.
// https://learn.microsoft.com/windows/win32/debug/pe-format
import assert from 'node:assert/strict'

// The GNU toolchain's msvcrt.dll is supplied by Windows.
const runtime = /^(?:vcruntime|msvcp|msvcr\d|msvcrtd|msvcm|ucrtbase|api-ms-win-crt-|concrt|vcomp|vccorlib|vcamp|mfcm?\d)/i

export function assertPortableWindows (bytes) {
  const image = Buffer.isBuffer(bytes) ? bytes : Buffer.from(bytes)
  const u16 = offset => image.readUInt16LE(offset)
  const u32 = offset => image.readUInt32LE(offset)
  assert.equal(u16(0), 0x5a4d, 'Missing MZ signature')
  const pe = u32(0x3c)
  const optional = pe + 24
  assert.ok(u32(pe) === 0x4550 && u16(pe + 4) === 0x8664 && u16(optional) === 0x20b,
    'Expected an x64 PE32+ executable')
  const directories = u32(optional + 108)
  const sections = optional + u16(pe + 20)
  assert.ok(directories >= 2 && optional + 112 + 8 * directories <= sections, 'Invalid PE directories')

  // Resolve each relative virtual address in its own section. Names can be
  // stored separately from the descriptors that reference them.
  function data (rva) {
    for (let i = 0; i < u16(pe + 6); i++) {
      const section = sections + i * 40
      const delta = rva - u32(section + 12)
      const size = u32(section + 16)
      const start = u32(section + 20)
      if (delta >= 0 && delta < size) {
        assert.ok(start + size <= image.length, 'Truncated PE section')
        return image.subarray(start + delta, start + size)
      }
    }
    assert.fail('Unmapped PE import address')
  }

  const dependencies = []
  function imports (index, stride, nameOffset) {
    if (index >= directories) return
    const entry = optional + 112 + index * 8
    const address = u32(entry)
    const size = u32(entry + 4)
    if (!address && !size) return
    const table = data(address)
    assert.ok(size <= table.length, 'Truncated PE import table')
    for (let pos = 0; pos + stride <= size; pos += stride) {
      if (table.subarray(pos, pos + stride).every(byte => !byte)) return
      if (index === 13) assert.equal(table.readUInt32LE(pos), 1, 'Expected RVA-based delay imports')
      const name = data(table.readUInt32LE(pos + nameOffset))
      const end = name.indexOf(0)
      assert.ok(end > 0, 'Invalid PE import name')
      dependencies.push(name.toString('latin1', 0, end))
    }
    assert.fail('Unterminated PE import table')
  }
  imports(1, 20, 12) // IMAGE_IMPORT_DESCRIPTOR
  imports(13, 32, 4) // IMAGE_DELAYLOAD_DESCRIPTOR
  assert.ok(dependencies.length, 'Expected Windows system imports')
  const dynamic = dependencies.filter(dll => runtime.test(dll))
  assert.ok(!dynamic.length, 'Dynamic MSVC runtime dependencies: ' + dynamic.join(', '))
}
