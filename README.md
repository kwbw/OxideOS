# OxideOS

[![Windows](https://github.com/kwbw/OxideOS/actions/workflows/windows.yml/badge.svg)](https://github.com/kwbw/OxideOS/actions/workflows/windows.yml)

Aplicaciones en Rust para Windows 11 con temas claro y oscuro de estilo Windows 11. Conserva Explorer y el menú Inicio de Windows. Incluye Files, Photos, Writer, Browser, Monitor y un lanzador de pruebas con Dock opcional. El paquete se ejecuta sin instalar. El [generador de medios](tools/MEDIA.md) está en fase experimental.

## Progreso hacia OxideOS 1.0 · 60 %

**████████████░░░░░░░░** 60 de 100 puntos

La meta es una edición personalizada de Windows que se pueda construir, instalar y recuperar. Hoy hay seis aplicaciones compiladas y probadas en una VM de Windows. El nuevo alcance reserva puntos para completar la integración nativa y para Oxide Live. Faltan la instalación y la validación integral en Windows 11.

| Área | Puntos logrados | Máximo |
| --- | ---: | ---: |
| Base de Rust, Oxide UI y compilación | 8 | 10 |
| Aplicaciones | 22 | 25 |
| Escritorio e integración | 16 | 20 |
| Optimización y recuperación | 11 | 15 |
| Construcción, instalación y actualizaciones | 3 | 15 |
| Validación del sistema y lanzamiento | 0 | 15 |
| **Total** | **60** | **100** |

[Consultar los hitos, el historial y el criterio de puntuación](PROGRESO.md)

## Capturas de la VM

Las aplicaciones mantienen los iconos de Oxide y usan controles más parecidos a los del Explorador, Fotos, Word, Edge y el Administrador de tareas. Writer admite DOCX básicos. Browser usa WebView2 como motor web.

![Escritorio de la VM con el fondo Crystal, los accesos directos y el Dock](docs/previews/desktop.jpg)

Al abrir Crystal Dock se oculta temporalmente la barra principal. Vuelve a aparecer al salir. La VM de GitHub usa Windows Server 2025 a 1024 × 768. La resolución y la distribución de accesos dependen de la sesión. Las ventanas de prueba usan imágenes y documentos sintéticos. La carga de CPU de Monitor corresponde a varias aplicaciones iniciadas simultáneamente durante las capturas.

| Dock claro | Dock oscuro |
| --- | --- |
| ![Crystal](docs/previews/light-bar.png) | ![Carbon](docs/previews/dark-bar.png) |
| **Lanzador de pruebas** | **Files** |
| ![Inicio](docs/previews/light-start.png) | ![Files](docs/previews/light-files.png) |
| **Photos** | **Writer** |
| ![Photos](docs/previews/dark-photos.png) | ![Writer](docs/previews/dark-writer.png) |
| **Browser** | **Monitor** |
| ![Browser](docs/previews/browser.jpg) | ![Monitor](docs/previews/dark-monitor.png) |

[Pruebas y capturas de las ventanas en la VM](https://github.com/kwbw/OxideOS/actions/runs/50385487283)

## Descarga para Windows x64

[Guía del Dock, fondo estático y accesos directos reversibles](tools/CRYSTAL.md)

En [GitHub Actions](https://github.com/kwbw/OxideOS/actions/workflows/windows.yml), abre una ejecución correcta y busca **Oxide-Desktop-Windows-x64** en Artifacts. Es una compilación de desarrollo sin firma. Para evaluarla, usa una máquina virtual de Windows. No requiere cambiar el escritorio ni las asociaciones de archivos.

Extrae todos los archivos en la misma carpeta de la VM. Files busca `oxide-photos.exe` junto a su propio ejecutable. Usa únicamente el paquete de una ejecución de confianza.

El ZIP incluye [la guía para la VM local](PRUEBA-VM.md), dos imágenes de calibración y una cuadrícula en Muestras, los hashes de los ejecutables y el identificador del commit.

## Oxide Browser · 0.1.0

Navegador experimental en Rust con Microsoft Edge WebView2 Runtime. Admite hasta 16 pestañas, direcciones HTTP y HTTPS, búsquedas y favoritos locales. Las ventanas emergentes se bloquean. Para guardar una descarga se solicita de nuevo su URL tras confirmar el destino. Los enlaces de un solo uso y las descargas por formulario pueden fallar. Usa sitios de prueba sin credenciales.

[Prueba con dos pestañas, favoritos y descarga local en Windows](https://github.com/kwbw/OxideOS/actions/runs/50311581545)

## Inicio y Monitor · 0.1.0

Abre **oxide-start.exe**. Busca por nombre, pulsa Enter para abrir el primer resultado o elige una tarjeta. Esc limpia la búsqueda. Inicio es un lanzador de la suite y no reemplaza el menú del sistema.

En **Ajustes** puedes guardar el tema claro u oscuro y la escala de la interfaz. Se guardan en `%LOCALAPPDATA%\OxideOS\appearance-v1.txt`. Reinicia las demás aplicaciones de Oxide para aplicar los cambios. No se modifica el tema de Windows.

[Pruebas visuales en la VM](https://github.com/kwbw/OxideOS/actions/runs/50308794766) · [Instalación por usuario y recuperación](tools/PACKAGES.md)

**Oxide Monitor** separa Procesos y Rendimiento. Muestra CPU y memoria física con hasta 60 muestras, y procesos filtrables por nombre o PID. La CPU de cada proceso se calcula respecto al tiempo total del sistema entre muestras. RAM por proceso indica su conjunto de trabajo y puede incluir páginas compartidas. Un guion indica que falta una muestra o permiso. Pausar detiene el muestreo. Al reanudar se calcula una nueva referencia de CPU.

Desde **Inicio → Ajustes**, selecciona Normal (1 segundo) o Ahorro (4 segundos) y vuelve a abrir Monitor y la barra. En [la VM de Windows](https://github.com/kwbw/OxideOS/actions/runs/50312824808) Monitor completó 8 consultas en modo Normal y 2 en Ahorro durante los primeros 7,5 segundos. Esto mide la frecuencia de consulta. El ahorro de batería y CPU del sistema sigue sin cuantificarse.

Pulsa **Crystal Dock** o ejecuta `oxide-start.exe --dock`. El Dock usa una ventana flotante de 594 × 50 puntos con transparencia y bordes redondeados. Un proceso de recuperación espera su cierre para restaurar la barra principal. Para ver ambas barras usa `oxide-start.exe --companion`. El hexágono solicita Inicio de Windows y la lupa abre la búsqueda. Usa Mayús + clic para abrir otra instancia. La flecha muestra ventanas y el reloj abre avisos y opciones. Marca **Opaco** para aumentar el contraste. Pulsa **Salir** para cerrarlo. No se configura el inicio automático. La transparencia afecta a toda la ventana. El desenfoque de fondo del concepto sigue pendiente.

Para agregar Photos a **Abrir con** dentro de la VM, ejecuta desde el repositorio `.\tools\Oxide-OpenWith.ps1 -Action Register -Package C:\OxideBundle` indicando el directorio del paquete verificado. Antes de moverlo, usa `-Action Remove` con la misma ruta. No se establece como aplicación predeterminada. [Inventario y protocolo de medición](tools/BASELINE.md).

## Oxide Files · 0.3.0

Explorador con confirmación de cambios. Abre una carpeta mediante el selector, la barra de dirección (Ctrl + L y Enter) o un argumento de inicio. Incluye historial, carpeta superior, actualización con F5 y accesos rápidos a las ubicaciones habituales del perfil. Si Windows redirige una carpeta, por ejemplo a OneDrive, usa el selector para localizarla.

- Ctrl + T abre la carpeta actual en otra pestaña. Ctrl + Tab cambia de pestaña y Ctrl + W cierra la activa si hay otra abierta. Cada pestaña conserva su historial, filtro y modo de vista.
- Las miniaturas se cargan en segundo plano para las filas visibles. La caché guarda hasta 96 resultados por pestaña. Pulsa F5 para renovar la vista después de cambiar una foto.
- Cambia entre iconos y lista. Ordena por nombre en ambos sentidos con las carpetas primero.
- Filtra por parte del nombre dentro de la carpeta actual. Pulsa **Subcarpetas** para buscar también en el árbol y elegir un resultado. Puedes cancelar. Se omiten enlaces, puntos de reanálisis y la papelera de Oxide. El límite es de 2.000 resultados y 50.000 carpetas.
- Selecciona un elemento para copiar su ruta. El doble clic abre carpetas, imágenes en Photos o archivos DOCX en Writer.
- Si una carpeta no se puede leer, se mantiene la vista anterior. El contador indica los elementos omitidos al consultar sus datos.

### Operaciones y recuperación

- **Nuevo** crea una carpeta o un archivo vacío. Selecciona un elemento y abre **Acciones** para copiar, mover, renombrar o enviarlo a la papelera.
- Comprueba el destino antes de confirmar. Si hay un nombre ocupado, elige otro. El movimiento solo funciona dentro del mismo volumen. Para copiar una carpeta grande puedes detener la operación entre archivos. Si se interrumpe, la parte ya copiada permanece en el destino.
- **Papelera de Oxide** mueve el elemento a la subcarpeta visible `.Oxide-Papelera` junto a su ubicación original. Para recuperarlo, abre esa carpeta, selecciona el elemento y pulsa **Restaurar**. Resuelve primero cualquier colisión. Es independiente de la papelera de Windows y ocupa espacio en la misma unidad.
- Las operaciones afectan a un elemento por vez. Usa las muestras en la VM para las pruebas. Las ubicaciones con enlaces o redirecciones pueden rechazar la operación.

## Oxide Photos · 0.3.0

| Acción | Control |
| --- | --- |
| Abrir una foto | Ctrl + O, botón Abrir imagen, arrastrar un archivo o pasar su ruta al ejecutable |
| Recorrer la carpeta | Flechas izquierda y derecha, con retorno al inicio |
| Ampliar o reducir | Rueda sobre el punto de interés o botones + y − |
| Desplazar una foto ampliada | Arrastrar la imagen |
| Ajustar a la ventana | Doble clic, tecla 0 o botón Ajustar |
| Girar la vista sin modificar el archivo | R, Mayús + R o las dos flechas de giro |
| Exportar la imagen girada | Ctrl + S o botón Guardar PNG, eligiendo un archivo nuevo |
| Alternar pantalla completa | F11, Esc para salir |
| Volver a leer la imagen y su carpeta | F5 |
| Ver al 100 % | Tecla 1 o pulsar el indicador de zoom |

La exportación guarda el fotograma completo en PNG de 8 bits por canal, sin el zoom de pantalla ni los metadatos del original. Conserva los píxeles decodificados en memoria mientras se muestra la fotografía. Espera el aviso de finalización antes de cerrar Photos.

Lee JPEG, PNG, BMP, WebP y GIF. Muestra un solo fotograma, aplica orientación cuando está disponible y no modifica las fotos. El visor limita cada imagen a 32 megapíxeles y 16 384 píxeles por eje. El límite de textura del equipo y la memoria del decodificador pueden reducir esas cifras.

## Oxide Writer · 0.1

Abre documentos DOCX con Ctrl + O o desde Files. Edita el texto por párrafos y escribe una copia nueva con Ctrl + S. Se conservan las partes del paquete no editadas y el texto cambiado adopta el estilo del primer fragmento del párrafo. No hay vista de impresión, edición de tablas ni compatibilidad completa con Word. Los campos complejos, documentos firmados, macros y enlaces externos pueden impedir la apertura. Límite de 32 MiB expandidos y 4 MiB de XML principal. Trabaja con archivos de prueba.

## Estructura

- [Oxide UI](crates/oxide-ui/src/lib.rs) define el tema claro, los botones, las barras y el símbolo del visor. Usa colores sólidos para el fondo azul y las superficies claras. No requiere activar transparencias del sistema.
- [Oxide Files](apps/oxide-files/src/main.rs) lee directorios en segundo plano y dibuja las filas visibles.
- [Oxide Photos](apps/oxide-photos/src/main.rs) usa egui y eframe. Lee los archivos en un hilo separado. Es una implementación propia.
- [Investigación de WinRust y WordCraft](INVESTIGACION.md) documenta las opciones de integración y sus riesgos. El [script de referencia](verificar.ps1) corresponde a esos dos proyectos externos.

## Desarrollo en una VM de Windows

Con Rust estable para MSVC y las herramientas de compilación de Visual Studio, desde la raíz del repositorio:

~~~powershell
cargo test --workspace --locked --release
cargo build --release --locked --workspace
~~~

El flujo de Windows ejecuta ambos comandos en una VM de GitHub. Las pruebas incluyen formato, escalado, datos dañados, decodificación PNG, giro, zoom, historial, filtrado, recuperación de errores y navegación con una interfaz sin ventana nativa. La VM captura las ventanas en dos temas. Queda pendiente la evaluación manual en distintos hipervisores.

Para contribuir, incluye versión de Windows, commit, pasos y resultados reproducibles. Usa imágenes sintéticas y elimina datos personales de los registros. La licencia del código propio queda pendiente de elección.
