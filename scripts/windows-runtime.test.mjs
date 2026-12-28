import assert from 'node:assert/strict'
import test from 'node:test'
import { assertPortableWindows } from './windows-runtime.mjs'

// Only headers, import descriptors and strings. No machine code or external tools.
function fixture (second = 'msvcrt.dll', delayed) {
  const bytes = Buffer.alloc(0x600)
  const pe = 0x80
  const optional = pe + 24
  const directories = optional + 112
  bytes.write('MZ')
  bytes.writeUInt32LE(pe, 0x3c)
  bytes.write('PE', pe)
  bytes.writeUInt16LE(0x8664, pe + 4)
  bytes.writeUInt16LE(2, pe + 6)
  bytes.writeUInt16LE(240, pe + 20)
  bytes.writeUInt16LE(0x20b, optional)
  bytes.writeUInt32LE(16, optional + 108)
  for (const i of [0, 1]) {
    const section = optional + 240 + 40 * i
    bytes.writeUInt32LE(0x1000 * (i + 1), section + 12)
    bytes.writeUInt32LE(0x200, section + 16)
    bytes.writeUInt32LE(0x200 * (i + 1), section + 20)
  }
  bytes.writeUInt32LE(0x1000, directories + 8)
  bytes.writeUInt32LE(60, directories + 12)
  bytes.writeUInt32LE(0x2000, 0x200 + 12)
  bytes.writeUInt32LE(0x2040, 0x200 + 20 + 12)
  bytes.write('kernel32.dll', 0x400)
  bytes.write(second, 0x440)
  if (delayed) {
    bytes.writeUInt32LE(0x1080, directories + 13 * 8)
    bytes.writeUInt32LE(64, directories + 13 * 8 + 4)
    bytes.writeUInt32LE(1, 0x280)
    bytes.writeUInt32LE(0x2080, 0x284)
    bytes.write(delayed, 0x480)
  }
  return bytes
}

test('Windows system DLLs and GNU msvcrt pass even with unrelated runtime strings', () => {
  const bytes = fixture('MSVCRT.dll', 'api-ms-win-core-synch-l1-2-0.dll')
  bytes.write('VCRUNTIME140.dll', 0x500)
  assertPortableWindows(bytes)
})

test('reject dynamic MSVC runtime imports by name, including delay loads', () => {
  for (const dll of ['VCRUNTIME140.dll', 'vcruntime140_1.DLL', 'MSVCP140_ATOMIC_WAIT.dll',
    'msvcr120.dll', 'api-ms-win-crt-stdio-l1-1-0.dll', 'ucrtbase.dll', 'concrt140.dll']) {
    assert.throws(() => assertPortableWindows(fixture(dll)), { message: 'Dynamic MSVC runtime dependencies: ' + dll })
  }
  assert.throws(() => assertPortableWindows(fixture('ntdll.dll', 'MSVCP140.dll')), /MSVCP140\.dll/)
})

test('wrong architecture, broken section bounds and missing descriptor terminator fail', () => {
  const arm = fixture()
  arm.writeUInt16LE(0xaa64, 0x80 + 4)
  assert.throws(() => assertPortableWindows(arm), /x64 PE32/)
  assert.throws(() => assertPortableWindows(fixture().subarray(0, 0x500)), /Truncated PE section/)
  const missing = fixture()
  missing.writeUInt32LE(0x2000, 0x200 + 40 + 12)
  assert.throws(() => assertPortableWindows(missing), /Unterminated PE import table/)
})
