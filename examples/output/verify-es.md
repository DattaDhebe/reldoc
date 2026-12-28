# RelDoc · Versión corregida · aprobado · salida 0 · SIMULACIÓN

- Bloqueos 0 · Advertencias 0 · Δ ZIP +0 bytes
- Solo se analizó el archivo. No se comprobó la entrega por dispositivo.
- Resueltas 1 · Persistentes 0 · Nuevas 0 · Sin verificar 0

## Versión de referencia

### org\.example\.reldoc · apk · 1\.0 (1) · SIMULACIÓN

- SDK mínimo 23 · objetivo 35 · 2288 bytes · variante release
- ABI arm64-v8a, armeabi-v7a, x86\_64 · módulos base
- SHA-256 7d2ec8c0e78ee568793e069ef3a6807d2990ecfbcf8019e2f6c9e7cf21e8c8ed

## Versión candidata original

### org\.example\.reldoc · apk · 2\.0 (2) · SIMULACIÓN

- SDK mínimo 23 · objetivo 35 · 2124 bytes · variante release
- ABI arm64-v8a, armeabi-v7a, x86\_64 · módulos base
- SHA-256 39dc3cc17db9ef89a7ded2643083c54e5b69287bbc256a284c42f7b5b80b54fc

### Resultados

- [error] NATIVE_MISSING · Falta una biblioteca nativa obligatoria · armeabi-v7a / base / armeabi-v7a · presente → ausente
  - base / lib/armeabi-v7a/libvoice\.so \| standalone\.apk
  - Revisa los filtros de ABI y los archivos excluidos del paquete\. Restaura la biblioteca en este módulo o añádela si ya faltaba en la versión de referencia\.
  - armeabi-v7a / base / lib/armeabi-v7a/libvoice\.so — Inicia la reproducción, ponla en pausa y reanúdala\. Comprueba que se oye el audio antes y después de la pausa\.

### Cobertura y descargas estimadas

- arm64-v8a · solo archivo \(arm64-v8a\) standalone\.apk → solo archivo \(arm64-v8a\) standalone\.apk
- armeabi-v7a · solo archivo \(armeabi-v7a\) standalone\.apk → solo archivo \(armeabi-v7a\) standalone\.apk
- x86\_64 · solo archivo \(x86\_64\) standalone\.apk → solo archivo \(x86\_64\) standalone\.apk

### Bibliotecas nativas

- arm64-v8a · obligatoria · base / lib/arm64-v8a/libvoice\.so · presente → presente
- armeabi-v7a · obligatoria · base / lib/armeabi-v7a/libvoice\.so · presente → ausente
- x86\_64 · obligatoria · base / lib/x86\_64/libvoice\.so · presente → presente

### Archivo · cambios en bytes comprimidos / sin comprimir

Δ ZIP -164 bytes

- bibliotecas nativas -34 / -34
- dex +0 / +0
- recursos +0 / +0
- archivos de la carpeta assets +0 / +0
- otros +0 / +0

### Mayores cambios por archivo (hasta 20)

- lib/armeabi-v7a/libvoice\.so -34 / -34

### Pruebas de procedencia

- AndroidManifest\.xml · versión candidata · sin confirmar
- lib/armeabi-v7a/libvoice\.so · versión de referencia · sin confirmar

## Verificación

### org\.example\.reldoc · apk · 3\.0 (3) · SIMULACIÓN

- SDK mínimo 23 · objetivo 35 · 2288 bytes · variante release
- ABI arm64-v8a, armeabi-v7a, x86\_64 · módulos base
- SHA-256 ca15d1c865684261e31c61767a271042dbe3545d345bbc979926a980916527b8
- resuelta · NATIVE_MISSING · armeabi-v7a / base / lib/armeabi-v7a/libvoice\.so

### Resultados

Sin incidencias.

### Cobertura y descargas estimadas

- arm64-v8a · solo archivo \(arm64-v8a\) standalone\.apk → solo archivo \(arm64-v8a\) standalone\.apk
- armeabi-v7a · solo archivo \(armeabi-v7a\) standalone\.apk → solo archivo \(armeabi-v7a\) standalone\.apk
- x86\_64 · solo archivo \(x86\_64\) standalone\.apk → solo archivo \(x86\_64\) standalone\.apk

### Bibliotecas nativas

- arm64-v8a · obligatoria · base / lib/arm64-v8a/libvoice\.so · presente → presente
- armeabi-v7a · obligatoria · base / lib/armeabi-v7a/libvoice\.so · presente → presente
- x86\_64 · obligatoria · base / lib/x86\_64/libvoice\.so · presente → presente

### Archivo · cambios en bytes comprimidos / sin comprimir

Δ ZIP +0 bytes

- bibliotecas nativas +0 / +0
- dex +0 / +0
- recursos +0 / +0
- archivos de la carpeta assets +0 / +0
- otros +0 / +0

### Pruebas de procedencia

- AndroidManifest\.xml · versión corregida · sin confirmar

La presencia de archivos no demuestra que la aplicación arranque ni que funcione el audio. Prueba la versión en el dispositivo.
