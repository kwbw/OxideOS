# Inventario y protocolo de referencia en VM

## Qué cambia

| Acción | Efecto esperado | Recuperación |
| --- | --- | --- |
| Abrir las aplicaciones portátiles | Procesos del usuario y cachés normales de Windows. Sin instalación obligatoria. | Salir de las aplicaciones. |
| Guardar el tema | Archivo de preferencias en %LOCALAPPDATA%\OxideOS\appearance-v1.txt | Restablecer y guardar desde Ajustes. |
| Activar la barra | Ventana adicional y un icono de bandeja mientras dure el proceso. | Pulsar Salir. Explorer permanece disponible. |
| Operaciones de Files | Modifican los archivos elegidos. Los elementos enviados a la papelera se mueven a .Oxide-Papelera en su carpeta. | Restaurar desde la papelera o volver a la instantánea. |
| Exportar en Photos | Crea el PNG indicado. | Retirar la copia de prueba. |
| Registrar Abrir con | ProgID y seis entradas de HKCU\Software\Classes. Plan en HKCU\Software\OxideOS\PhotoRegistration. | Remove con la misma ruta antes de mover el paquete. |
| Instalar por usuario | Versiones, manifiestos y estado en %LOCALAPPDATA%\OxideOS\Packages. | Rollback o restaurar la instantánea para retirar las versiones. |
| Preparar medios | Nueva carpeta de salida con una copia de los medios, aplicaciones y, si se solicita, ISO. | Descartar esa carpeta en la VM de construcción. |
| Medir | Genera un JSON con muestras agregadas. No enumera nombres de usuario ni nombres de procesos en el informe. | Conservar el archivo fuera de la instantánea que se va a restaurar. |

No se cambian servicios, protección del sistema, asociaciones predeterminadas, plan de energía, arranque ni claves de inicio de sesión. La instalación de Windows dentro de una VM vacía es un paso independiente.

## Medición reproducible

Crea dos clones del mismo punto de control de Windows 11, con igual CPU virtual, GPU, memoria fija, resolución, disco, actualizaciones y conectividad. Ejecuta una VM cada vez. Espera cinco minutos desde el inicio de sesión. Mantén PowerShell abierto en ambos casos. Evita descargas, compilaciones, actualizaciones o sesiones de captura durante las muestras.

En la primera VM, sin aplicaciones Oxide en ejecución, ejecuta desde la raíz del repositorio:

~~~powershell
.\tools\Measure-Oxide.ps1 -Scenario baseline -Samples 60 -IntervalSeconds 1 -Output .\base-1.json
~~~

En la segunda VM abre siempre la misma combinación de aplicaciones y documentos, anota versión y escala, espera 60 segundos y ejecuta:

~~~powershell
.\tools\Measure-Oxide.ps1 -Scenario oxide -Samples 60 -IntervalSeconds 1 -Output .\oxide-1.json
~~~

Repite en cinco arranques por escenario, alternando el orden y usando nombres nuevos. Registra medianas y rangos. El campo bootTimeMs usa el evento 100 del último arranque si está disponible. Un valor nulo significa que falta evidencia. El conjunto privado de los procesos se informa aparte de la RAM usada global. Comparar aplicaciones abiertas con una VM vacía mide su coste añadido. Para comparar sustitutos de Windows deben abrirse los mismos documentos en las aplicaciones equivalentes con la misma carga y duración.

La ejecución pública de referencia mide solo la VM de GitHub Actions antes de abrir Oxide. No demuestra ahorro, tiempos de arranque ni rendimiento en hardware físico.
