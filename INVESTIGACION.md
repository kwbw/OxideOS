# Evaluación técnica para OxideOS

## Decisión de arquitectura

Mantener cada aplicación como proceso independiente. Empezar con versiones fijadas y un lanzador sin privilegios que reciba rutas explícitas. El objetivo es poder retirar un componente sin perder el escritorio ni los documentos. No hay todavía evidencia de menor consumo.

## WinRust

[Revisión analizada](https://github.com/Lemxy/WinRust/tree/929081cf3b1c0ba4fa866b2d5e95cd5f94d9eba6). Las rutas siguientes son relativas a esa revisión.

| Código | Hallazgo | Decisión |
|---|---|---|
| plugins/photoview/src/main.rs | Usa WIC, decodifica la imagen visible y evita precargar las vecinas. Orden alfabético simple. El manifiesto depende de common. | Primer candidato. Compilar en su workspace. Medir navegación en carpetas grandes y comprobar orden foto2/foto10. |
| plugins/rust-explorer/Cargo.toml | Integración Win32 con Shell, red, registro, archivos comprimidos y pruebas con otra implementación ZIP. | Evaluar en ventana independiente. Probar papelera, colisiones, UNC, rutas largas y cancelación antes de asociar carpetas. |
| src/install/trial.rs | Ejecuta la barra temporalmente y recupera la original. | Adaptar el patrón de prueba temporal. Simular cierre inesperado y verificar que se recuperan barra y teclado. |
| common/src/journal.rs y src/install/journal.rs | Registra el valor previo antes de modificarlo, distingue ausencia de valor y reproduce en orden inverso. Guarda el registro en una ubicación protegida. | Adoptar el patrón. Añadir detección de cambios hechos por el usuario entre instalación y reversión. Nunca aceptar instrucciones elevadas desde carpetas editables por usuarios. |
| src/install/search.rs | El buscador NTFS puede desactivar Windows Search. | Excluir de la primera instalación. Evaluar por separado la búsqueda del menú Inicio y el consumo al indexar. |
| src/update/mod.rs | Tarea SYSTEM al arranque y diaria, manifiesto firmado y comprobación de hashes. | No reutilizar la tarea ni las claves de otro proyecto. Empezar con actualizaciones manuales verificadas. |

El instalador comparte lógica entre interfaz y CLI. Revisar src/install/session.rs antes de cualquier elevación para distinguir la cuenta del escritorio de la cuenta administrativa. El propio README advierte que el instalador no está firmado. Para evaluar el conjunto completo, usar una VM con punto de control.

## WordCraft

[Revisión analizada](https://github.com/storytold/wordcraft/tree/7ba58e890c8dbc48b57de9e65a140de6851d90c4).

- **Formato.** crates/docx/src/lib.rs adapta craft-docx y craft-wordmodel al modelo de WordCraft mediante model_bridge. Copiar ese directorio no basta. Para una vista previa estudiar primero las dependencias del lector. Para edición conservar la aplicación completa y abrir una copia del documento.
- **Edición.** crates/engine/src/lib.rs centraliza acciones en CommandSpec con identificadores como format.bold. Los menús y atajos comparten la sesión. Aplicar esa idea a los comandos de OxideOS. No habilitar canales de control remoto como requisito del editor.
- **Paginación.** crates/layout/src/lib.rs separa composición de líneas, caché por revisión de párrafo, columnas y saltos. Comparar con las mismas fuentes y dimensiones de página antes de atribuir diferencias al lector.
- **Imágenes.** crates/geom/src/pixels.rs calcula tamaños con multiplicación comprobada, limita decodificación a 512 MiB y rasterización a 100 millones de píxeles. Son límites por operación. Medir también el pico acumulado al abrir varios documentos.
- **Mantenimiento.** Cargo.toml fija revisiones externas de egui y winit. Mantener Cargo.lock, inventariar esas dependencias y verificar compilación limpia antes de personalizar la interfaz. Evitar un fork permanente hasta identificar una carencia reproducible.
- **Compatibilidad.** crates/docx/tests/it incluye texto bidireccional, citas, controles de contenido y XML personalizado. Crear un corpus propio con esos casos, tablas multipágina, imágenes y comentarios. Abrir, editar una palabra, guardar con otro nombre y reabrir en Word. Comparar texto, relaciones OOXML, comentarios, paginación y PDF por página. Registrar cualquier pérdida incluso si la vista inicial parece correcta.

## Licencias y distribución

Ambos proyectos declaran MIT o Apache-2.0 para su código principal. Antes de redistribuir, registrar por componente origen, revisión, licencia elegida, modificaciones y avisos. Revisar también vendor, dependencias y recursos. WordCraft excluye expresamente la marca y logos ArtCraft en NOTICE y enumera fuentes de terceros en ATTRIBUTION.md. Usar identidad propia. Mantener fuera de Git los archivos de Windows y los documentos privados.

## Evidencia y criterios de avance

En Windows se compilaron directamente con rustc dos módulos aislados. Pasaron 6 pruebas del registro de WinRust y 3 de cálculo de imágenes de WordCraft. Ejecutar verificar.ps1 con las rutas de ambos clones en las revisiones indicadas. No valida el instalador, la reversión real, la apertura DOCX ni el rendimiento.

1. Clonar una VM base en dos con igual RAM, CPU, disco, fuentes y versión de Windows. Registrar estado de actualizaciones y dejar terminar la indexación.
2. Medir cinco arranques en frío y diez aperturas en caliente por aplicación. Registrar mediana, rango, memoria privada del árbol de procesos, CPU en reposo y tiempo hasta interacción. Repetir con el mismo corpus.
3. Instalar un componente por vez. Simular interrupción, reinicio y desinstalación. Comparar servicios, tareas, asociaciones y registro con la línea base. Exigir recuperación sin cambios residuales imprevistos.
4. Bloquear la integración por pérdida de documentos, fallos de recuperación o regresiones de accesibilidad. Publicar resultados brutos anonimizados antes de afirmar mejoras.
