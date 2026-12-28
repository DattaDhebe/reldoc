# Revisión de RelDoc en español

**Estado pendiente de revisión humana.** Esta lista sirve para que una persona que domine el español compruebe la versión indicada en el registro final. Una prueba automatizada o una revisión asistida por IA no cuentan como aprobación humana.

## 1. Instalar y comprobar una corrección

- [ ] Sigue la [guía en español](../es.md#instalación-y-primera-prueba) sin consultar la versión inglesa. Anota la versión que devuelve `reldoc --version` y revisa la ayuda de `reldoc --locale es --help`. Si compilas desde el código fuente, anota también el identificador del commit.
- [ ] En una carpeta nueva, ejecuta las cinco instrucciones de la [primera prueba](../es.md#configura-una-comprobación-repetible) y los dos [resúmenes](../es.md#lee-la-decisión-en-la-terminal). Conserva los archivos para el ejercicio siguiente. Los códigos esperados son `0, 0, 0, 1, 0` y después `1, 0`.
- [ ] Explica qué le ocurrió a `lib/armeabi-v7a/libvoice.so` en `armv7-es` y qué significa `resolved`. Comprueba que las instrucciones distinguen la presencia del archivo en el paquete de una prueba de reproducción en un dispositivo.

## 2. Comprobar un resultado incompleto

En la misma carpeta, guarda este JSON en un archivo nuevo llamado `revision.json`. La política exige un segundo perfil, `arm64-ar`, que vas a omitir en la primera comparación.

```json
{
  "schema_version": 1,
  "required_profiles": ["armv7-es", "arm64-ar"],
  "libraries": [{"module": "base", "name": "libvoice.so", "required": true}]
}
```

Ejecuta las líneas por separado en PowerShell o en una terminal POSIX. Los dos primeros comandos devuelven errores intencionados.

```sh
reldoc compare demo/good.apk demo/broken.apk --policy revision.json --devices config/devices/armv7-es.json --locale es-MX --format json
reldoc compare demo/good.apk demo/broken.apk --policy revision.json --devices config/devices --locale es-MX --format json
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy revision.json --devices config/devices --locale es-MX --format json
```

- [ ] La primera comparación devuelve `2`. El mensaje de `EVIDENCE_MISSING` debe indicar cómo aportar el perfil que falta. El fallo confirmado `NATIVE_MISSING` sigue visible. Comprueba que queda claro por qué se debe detener la publicación.
- [ ] La segunda devuelve `1`. Ahora hay datos suficientes y aún falta la biblioteca. La verificación devuelve `0` tras la corrección. Revisa los mensajes, las acciones propuestas y las pruebas del [catálogo español](../../locales/es.json) para las seis reglas.
- [ ] Repite una comparación con `--locale es-419`. Comprueba que el idioma del informe no altera las rutas, los identificadores, el orden de `supportedLocales`, los tamaños en bytes ni el código de salida.

## 3. Revisar el navegador

Usa las páginas de la versión que estás revisando. Para probar una copia local con Python 3, abre otra terminal en la raíz del repositorio y ejecuta `python -m http.server 8080 --bind 127.0.0.1 --directory docs`. Abre `http://127.0.0.1:8080/?lang=es` y `http://127.0.0.1:8080/challenge/?lang=es`. Cierra el servidor con `Ctrl+C` al terminar.

- [ ] Recorre la demostración y el reto con el teclado. Comprueba que se entiende qué perfil se ha seleccionado y qué botón permite continuar. Repite la prueba en una ventana estrecha.
- [ ] Introduce `66395` y después `66396`, sin separadores. Comprueba que las instrucciones describen el **aumento** del tamaño de la descarga. En este ejemplo, el primer límite bloquea la publicación y el segundo la permite.
- [ ] Si pruebas un lector de pantalla, registra el programa, la versión y la voz. Anota qué anuncia al cambiar de idioma, al elegir un perfil, al cometer un error y al avanzar de paso. Si no lo pruebas, deja esa comprobación pendiente.

## Registro de la revisión

Copia esta tabla en el registro del equipo. Incluye solo datos que puedas compartir. Para cada problema, indica la pantalla o el comando, el texto observado, el riesgo de confusión y una redacción alternativa. Repite el paso afectado tras corregirlo.

| Dato | Resultado |
| --- | --- |
| Versión revisada, commit y fecha | Pendiente |
| Persona revisora y variante de español | Pendiente |
| Sistema operativo, terminal y navegador | Pendiente |
| Pasos realizados y omitidos | Pendiente |
| Problemas detectados y correcciones comprobadas | Pendiente |
| Prueba con lector de pantalla | Pendiente |
| Aprobación explícita de la traducción por la persona revisora | Pendiente |
