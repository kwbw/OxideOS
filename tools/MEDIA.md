# Construcción experimental de medios para una VM

Para probar las aplicaciones basta con el paquete portátil. Esta herramienta permite preparar una copia independiente de medios de instalación. Todavía falta verificar una instalación completa. Usa exclusivamente una VM de construcción, nunca el Windows anfitrión. El destino de instalación debe ser otra VM vacía con su propio disco virtual.

1. Dentro de la VM de construcción, monta una ISO oficial de Windows 11 x64 obtenida de Microsoft. Usa una fuente limpia sin personalizaciones previas. En el ejemplo la unidad es D.
2. Extrae un paquete de confianza generado por Oxide Windows en C:\OxideBundle. Conserva las muestras originales. Comprueba VERSION.txt y los hashes. No agregues archivos privados.
3. Para UEFI usa el modo nativo de Windows. Si necesitas también BIOS, instala las herramientas de implementación del Windows ADK dentro de la VM de construcción para obtener Oscdimg. Deja espacio para dos copias de los medios y el ZIP.
4. Desde la raíz del repositorio en PowerShell, elige una ruta de salida nueva y sin espacios.

~~~powershell
$hash = (Read-Host 'SHA-256 de PACKAGE.sha256 del resumen de GitHub').Trim()
.\tools\Build-OxideMedia.ps1 -ExpectedHash $hash -Media D:\ -Package C:\OxideBundle -OutputDirectory C:\OxideBuild -NativeUEFI
~~~

El modo -NativeUEFI usa IMAPI para generar una imagen UDF de arranque UEFI. Omite ese parámetro si prefieres Oscdimg. Usa -StageOnly para generar solo la carpeta Media sin requerir Oscdimg. El script valida los ejecutables y prepara una copia con los archivos adicionales en sources\$OEM$\$1\OxideOS. El modo predeterminado solicita a Oscdimg una ISO UDF de arranque BIOS y UEFI y devuelve su SHA-256. Mantén la imagen para uso local. El repositorio no incluye medios, activadores ni claves de Windows.

Conecta OxideOS-VM.iso a una VM nueva sin unidades físicas asignadas. Sigue la instalación normal de Windows con tu licencia. No hay selección automática de disco ni particionado automático por parte de OxideOS. Tras iniciar sesión comprueba la carpeta OxideOS en la unidad del sistema y ejecuta oxide-start.exe. Usa la guía PRUEBA-VM.md. Para volver al estado anterior restaura el punto de control del hipervisor.

[La prueba de montaje en Windows](https://github.com/kwbw/OxideOS/actions/runs/50311892134) usa archivos de instalación sintéticos para comprobar la carpeta de destino, las colisiones y el rechazo de ejecutables alterados. No acredita el arranque ni el copiado en un equipo real.

Referencias de Microsoft sobre [carpetas OEM](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/wsim/distribution-shares-and-configuration-sets-overview) y [parámetros de Oscdimg](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/oscdimg-command-line-options).
