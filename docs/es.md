# RelDoc en español

**Versión preliminar de la traducción.** Las instrucciones y los mensajes de la versión 0.4 están pendientes de revisión por una persona que domine el español. [Consulta las pruebas de idiomas y accesibilidad](v0.4.md) · [العربية](ar.md)

**¿Qué dispositivos podrían perder una función después de la actualización?** RelDoc compara dos versiones de una aplicación Android o Flutter y comprueba si una tercera versión corrige el problema. Puedes revisar los archivos localmente sin teléfono, cuenta ni conexión a internet una vez instaladas las herramientas.

[**Resolver el reto de RelDoc →**](https://dattadhebe.github.io/reldoc/challenge/?lang=es) Identifica el dispositivo afectado, verifica la corrección y ajusta el límite de descarga. Al completar los tres pasos puedes descargar una tarjeta PNG o copiar el resultado y el enlace sin revelar las respuestas.

[**Probar la demo en el navegador →**](https://dattadhebe.github.io/reldoc/?lang=es) Localiza una biblioteca ausente, verifica la corrección y cambia el límite de descarga sin instalar nada ni subir archivos.

## ¿Por qué usar RelDoc?

En el ejemplo de Android, la descarga para ARMv7 se redujo en 446 bytes porque faltaba `libvoice.so`. RelDoc identificó el perfil afectado y confirmó que la biblioteca volvió a incluirse tras la corrección.

- Detecta pérdidas de compatibilidad con dispositivos y comprueba las bibliotecas de Flutter antes de publicar.
- Fija un límite de crecimiento de la descarga y revisa qué archivos cambiaron.
- Distingue en CI un fallo confirmado de una comprobación incompleta y verifica la nueva compilación con los mismos criterios.

Consulta los [gráficos y resultados](../README.md#benchmarks) y la [comparación con bundletool, Diffuse y APKEditor](comparison.md). Los tiempos de las dos pruebas locales incluyen el arranque de los procesos y excluyen la selección de APK por dispositivo.

## Resultados de la versión 0.3

RelDoc detectó que NewPipe subió el nivel mínimo de API de Android de 21 a 23 y Neo Store de 24 a 26. La tercera versión de cada aplicación mantuvo el cambio. Comparar con la versión original permite ver qué dispositivos siguen sin soporte.

La [evaluación](benchmark-v2.md) incluye 21 versiones de siete proyectos, 14 pares y cinco perfiles. Coincidieron las 123 decisiones previstas. Hubo 105 aprobaciones, 17 bloqueos y un resultado incompleto. Las 72 comparaciones repetidas dieron el mismo resultado.

Un agente de IA independiente preparó las etiquetas antes del análisis. De los 123 casos, 107 usaron APK originales, ocho usaron copias modificadas y ocho usaron archivos de prueba generados. En los dos proyectos reservados para la evaluación final no hubo pérdidas nuevas de soporte en los APK originales. Las bibliotecas obligatorias solo faltaban en las pruebas modificadas o generadas. Estos resultados no garantizan el funcionamiento en un dispositivo real.

Consulta la [tabla por proyecto](../benchmarks/v2/report.md). Con Node.js 24, ejecuta `node benchmarks/v2/check.mjs` desde la raíz del repositorio para comprobar los resultados y el gráfico sin conexión.

## Instalación y primera prueba

Para seguir todos los pasos de la versión 0.4, compila el código fuente de esta versión o usa un paquete que indique `0.4.0`. Ejecuta `reldoc --version` para comprobarlo y `reldoc --locale es --help` para consultar la ayuda. El ZIP de la versión 0.3.1 solo incluye las funciones anteriores.

**Corrección para Windows en la versión 0.3.1.** Si una versión anterior no se inicia porque falta `VCRUNTIME140.dll`, descarga el nuevo ZIP para Windows x64. El ejecutable incorpora el entorno de ejecución de Visual C++. Puedes conservar los perfiles y las políticas que ya usas.

1. Descarga el ZIP de [la última versión](https://github.com/DattaDhebe/reldoc/releases/latest) para Windows x64, Linux x64 o macOS con chip de Apple.
2. Compara el SHA-256 del ZIP con el valor de `SHA256SUMS`. Usa `Get-FileHash` en PowerShell, `sha256sum` en Linux o `shasum -a 256` en macOS.
3. Descomprime el ZIP. En la carpeta extraída, ejecuta `.\reldoc.exe --version` en Windows o `./reldoc --version` en Linux y macOS. Añade esa carpeta a PATH para ejecutar los ejemplos desde otra carpeta.

Para compilar el programa, instala [Rust con rustup](https://rustup.rs/) y las herramientas de compilación de tu sistema. Desde la raíz del repositorio ejecuta `cargo install --locked --path .`. Comprueba que `reldoc --version` funciona. Para desinstalarlo usa `cargo uninstall reldoc`.

### Configura una comprobación repetible

En una carpeta nueva, ejecuta las líneas por separado en PowerShell o en una terminal POSIX. Los APK de esta prueba son **simulados**. Los códigos esperados son **0, 0, 0, 1, 0**. Continúa después del fallo intencional de `compare`.

```sh
reldoc init --out config --locale es
reldoc doctor --mode apk --locale es --format json
reldoc demo --out demo --locale es
reldoc compare demo/good.apk demo/broken.apk --policy config/android.json --devices config/devices --locale es --format json
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy config/android.json --devices config/devices --locale es --format json
```

Busca `NATIVE_MISSING` en `armv7-es` y la ruta `lib/armeabi-v7a/libvoice.so`. La corrección debe figurar como `resolved` en `verification.changes`. Para leer texto, quita `--format json`. `init` solo escribe en una carpeta nueva o vacía y conserva los archivos existentes.

Revisa los cuatro perfiles y sustituye `libvoice.so` en `config/android.json` por tus bibliotecas. Para una versión de producción de Flutter, usa `config/flutter.json` con `libflutter.so` y `libapp.so`. En `required_profiles` indica los nombres exactos de los archivos sin `.json`. Si ambas versiones excluyen un perfil obligatorio, `PROFILE_UNSUPPORTED` bloquea la entrega con código 1. Si se pierde la compatibilidad, solo aparece `SUPPORT_LOST` para esa pérdida. Si falta el perfil o su evidencia, el código 2 conserva los fallos confirmados. Omitir la lista mantiene el comportamiento anterior.

`doctor` solo comprueba los requisitos. Para APK independientes no hace falta Java. Para seleccionar APK de un AAB, [instala Java 17 y bundletool](android.md) y ejecuta `reldoc doctor --mode aab-device --locale es`. Corrige los errores antes de comparar. Usa la misma configuración en local y en [GitHub Actions](../examples/ci/README.md#comprobar-una-versión-en-github-actions). [Pruebas de v0.2](v0.2.md) · [Seguridad y firma de prueba](../SECURITY.md#informar-de-un-problema-de-seguridad)

### Lee la decisión en la terminal

Con los archivos de la prueba anterior, ejecuta cada línea por separado. La primera devuelve 1 y la segunda, 0.

```sh
reldoc compare demo/good.apk demo/broken.apk --policy config/android.json --devices config/devices --format summary --locale es
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy config/android.json --devices config/devices --format summary --locale es
```

El resumen muestra hasta ocho incidencias, primero las que bloquean la entrega. En `verify`, los bloqueos, la compatibilidad y la diferencia de tamaño del ZIP corresponden a la corrección frente a la versión de referencia. Las incidencias se clasifican como resueltas, persistentes, nuevas o sin verificar. Los informes en texto y Markdown muestran hasta 20 cambios de tamaño. Usa `--format json` para consultar la lista completa.

Si la nueva compilación selecciona otra ABI, el archivo original puede quedar sin verificar. El código 2 indica que faltan pruebas, aunque no haya bloqueos confirmados. Revisa la ruta y las dos ABI antes de repetir el análisis. Para activar el [resumen en español en GitHub Actions](../examples/ci/README.md#idioma-del-resumen), selecciona `es` o configura `RELDOC_LOCALE=es` en tu flujo de trabajo.

## Demostración sin perfiles

La demostración genera APK **simulados** en un directorio nuevo. El primer informe debe indicar un fallo en ARMv7. La verificación debe terminar con éxito. Puedes consultar un [informe de ejemplo](../examples/output/verify-es.md).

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
- **2** — Hay datos inválidos o faltan pruebas. Revisa los errores aunque también se haya identificado un fallo.

En este ejemplo, `NATIVE_MISSING` indica que falta `lib/armeabi-v7a/libvoice.so`. El estado `resolved` confirma que el archivo volvió al paquete. Instala la versión real en un dispositivo representativo y prueba el inicio, la reproducción, la pausa y la reanudación.

Para un APK de Flutter en modo de publicación, añade `--flutter` y comprueba `libapp.so` y `libflutter.so`. Para analizar la entrega de un AAB, configura Java 17 y la versión indicada de [bundletool](android.md). Desde la raíz del repositorio, con los archivos de esa guía disponibles, ejecuta lo siguiente en cualquiera de las dos terminales.

```sh
reldoc compare target/android/good.aab target/android/broken.aab --devices examples/devices --policy examples/android/policy.json --locale es-MX
```

La opción `--locale` elige el idioma de los mensajes. Los idiomas y las arquitecturas que se usan para seleccionar los APK proceden de cada perfil de dispositivo. Su orden se conserva. Los perfiles son ejemplos y no describen la cuota de mercado de ningún país.

Los identificadores, los nombres de los campos JSON, las unidades en bytes y los códigos de salida son estables. Usa `--locale es-MX` para español o `--locale ar-EG` para árabe. Si falta una traducción, se usa el inglés. Se conservan los estados técnicos como `unverified` en JSON. En las ocho herramientas [MCP](mcp.md), indica `"locale": "es"` en cada solicitud. Consulta la [política](policy.md) y la [guía de incidencias](troubleshooting.md).

Si el comando no puede abrir el archivo, revisa la ruta y los permisos con `reldoc inspect demo/good.apk --locale es` y sustituye la ruta por la de tu archivo. Usa dos APK independientes o dos AAB de la misma aplicación y variante. Si falla la selección para un dispositivo, comprueba `RELDOC_JAVA`, `RELDOC_BUNDLETOOL`, los permisos y el espacio temporal con `reldoc doctor --mode aab-device --locale es`. Repite la comparación sin cambiar la política ni el perfil.

Si se desconoce la entrega de una biblioteca solicitada, incluso si es opcional, el análisis queda incompleto y devuelve 2. La pérdida confirmada de una biblioteca opcional genera una advertencia. Consulta los [resultados y límites de la evaluación](benchmark.md).

¿Quieres contribuir por primera vez? [Explica en español cómo cambia el resultado con un byte menos](https://github.com/DattaDhebe/reldoc/issues/1). Solo necesitas revisar los datos publicados.

## Añadir un idioma

1. Copia [el catálogo inglés](../locales/en.json) a un archivo UTF-8 en `locales`. Usa el código del idioma en el nombre del archivo.
2. Conserva las claves de cada regla. Traduce el mensaje, la acción recomendada y la prueba. Mantén los identificadores de las bibliotecas, las rutas y los comandos.
3. Registra el catálogo en [messages.rs](../src/messages.rs) y añade los encabezados correspondientes en [render.rs](../src/render.rs). Para una variante regional como `es-MX`, busca primero el idioma principal y después usa el inglés cuando falte una traducción.
4. Amplía las pruebas de [CLI](../tests/cli.rs) y [MCP](../tests/mcp.rs) para confirmar que las traducciones conservan el resultado, el orden, los números y las pruebas. Ejecuta `node scripts/verify.mjs --offline` después de descargar las dependencias.

[Volver a la guía principal](../README.md) · [♡ Patrocinar RelDoc](https://github.com/sponsors/DattaDhebe)
