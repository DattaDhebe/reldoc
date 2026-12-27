# RelDoc · pass · exit 0

### org\.example\.reldoc · apk · 1\.0 (1) · SIMULATED

- SDK 23 → 35 · 2288 bytes · variant release
- ABI arm64-v8a, armeabi-v7a, x86\_64 · modules base
- SHA-256 7d2ec8c0e78ee568793e069ef3a6807d2990ecfbcf8019e2f6c9e7cf21e8c8ed

## Versión candidata

### org\.example\.reldoc · apk · 2\.0 (2) · SIMULATED

- SDK 23 → 35 · 2124 bytes · variant release
- ABI arm64-v8a, armeabi-v7a, x86\_64 · modules base
- SHA-256 39dc3cc17db9ef89a7ded2643083c54e5b69287bbc256a284c42f7b5b80b54fc

### Resultados

- [error] NATIVE_MISSING · Falta una biblioteca nativa obligatoria · armeabi-v7a / base / armeabi-v7a · present → missing
  - base / lib/armeabi-v7a/libvoice\.so \| standalone\.apk
  - Restaura el archivo en este módulo y revisa los filtros de ABI y las exclusiones de empaquetado\.
  - armeabi-v7a / base / lib/armeabi-v7a/libvoice\.so — Inicia la reproducción de audio, pausa y reanuda\. Comprueba que se oye el sonido\.

### Cobertura y descargas estimadas

- arm64-v8a · archive\_only \(arm64-v8a\) standalone\.apk → archive\_only \(arm64-v8a\) standalone\.apk
- armeabi-v7a · archive\_only \(armeabi-v7a\) standalone\.apk → archive\_only \(armeabi-v7a\) standalone\.apk
- x86\_64 · archive\_only \(x86\_64\) standalone\.apk → archive\_only \(x86\_64\) standalone\.apk

### Bibliotecas nativas

- arm64-v8a · obligatoria · base / lib/arm64-v8a/libvoice\.so · present → present
- armeabi-v7a · obligatoria · base / lib/armeabi-v7a/libvoice\.so · present → missing
- x86\_64 · obligatoria · base / lib/x86\_64/libvoice\.so · present → present

### Archivo · cambios en bytes comprimidos / sin comprimir

Δ ZIP -164 bytes

- native -34 / -34
- dex +0 / +0
- resources +0 / +0
- assets +0 / +0
- other +0 / +0

### Mayores cambios por archivo (hasta 20)

- lib/armeabi-v7a/libvoice\.so -34 / -34

### Pruebas de procedencia

- AndroidManifest\.xml · candidate · unknown
- lib/armeabi-v7a/libvoice\.so · baseline · unknown

## Verificación

### org\.example\.reldoc · apk · 3\.0 (3) · SIMULATED

- SDK 23 → 35 · 2288 bytes · variant release
- ABI arm64-v8a, armeabi-v7a, x86\_64 · modules base
- SHA-256 ca15d1c865684261e31c61767a271042dbe3545d345bbc979926a980916527b8
- resolved · NATIVE_MISSING · armeabi-v7a / base / lib/armeabi-v7a/libvoice\.so

### Resultados

Sin incidencias.

### Cobertura y descargas estimadas

- arm64-v8a · archive\_only \(arm64-v8a\) standalone\.apk → archive\_only \(arm64-v8a\) standalone\.apk
- armeabi-v7a · archive\_only \(armeabi-v7a\) standalone\.apk → archive\_only \(armeabi-v7a\) standalone\.apk
- x86\_64 · archive\_only \(x86\_64\) standalone\.apk → archive\_only \(x86\_64\) standalone\.apk

### Bibliotecas nativas

- arm64-v8a · obligatoria · base / lib/arm64-v8a/libvoice\.so · present → present
- armeabi-v7a · obligatoria · base / lib/armeabi-v7a/libvoice\.so · present → present
- x86\_64 · obligatoria · base / lib/x86\_64/libvoice\.so · present → present

### Archivo · cambios en bytes comprimidos / sin comprimir

Δ ZIP +0 bytes

- native +0 / +0
- dex +0 / +0
- resources +0 / +0
- assets +0 / +0
- other +0 / +0

### Pruebas de procedencia

- AndroidManifest\.xml · fix · unknown

La presencia de archivos no demuestra que la aplicación arranque ni que funcione el audio. Prueba la versión en el dispositivo.
