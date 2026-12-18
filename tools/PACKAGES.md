# Paquetes por usuario en una VM de Windows

La forma más sencilla de probar OxideOS es extraer el ZIP en la VM y abrir oxide-start.exe. Esta opción adicional sirve para comparar entregas y regresar a la anterior. No requiere modificar Explorer ni arrancar servicios.

1. Descarga el artefacto de una ejecución correcta de la rama main del repositorio oficial del proyecto. Evita paquetes de forks o de solicitudes de cambios no revisadas. Extrae el ZIP sin modificarlo. Usa el script de la misma revisión de código.
2. Copia el valor de 64 caracteres que aparece junto a SHA-256 de PACKAGE.sha256 en el resumen de esa ejecución de GitHub Actions. El valor debe obtenerse del resumen por un canal de confianza, no del ZIP. Esto comprueba integridad. No sustituye la firma del editor.
3. Ejecuta en PowerShell dentro de la VM con tu cuenta de usuario, desde la raíz del repositorio.

~~~powershell
$digest = Read-Host "SHA-256 publicado por GitHub Actions"
.\tools\Oxide-Package.ps1 -Action Install -Package C:\OxideBundle -ExpectedHash $digest
.\tools\Oxide-Package.ps1 -Action Status
.\tools\Oxide-Package.ps1 -Action Launch
~~~

Para actualizar, cierra las aplicaciones y repite Install con el directorio y hash de la siguiente entrega. El script valida los archivos, prepara un directorio separado dentro de %LOCALAPPDATA%\OxideOS\Packages y cambia el puntero active.json después de verificar la copia. Las versiones anteriores permanecen en disco. No uses las carpetas de versiones para guardar documentos personales. La configuración visual se comparte entre las versiones.

Para volver al paquete anterior:

~~~powershell
.\tools\Oxide-Package.ps1 -Action Rollback
.\tools\Oxide-Package.ps1 -Action Launch
~~~

Status y Launch validan los ejecutables contra el manifiesto registrado. Se permiten cambios en las muestras después de la instalación. Si hay una discrepancia, no abras el ejecutable alterado. Se puede volver a una versión anterior válida. Para descartar todos los cambios de la prueba, restaura la instantánea de tu VM.
