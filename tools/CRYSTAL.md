# Crystal en una máquina virtual

Usa una VM de Windows con una instantánea y sin carpetas del anfitrión redirigidas al escritorio. La guía [PRUEBA-VM](../PRUEBA-VM.md) explica cómo verificar el ZIP. Conserva el código y los binarios de la misma revisión.

## Probar sin instalar

1. Extrae **Oxide-Desktop-Windows-x64** en una carpeta vacía de la VM. El ejemplo usa `C:\OxideBundle`.
2. Abre **oxide-start.exe**. En **Estado** comprueba el identificador de la revisión. En **Ajustes** elige un tema y una escala. Cierra y vuelve a abrir las aplicaciones de Oxide después de cambiar de tema.
3. Pulsa **Crystal Dock**. El hexágono invoca Inicio de Windows, la lupa solicita la búsqueda y los accesos de las aplicaciones intentan activar la ventana existente según su título. Usa Mayús + clic para abrir otra. La flecha muestra las ventanas y el reloj muestra los avisos. En pantallas con suficiente espacio, los botones de red y sonido abren Configuración. Sus dibujos son accesos fijos y no indican la intensidad de señal ni el volumen.
4. El reloj también permite elegir **Opaco** durante esa sesión. En la barra plegada, el modo translúcido solicita una opacidad de 229 sobre 255. En el panel desplegado se usa opacidad completa. Para salir, pulsa el reloj y **Salir** o usa Alt + F4 en el Dock. En el modo predeterminado (`--dock`), el Dock oculta la barra principal de Windows mientras esté abierto. Un segundo proceso de Oxide espera la salida del Dock y vuelve a mostrar la barra si estaba visible antes. No cierres ese proceso de recuperación. Para conservar ambas barras, cierra el Dock y ejecuta `.\oxide-start.exe --companion`. El paquete no modifica el arranque de Windows ni sustituye Explorer. Si una interrupción de ambos procesos impide la recuperación, guarda tu trabajo y vuelve a iniciar sesión en la VM.
5. Para reproducir el fondo de la prueba, abre **Crystal.png** del artefacto **Oxide-VM-Capturas** y elígelo como fondo desde Personalización en la VM. Es una imagen estática generada por [un ejemplo de Rust](../apps/oxide-files/examples/crystal.rs). No requiere un proceso residente.

## Accesos directos opcionales

Dentro de la VM, ejecuta los comandos desde el código fuente de la revisión descargada. Copia el SHA-256 del manifiesto desde el resumen de GitHub Actions. El script verifica las seis aplicaciones y crea accesos a Files, Photos, Writer, Browser, Monitor y Crystal Dock. Explorer decide su posición y conserva los demás accesos. Puedes añadir `-Destination` con una carpeta vacía existente para probar allí primero.

~~~powershell
$hash = (Read-Host 'SHA-256 de PACKAGE.sha256').Trim()
.\tools\Oxide-Shortcuts.ps1 -Action Create -Package C:\OxideBundle -ExpectedHash $hash
~~~

Antes de mover la carpeta, retira los accesos en la misma VM. Usa el mismo destino si elegiste uno distinto. Si un acceso ya existe con otro destino, argumentos, descripción o directorio de trabajo, el script interrumpe la operación para conservarlo.

~~~powershell
.\tools\Oxide-Shortcuts.ps1 -Action Remove -Package C:\OxideBundle
~~~

La prueba automatizada comprueba creación, repetición, retirada y conflictos. La verificación manual pendiente incluye abrir Inicio y búsqueda en Windows 11, varias pantallas, diferentes escalas, suspensión y regreso a la sesión. Para restaurar por completo la configuración de la VM, vuelve a la instantánea inicial.
