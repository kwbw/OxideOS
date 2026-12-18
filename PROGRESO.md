# Progreso hacia OxideOS 1.0

El porcentaje es una estimación del alcance entregado. Cada punto vale un punto porcentual. Los pesos dan prioridad a la integración del sistema, su instalación y la recuperación. No miden horas invertidas ni predicen una fecha de entrega.

## Historial

| Versión o corte | Cambio | Total | Evidencia |
| --- | ---: | ---: | --- |
| Photos 0.2.0 y Files 0.1.0 | Línea base | 10 % | [Código](https://github.com/kwbw/OxideOS/tree/1026d38811735daf641472a32f91a96845720501) · [Compilación y pruebas en Windows](https://github.com/kwbw/OxideOS/actions/runs/50224306940) |
| Photos 0.2.0 y Files 0.2.0 | +2 por pestañas y miniaturas | 12 % | [Código](https://github.com/kwbw/OxideOS/tree/f2be738037e09c6b3a5a687b26badb7e291c3b46) · [Pruebas y paquete en Windows](https://github.com/kwbw/OxideOS/actions/runs/50225294881) |
| Photos y Files 0.3.0 | +3 por operaciones de archivos y recuperación, +2 por exportación PNG | 17 % | [Código](https://github.com/kwbw/OxideOS/tree/826261cac686284b84b29268dd59d9a38d243949) · [15 pruebas en Windows y paquete para VM](https://github.com/kwbw/OxideOS/actions/runs/50226275865) |
| Inicio y Monitor 0.1 | +4 por el lanzador de la suite y +2 por proceso, CPU y memoria | 23 % | [Código](https://github.com/kwbw/OxideOS/tree/0dd545eb239e4e2e542cb4359bdbc41b757d4c08) · [19 pruebas y comprobación de rutas](https://github.com/kwbw/OxideOS/actions/runs/50307507674) |
| Integración visual y búsqueda | +2 por temas y escala, +2 por búsqueda, +2 por ajustes y +2 por integración visual | 31 % | [21 pruebas y capturas de ventana en VM](https://github.com/kwbw/OxideOS/actions/runs/50308794766) · [Prueba de estructura de medios](https://github.com/kwbw/OxideOS/actions/runs/50308296584) |
| Barra, Abrir con, referencia y paquetes | +5 por ventanas, +3 por asociaciones, +4 por inventario y medición, +3 por actualización reversible | 46 % | [23 pruebas y ensayo del paquete](https://github.com/kwbw/OxideOS/actions/runs/50309913277) · [Referencia de 15 muestras](https://github.com/kwbw/OxideOS/actions/runs/50310154810) |
| Writer 0.1 | +3 por apertura, edición y copia de DOCX básicos | 49 % | [26 pruebas, comprobación XML y capturas de Writer](https://github.com/kwbw/OxideOS/actions/runs/50310895309) |
| Medios UEFI experimentales | +0 hasta comprobar medios oficiales | 49 % | [Generación y montaje con datos sintéticos](https://github.com/kwbw/OxideOS/actions/runs/50311892134) |
| Browser 0.1 | +3 por pestañas, favoritos y descarga confirmada | 52 % | [Pruebas en Windows con servidor local](https://github.com/kwbw/OxideOS/actions/runs/50311581545) |
| Galería | +0 por documentación visual | 52 % | [Inicio, Files, Photos y Writer en VM](README.md#capturas-de-la-vm) |
| Bandeja y recuperación | +3 por bandeja y avisos, +3 por reversión tras fallos de registro | 58 % | [Aviso aceptado por Windows, recuperación tras 1, 4 y 8 escrituras y segunda VM](https://github.com/kwbw/OxideOS/actions/runs/50312614531) |
| Perfiles de actividad | +4 por intervalos configurables y medición de consultas | 62 % | [Monitor con 8 y 2 consultas en 7,5 segundos](https://github.com/kwbw/OxideOS/actions/runs/50312824808) · [Comprobación del manifiesto en medios sintéticos](https://github.com/kwbw/OxideOS/actions/runs/50313260072) |
| Revisión Crystal | −4 al retirar Inicio propio y −3 al reservar puntos para Live | 55 % | [Última versión previa a Crystal](https://github.com/kwbw/OxideOS/actions/runs/50314405113) |
| Crystal UI | +2 por paleta e iconos en ventanas y ejecutables | 57 % | [Seis iconos distintos extraídos y capturas en dos temas](https://github.com/kwbw/OxideOS/actions/runs/50381937462) |
| Crystal Dock | +2 por forma flotante y transparencia opcional | 59 % | [Comprobaciones de la región y opacidad con Win32](https://github.com/kwbw/OxideOS/actions/runs/50382225038) |
| Escritorio Crystal | +1 por accesos directos opcionales y reversibles | 60 % | [Creación en el escritorio de la VM, retirada y conflictos en otra VM](https://github.com/kwbw/OxideOS/actions/runs/50383064578) |
| Galería Crystal y nueva pestaña | +0 por correcciones y evidencias visuales | 60 % | [31 pruebas, ventanas y escritorio en VM](https://github.com/kwbw/OxideOS/actions/runs/50383787179) · [Galería](README.md#capturas-de-la-vm) |
| Interfaces de Windows y Dock compacto | +0 por mejoras visuales y recuperación de la barra en Server 2025. La validación en Windows 11 sigue pendiente | 60 % | [Capturas](https://github.com/kwbw/OxideOS/actions/runs/50385487283) · [Recuperación del Dock](https://github.com/kwbw/OxideOS/actions/runs/50385664567) |

## Cambio de alcance

Crystal conserva Explorer y el menú Inicio. El Dock oculta la barra principal de Windows durante su ejecución y la restaura al salir. El lanzador de pruebas sigue disponible. Sus cuatro puntos anteriores y los cinco del escritorio alternativo pasan a identidad visual, Dock, accesos y validación en Windows 11. Files, Photos y Monitor ceden un punto cada uno a Oxide Live. Son cambios de criterio. El 62 % histórico y los cortes posteriores usan objetivos distintos.

## Hitos con su valor en puntos

### Base de Rust, Oxide UI y compilación · 10

- [x] 2 · Workspace compartido y versiones de dependencias fijadas.
- [x] 2 · Componentes Fluent de Oxide UI usados en dos aplicaciones.
- [x] 2 · Pruebas automatizadas y paquete de ambas aplicaciones generado en VM.
- [x] 2 · Tema oscuro y escalado de interfaz comprobados en ambas aplicaciones.
- [ ] 2 · Licencia del proyecto, atribuciones y guía de contribución publicadas.

### Aplicaciones · 25

- [x] 1 · Photos abre imágenes, permite recorrerlas, ampliar y girar la vista.
- [x] 1 · Files navega, filtra y ofrece vistas de iconos y lista.
- [x] 2 · Verificar visualmente ambas aplicaciones y abrir desde Files una foto en Photos en una VM interactiva.
- [x] 2 · Pestañas y miniaturas en Files.
- [x] 3 · Crear, copiar, mover, renombrar y enviar a la papelera con pruebas de conflictos y cancelación.
- [x] 2 · Photos exporta copias editadas preservando el original.
- [x] 3 · Writer abre, edita y guarda un conjunto de documentos DOCX de referencia.
- [x] 3 · Navegador con pestañas, favoritos y descargas operativos.
- [x] 1 · Monitor de procesos con mediciones de CPU y memoria.
- [x] 2 · Búsqueda de archivos integrada con Files.
- [x] 2 · Panel de configuración compartido con preferencias persistentes.
- [ ] 3 · Oxide Live reproduce fondos animados y suspende el renderizado cuando quedan ocultos.

### Escritorio e integración · 20

- [x] 5 · Barra de tareas y gestión de ventanas.
- [x] 2 · Paleta Crystal y Carbon compartida con seis iconos nativos verificados.
- [x] 2 · Dock flotante con contorno y transparencia comprobados mediante Win32.
- [x] 1 · Accesos directos de escritorio con creación y retirada verificadas.
- [x] 3 · Bandeja y notificaciones.
- [x] 3 · Asociaciones de archivos opcionales y reversibles.
- [ ] 2 · Inicio y búsqueda nativos, activación y salida del Dock verificados en Windows 11.
- [ ] 2 · Convivencia con Explorer tras iniciar sesión, cambiar escala y usar varios monitores en Windows 11.

### Optimización y recuperación · 15

- [x] 4 · Inventario de cambios y mediciones reproducibles del sistema base.
- [x] 4 · Perfiles de rendimiento configurables con evidencia de su impacto.
- [ ] 4 · Registro y reversión de cambios comprobados tras reiniciar.
- [x] 3 · Recuperación ante fallos simulados durante la personalización.

### Construcción, instalación y actualizaciones · 15

- [ ] 5 · Generador reproducible de imagen a partir de medios oficiales aportados localmente.
- [ ] 5 · Instalación limpia y primer arranque en VM.
- [x] 3 · Actualización verificada de aplicaciones con reversión.
- [ ] 2 · Guías de instalación y recuperación reproducidas en otra VM.

### Validación del sistema y lanzamiento · 15

- [ ] 4 · Comparativa pública de consumo y arranque con Windows base en VM equivalente.
- [ ] 3 · Compatibilidad de aplicaciones y accesibilidad verificadas en VM.
- [ ] 3 · Actualizaciones de Windows y protección del sistema verificadas en VM.
- [ ] 3 · Pruebas prolongadas, reinicios y recuperación sin fallos bloqueantes.
- [ ] 2 · Versión 1.0 publicada con notas, limitaciones y sumas de verificación.

## Cómo se actualiza

En cada entrega se revisan las casillas y se suman únicamente los hitos completos con evidencia. Los cambios parciales pueden mantener el mismo porcentaje. Si una regresión invalida un hito se descuentan sus puntos hasta resolverla. Los cambios de alcance o pesos se explican por separado en el historial para distinguirlos del progreso técnico.
