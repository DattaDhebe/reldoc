# RelDoc en español

**Traducción preliminar.** Las instrucciones y los mensajes están pendientes de revisión por una persona que domine el español. [Guía para revisar la traducción](reviews/es.md) · [Pruebas de idiomas y accesibilidad](v0.4.md) · [العربية](ar.md)

**¿Qué dispositivos podrían perder una función después de la actualización?** RelDoc compara dos versiones de una aplicación Android o Flutter y comprueba si una tercera versión corrige el problema. Puedes revisar los archivos localmente sin teléfono, cuenta ni conexión a internet una vez instaladas las herramientas.

[**Novedades de RelDoc 0.5.0 →**](https://dattadhebe.github.io/reldoc/releases/0.5.0/?lang=es) Consulta cómo se acelera la comparación de varios dispositivos y qué cambió en la demo.

[**Resolver el reto de RelDoc →**](https://dattadhebe.github.io/reldoc/challenge/?lang=es) Identifica el dispositivo afectado, verifica la corrección y ajusta el límite de descarga. Al completar los tres pasos puedes descargar una tarjeta PNG o copiar el resultado y el enlace sin revelar las respuestas.

[**Probar la demo en el navegador →**](https://dattadhebe.github.io/reldoc/?lang=es) Localiza una biblioteca ausente, verifica la corrección y cambia el límite de descarga sin instalar nada ni subir archivos.

## ¿Por qué usar RelDoc?

En el [ejemplo de Android](android.md), el tamaño estimado de la descarga para ARMv7 se redujo en 446 bytes en Windows y macOS porque faltaba `libvoice.so`. Al compilar el ejemplo en Linux, la reducción fue de 431 bytes. En los tres sistemas, RelDoc identificó el perfil afectado y confirmó que la biblioteca volvió a incluirse. [Consulta las mediciones por sistema](verification.md#native-checks-for-v050).

**Revisar varios dispositivos en menos tiempo.** En una prueba en Windows con dos AAB de ejemplo y 16 perfiles, la mediana del tiempo de comparación tras el calentamiento bajó de 34,01 segundos con la versión 0.4.0 a 7,46 segundos con la 0.5.0 compilada desde el código fuente. La prueba alternó las versiones y obtuvo informes JSON idénticos. [Consulta las mediciones y sus límites](performance.md). [Prueba la interfaz con un lector de pantalla](screen-reader.md#spanish).

- Detecta pérdidas de compatibilidad con dispositivos y comprueba las bibliotecas de Flutter antes de publicar.
- Limita el aumento del tamaño de la descarga y revisa qué archivos cambiaron.
- Distingue un fallo confirmado de una comprobación incompleta en la integración continua (CI). Verifica la corrección con la misma versión de referencia, los mismos perfiles y la misma política.

Consulta los [gráficos y resultados](../README.md#benchmarks) y la [comparación con bundletool, Diffuse y APKEditor](comparison.md). Los tiempos de las dos pruebas locales incluyen el arranque de los procesos y excluyen la selección de APK por dispositivo.

## Resultados de la versión 0.3

RelDoc detectó que NewPipe subió el nivel mínimo de API de Android de 21 a 23 y Neo Store de 24 a 26. La tercera versión de cada aplicación mantuvo el cambio. Comparar con la versión original permite ver qué dispositivos siguen sin soporte.

La [evaluación](benchmark-v2.md) incluye 21 versiones de siete proyectos, 14 pares de versiones y cinco perfiles. Los 123 resultados coincidieron con los previstos. Hubo 105 aprobaciones, 17 bloqueos y un resultado incompleto. Al repetir 72 comparaciones, cada una dio el mismo resultado que en la primera ejecución.

Un agente de IA independiente preparó las etiquetas antes del análisis. De los 123 casos, 107 usaron APK originales, ocho usaron copias modificadas y ocho usaron archivos de prueba generados. En los dos proyectos reservados para la evaluación final no hubo pérdidas nuevas de soporte en los APK originales. Las bibliotecas obligatorias solo faltaban en las pruebas modificadas o generadas. Estos resultados no garantizan el funcionamiento en un dispositivo real.

Consulta la [tabla por proyecto](../benchmarks/v2/report.md). Con Node.js 24, ejecuta `node benchmarks/v2/check.mjs` desde la raíz del repositorio para comprobar los resultados y el gráfico sin conexión.

## Instalación y primera prueba

Esta guía corresponde a RelDoc `0.5.0`. Si vienes de la versión 0.4.0, puedes conservar tus políticas, perfiles de dispositivo e integraciones MCP.

### Instalar desde un ZIP

1. En [GitHub Releases](https://github.com/DattaDhebe/reldoc/releases), busca [v0.5.0](https://github.com/DattaDhebe/reldoc/releases/tag/v0.5.0). Descarga `SHA256SUMS` y el archivo `reldoc-0.5.0-<plataforma>.zip` de esa versión. Elige `x86_64-pc-windows-msvc` para Windows x64, `x86_64-unknown-linux-gnu` para Linux x64 o `aarch64-apple-darwin` para macOS con chip de Apple. También puedes [compilar desde el código fuente](#compilar-desde-el-código-fuente).
2. Calcula la suma SHA-256 del ZIP con `Get-FileHash` en PowerShell, `sha256sum` en Linux o `shasum -a 256` en macOS. Compara el resultado con la línea de `SHA256SUMS` que lleva el mismo nombre de archivo. Si no coincide, detente y vuelve a descargar los dos archivos de la misma versión.
3. Extrae el ZIP en una carpeta nueva. Entra en la carpeta `reldoc-0.5.0` que contiene el ejecutable. Ejecuta `.\reldoc.exe --version` en PowerShell o `./reldoc --version` en Linux y macOS. Comprueba que aparece `reldoc 0.5.0` y añade esa carpeta a `PATH`.
4. Abre otra terminal y ejecuta `reldoc --version` y `reldoc --locale es --help`. Si aparece una versión anterior, revisa el orden de las carpetas en `PATH`.

Si una versión anterior para Windows no se inicia porque falta `VCRUNTIME140.dll`, instala el ZIP actual. Desde la versión 0.3.1, el ejecutable para Windows incluye el entorno de ejecución de Visual C++. Puedes conservar tus perfiles y políticas.

Para desinstalar la versión del ZIP, guarda tus informes, quita la carpeta de `PATH` y elimina la carpeta extraída.

### Compilar desde el código fuente

Instala [Rust con rustup](https://rustup.rs/) y las herramientas de compilación de tu sistema. Desde la raíz del repositorio ejecuta `cargo install --locked --path .`. Comprueba que `reldoc --version` funciona. Si no se encuentra el comando, añade la carpeta de Cargo a `PATH`. Suele ser `~/.cargo/bin` en Linux y macOS o `$HOME\.cargo\bin` en Windows. Para desinstalarlo usa `cargo uninstall reldoc`.

### Configura una comprobación repetible

En una carpeta nueva, ejecuta las líneas por separado en PowerShell o en una terminal POSIX. Los APK de esta prueba son **simulados**. Los códigos esperados son **0, 0, 0, 1, 0**. Continúa después del fallo intencional de `compare`.

```sh
reldoc init --out config --locale es
reldoc doctor --mode apk --locale es --format json
reldoc demo --out demo --locale es
reldoc compare demo/good.apk demo/broken.apk --policy config/android.json --devices config/devices --locale es --format json
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy config/android.json --devices config/devices --locale es --format json
```

1. `init` crea dos políticas y cuatro perfiles de dispositivo. Usa una carpeta nueva o vacía para que el comando pueda escribir sin sobrescribir archivos.
2. En la respuesta de `doctor`, comprueba que `ready` sea `true`. Esto confirma que el entorno está preparado para analizar APK independientes. No indica que una versión de tu aplicación haya superado la revisión.
3. `demo` genera tres APK simulados. En `comparison.findings` del informe de `compare`, busca `NATIVE_MISSING`, el perfil `armv7-es` y la ruta `lib/armeabi-v7a/libvoice.so`.
4. En el informe de `verify`, revisa `verification.changes`. La incidencia debe figurar como `resolved`. La sección `comparison` conserva el fallo de la versión candidata. La comparación de la versión corregida con la misma referencia está en `verification.comparison`.

Conserva los archivos de ejemplo sin cambios hasta que hayas probado los dos resúmenes. Para leer el informe en texto, quita `--format json`.

Para analizar APK independientes no hace falta Java. Para comprobar qué APK recibe cada dispositivo a partir de un Android App Bundle (AAB), [instala el JDK 17 y bundletool](android.md) y ejecuta `reldoc doctor --mode aab-device --locale es`. Corrige los errores antes de comparar. Usa la misma configuración en local y en [GitHub Actions](../examples/ci/README.md#comprobar-una-versión-en-github-actions). [Pruebas de v0.2](v0.2.md) · [Seguridad y firma de prueba](../SECURITY.md#informar-de-un-problema-de-seguridad)

### Lee la decisión en la terminal

Con los archivos de la prueba anterior, ejecuta cada línea por separado. La primera devuelve 1 y la segunda, 0.

```sh
reldoc compare demo/good.apk demo/broken.apk --policy config/android.json --devices config/devices --format summary --locale es
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy config/android.json --devices config/devices --format summary --locale es
```

El resumen muestra hasta ocho incidencias, primero las que bloquean la entrega. En `verify`, los bloqueos, la compatibilidad y la diferencia de tamaño del ZIP corresponden a la corrección frente a la versión de referencia. Las incidencias se clasifican como resueltas, persistentes, nuevas o sin verificar. Los informes en texto y Markdown muestran hasta 20 cambios de tamaño. Usa `--format json` para consultar la lista completa.

Si la versión corregida selecciona otra ABI (interfaz binaria de aplicación), el archivo original puede quedar sin verificar. En ese caso, busca en `verification.comparison.errors` la ruta original y la ABI seleccionada. Repite el análisis con el mismo perfil y una compilación que seleccione la ABI original. Si la aplicación deja de ser compatible con el dispositivo, la pérdida de compatibilidad también debe resolverse.

Para activar el [resumen en español en GitHub Actions](../examples/ci/README.md#idioma-del-resumen), selecciona `es` o configura `RELDOC_LOCALE=es` en tu flujo de trabajo.

### Adaptar la configuración a tu aplicación

Una vez terminada la prueba, revisa los cuatro perfiles. En `config/android.json`, sustituye `libvoice.so` por las bibliotecas que necesite tu aplicación. Si no depende de bibliotecas nativas, puedes omitir la lista `libraries`. Para una versión de producción de Flutter, usa `config/flutter.json`. Esta política exige `libflutter.so` y `libapp.so` en el módulo `base` para cada ABI aplicable. También puedes activar esa comprobación con `--flutter`.

En `required_profiles` indica qué perfiles debe admitir tu aplicación. Usa el nombre exacto del archivo sin la extensión final `.json` y respeta las mayúsculas y minúsculas. Los ejemplos de Android y Flutter exigen `armv7-es` y `arm64-ar`, respectivamente. Sustituye esos nombres por los de tus perfiles antes de usar la política en CI.

| Situación | Qué indica RelDoc | Qué revisar |
| --- | --- | --- |
| Ninguna de las dos versiones admite un perfil obligatorio | `PROFILE_UNSUPPORTED` | Nivel mínimo de API y arquitecturas admitidas |
| Un perfil antes compatible deja de serlo | `SUPPORT_LOST` | Nivel mínimo de API y filtros de ABI |
| Falta un perfil obligatorio o no se puede comprobar la entrega | `EVIDENCE_MISSING` | Nombre, permisos, campos del JSON y herramientas de análisis |

Si omites `required_profiles`, se sigue detectando la pérdida de compatibilidad de los perfiles indicados con `--devices`. Un perfil que ambas versiones excluyen seguirá apareciendo en el informe, pero esa exclusión por sí sola no bloqueará la publicación.

## Demostración sin perfiles

Esta segunda demostración es independiente de la anterior. Elige uno de los dos bloques y ejecútalo en una carpeta nueva. Los APK son **simulados**. La comparación debe indicar un fallo en ARMv7 y la verificación debe terminar con éxito. Sin perfiles, RelDoc comprueba el contenido del archivo para cada ABI y no estima la descarga por dispositivo. Puedes consultar un [informe de ejemplo](../examples/output/verify-es.md).

### Terminal POSIX

```sh
reldoc demo --out "./prueba local" --locale es
cd "./prueba local"
reldoc inspect good.apk --locale es
reldoc compare good.apk broken.apk --policy policy.json --locale es || test "$?" -eq 1
reldoc verify good.apk broken.apk fixed.apk --policy policy.json --locale es --format markdown
```

### PowerShell

```powershell
reldoc demo --out ".\prueba local" --locale es
Set-Location ".\prueba local"
reldoc inspect good.apk --locale es
reldoc compare good.apk broken.apk --policy policy.json --locale es
if ($LASTEXITCODE -ne 1) { throw 'Se esperaba un fallo en ARMv7' }
reldoc verify good.apk broken.apk fixed.apk --policy policy.json --locale es --format markdown
if ($LASTEXITCODE -ne 0) { throw 'La verificación falló' }
```

## Interpretar el resultado

- **0** — Las comprobaciones solicitadas terminaron sin bloqueos.
- **1** — Se confirmó un incumplimiento de la política. Por defecto, las advertencias no bloquean la publicación. Puedes activar `--deny-warnings`.
- **2** — Hay datos de entrada no válidos o faltan datos para completar la comprobación. Este código tiene prioridad sobre el 1. Conserva los fallos ya confirmados y revisa los errores antes de repetir el análisis.

En este ejemplo, `NATIVE_MISSING` indica que falta `lib/armeabi-v7a/libvoice.so`. El estado `resolved` confirma que el archivo volvió al paquete. Puede haber otros problemas aunque esta incidencia esté resuelta. En CI, detén la publicación si el código de salida es 1 o 2.

Una biblioteca opcional que antes estaba presente y ahora falta genera una advertencia (`NATIVE_OPTIONAL`). Si no se puede comprobar la entrega de una biblioteca solicitada, incluso si es opcional, el análisis queda incompleto y devuelve 2.

La presencia del archivo en el paquete no garantiza que la aplicación pueda cargarlo. Instala tu aplicación real en un dispositivo representativo y prueba el arranque y las funciones afectadas. Para una biblioteca de audio, inicia la reproducción, ponla en pausa y reanúdala.

**¿Por qué importa un solo byte?** En [otra prueba](evidence/windows-2026-12-27.txt), al comparar `good.aab` con `growth.aab`, la descarga estimada pasó de 5729 a 72 125 bytes en cada uno de los dos perfiles ARM64. En ARMv7 y x86-64 el tamaño no cambió. RelDoc aplica el límite a cada perfil por separado. Con un límite de **66 396 bytes**, los cuatro cumplen porque se admite la igualdad. Si lo bajas a **66 395 bytes**, solo los dos perfiles ARM64 superan el límite por un byte.

## Comprobar la entrega de un AAB

Sigue la [guía de Android](android.md) para configurar el JDK 17, verificar `bundletool-all-1.18.3.jar` y generar los AAB de ejemplo. Desde la raíz del repositorio, ejecuta cada línea por separado. Si `doctor` devuelve 0, continúa con la comparación, que debe devolver 1, y con la verificación, que debe devolver 0.

```sh
reldoc doctor --mode aab-device --locale es-MX
reldoc compare target/android/good.aab target/android/broken.aab --devices examples/devices --policy examples/android/policy.json --locale es-MX
reldoc verify target/android/good.aab target/android/broken.aab target/android/fixed.aab --devices examples/devices --policy examples/android/policy.json --locale es-MX
```

Sin `--devices`, RelDoc solo analiza el contenido del AAB. Con perfiles, bundletool selecciona los APK y calcula una estimación de la descarga para cada dispositivo compatible. La descarga real desde la tienda puede variar.

Con el JDK 17 completo, si hay varios perfiles compatibles con un AAB, RelDoc usa un único proceso Java para seleccionar los APK y calcular el tamaño de descarga de cada perfil por separado. El proceso termina antes de analizar el siguiente AAB. RelDoc no reutiliza los resultados entre ejecuciones. Si solo hay un perfil compatible o Java no detecta el módulo `jdk.compiler`, RelDoc ejecuta los comandos de bundletool por separado.

El análisis de la entrega tiene un límite total de 600 segundos. Con el proceso compartido, cada perfil dispone de 120 segundos para la extracción y el cálculo del tamaño en conjunto. El primer perfil incluye también el tiempo de arranque. Con comandos separados, el límite es de 120 segundos por comando. Si se agota el tiempo, el análisis queda incompleto (código 2). Repite la comprobación con menos perfiles por solicitud.

Para limitar el aumento del tamaño de la descarga, configura `max_download_growth_bytes` en la [política](policy.md). Para cada dispositivo, RelDoc resta el máximo estimado de la versión de referencia al máximo estimado de la candidata. Si el aumento es igual al límite, la comprobación se supera. Si es mayor, se genera `DOWNLOAD_GROWTH`. Por ejemplo, en la prueba de tamaño del navegador, un aumento de `66396` bytes pasa con un límite de `66396` y falla con `66395`. Este límite exige dos AAB y perfiles de dispositivo.

En la [demo del navegador](https://dattadhebe.github.io/reldoc/?lang=es), introduce un número entero entre `0` y `100000` bytes. Si el valor no es válido, la demo borra el resultado anterior y desactiva los botones **Comando CLI** y **Descargar JSON**. Corrige el valor o pulsa **Restaurar el último límite válido**.

## Idioma y solución de problemas

La opción `--locale` elige el idioma de los mensajes. Para seleccionar los APK, RelDoc usa las listas `supportedLocales` y `supportedAbis` de cada perfil de dispositivo en el orden indicado. Cambiar el idioma del informe conserva ambas listas. Los perfiles son ejemplos y no describen la cuota de mercado de ningún país.

Los identificadores, los nombres de los campos JSON, las unidades en bytes y los códigos de salida son estables. Usa `--locale es-MX` para español o `--locale ar-EG` para árabe. Si falta una traducción, se usa el inglés. Se conservan los estados técnicos como `unverified` en JSON. En las ocho herramientas [MCP](mcp.md), indica `"locale": "es"` en cada solicitud. Consulta la [política](policy.md) y la [guía de incidencias](troubleshooting.md).

Si el comando no puede abrir el archivo, revisa la ruta y los permisos con `reldoc inspect demo/good.apk --locale es` y sustituye la ruta por la de tu archivo. Usa dos APK independientes o dos AAB de la misma aplicación y variante. Si falla la selección para un dispositivo, comprueba `RELDOC_JAVA`, `RELDOC_BUNDLETOOL`, los permisos y el espacio temporal con `reldoc doctor --mode aab-device --locale es`. Repite la comparación sin cambiar la política ni el perfil.

Si `doctor` devuelve 2, corrige el problema de configuración antes de continuar. Con `--format json`, busca las entradas de `checks` cuyo `status` sea `error` y sigue la indicación de `next_step`. Si el análisis se interrumpe antes de generar un informe, lee el error de la terminal y comprueba el comando y los archivos de entrada. Consulta los [resultados y límites de la evaluación](benchmark.md).

¿Quieres contribuir por primera vez? [Explica en español cómo cambia el resultado con un byte menos](https://github.com/DattaDhebe/reldoc/issues/1). Solo necesitas revisar los datos publicados.

## Añadir un idioma

1. Copia [el catálogo inglés](../locales/en.json) a un archivo UTF-8 en `locales`. Usa el código del idioma en el nombre del archivo.
2. Conserva las claves de cada regla. Traduce el mensaje, la acción recomendada y la prueba. Mantén los identificadores de las bibliotecas, las rutas y los comandos.
3. Registra el catálogo en [messages.rs](../src/messages.rs) y añade los encabezados correspondientes en [render.rs](../src/render.rs). Para una variante regional como `es-MX`, busca primero el idioma principal y después usa el inglés cuando falte una traducción.
4. Amplía las pruebas de [CLI](../tests/cli.rs) y [MCP](../tests/mcp.rs) para confirmar que las traducciones conservan el resultado, el orden, los números y las pruebas. Ejecuta `node scripts/verify.mjs --offline` después de descargar las dependencias.

[Volver a la guía principal](../README.md) · [♡ Patrocinar RelDoc](https://github.com/sponsors/DattaDhebe)
