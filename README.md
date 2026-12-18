# OxideOS

[![Windows](https://github.com/kwbw/OxideOS/actions/workflows/windows.yml/badge.svg)](https://github.com/kwbw/OxideOS/actions/workflows/windows.yml)

Aplicaciones en Rust para Windows. La primera entrega es un visor de imágenes independiente con una interfaz clara inspirada en Fluent. El proyecto todavía no incluye un instalador ni una ISO.

## Oxide Photos · 0.1.0

En [GitHub Actions](https://github.com/kwbw/OxideOS/actions/workflows/windows.yml), abre una ejecución correcta y busca **Oxide-Photos-Windows-x64** en Artifacts. Es una compilación de desarrollo sin firma. Para evaluarla, usa una máquina virtual de Windows. No requiere cambiar el escritorio ni las asociaciones de archivos.

| Acción | Control |
| --- | --- |
| Abrir una foto | Ctrl + O, botón Abrir imagen, arrastrar un archivo o pasar su ruta al ejecutable |
| Recorrer la carpeta | Flechas izquierda y derecha, con retorno al inicio |
| Ampliar o reducir | Rueda del ratón o botones + y − |
| Desplazar una foto ampliada | Arrastrar la imagen |
| Ajustar a la ventana | Doble clic o botón Ajustar |
| Ver al 100 % | Pulsar el indicador de zoom |

Lee JPEG, PNG, BMP, WebP y GIF. Muestra un solo fotograma, aplica orientación cuando está disponible y no modifica las fotos. El visor limita cada imagen a 32 megapíxeles y 16 384 píxeles por eje. El límite de textura del equipo y la memoria del decodificador pueden reducir esas cifras.

## Estructura

- [Oxide UI](crates/oxide-ui/src/lib.rs) define el tema claro, los botones, las barras y el símbolo del visor. Usa colores sólidos para el fondo azul y las superficies claras. No requiere activar transparencias del sistema.
- [Oxide Photos](apps/oxide-photos/src/main.rs) usa egui y eframe. Lee los archivos en un hilo separado. Es una implementación propia.
- [Investigación de WinRust y WordCraft](INVESTIGACION.md) documenta las opciones de integración y sus riesgos. El [script de referencia](verificar.ps1) corresponde a esos dos proyectos externos.

## Desarrollo en una VM de Windows

Con Rust estable para MSVC y las herramientas de compilación de Visual Studio, desde la raíz del repositorio:

~~~powershell
cargo test --workspace --locked --release
cargo build --release --locked -p oxide-photos
~~~

El flujo de Windows ejecuta ambos comandos en una VM de GitHub. Las pruebas incluyen formato, escalado, datos dañados, decodificación PNG y navegación con una interfaz sin ventana nativa. Queda pendiente la evaluación visual en una sesión interactiva de VM y medir rendimiento.

Para contribuir, incluye versión de Windows, commit, pasos y resultados reproducibles. Usa imágenes sintéticas y elimina datos personales de los registros. La licencia del código propio queda pendiente de elección.
