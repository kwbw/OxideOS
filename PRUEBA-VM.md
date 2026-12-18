# Prueba de OxideOS en una VM local

Paquete portátil para Windows x64. Contiene seis aplicaciones independientes sin firma. No incluye Windows, ISO ni instalador.

1. Usa una VM de Windows 11 x64 con controlador gráfico compatible con DirectX 12. Comprueba que Microsoft Edge WebView2 Runtime está disponible para Browser. Guarda un punto de control. No necesitas compartir carpetas del anfitrión.
2. Descarga el ZIP Oxide-Desktop-Windows-x64 de una ejecución correcta del repositorio kwbw/OxideOS dentro de la VM. Extrae todo en una carpeta local. Conserva los seis EXE juntos. No se requieren permisos de administrador.
3. Abre el resumen de esa misma ejecución en GitHub y copia el SHA-256 de PACKAGE.sha256. Desde PowerShell en la carpeta extraída, ejecuta el bloque siguiente y pega ese valor. Si falla, descarta la copia. El manifiesto detecta daños y no sustituye una firma del editor.

~~~powershell
$esperado = (Read-Host 'SHA-256 del resumen de GitHub').Trim()
if ((Get-FileHash -LiteralPath .\PACKAGE.sha256).Hash -ne $esperado) { throw 'Manifiesto incorrecto' }
foreach ($linea in Get-Content -Encoding UTF8 -LiteralPath .\PACKAGE.sha256) {
    if ($linea -notmatch '^([0-9a-f]{64})  (.+)
~~~

## Recorrido de aceptación

Abre oxide-start.exe y busca CPU. Pulsa Enter y confirma que Monitor actualiza sus mediciones. Filtra por oxide, pausa y reanuda la vista. Vuelve a Inicio, limpia la búsqueda con Esc y pulsa Muestras. También puedes abrirlas directamente desde la VM:

~~~powershell
.\oxide-files.exe .\Muestras
~~~

| Paso | Qué debería ocurrir |
| --- | --- |
| Esperar la carga | Aparecen una subcarpeta y dos miniaturas de colores, una horizontal y una vertical. |
| Pulsar Ctrl + T y entrar en Subcarpeta | Aparece una cuadrícula con un círculo blanco. La pestaña anterior conserva las dos fotos. |
| Usar Ctrl + Tab y filtrar por Vertical | Solo aparece el PNG vertical. Borrar el filtro devuelve los tres elementos. |
| Abrir Horizonte con doble clic | Se abre Photos y el cuadrado amarillo queda arriba a la izquierda. |
| Pulsar R, ampliar y arrastrar | El cuadrado pasa arriba a la derecha. La rueda amplía sobre el cursor y el arrastre mueve la imagen ampliada. |
| Pulsar 0, F11 y Esc | La imagen vuelve a caber y se puede salir de pantalla completa. |
| Avanzar con la flecha derecha | Se muestra el patrón vertical. El círculo debe seguir siendo redondo. |
| Pulsar F5 y volver al primer archivo | El giro temporal no modifica el PNG original. |
| Cambiar la escala de pantalla en la VM entre 100 % y 150 % | Comprobar legibilidad y ausencia de botones cortados. |

## Operaciones con datos desechables

1. Crea una carpeta Prueba desde Nuevo en Muestras. Selecciona Horizonte y usa Acciones para copiarlo a Prueba. Repite la copia. Comprueba que el conflicto conserva el primer archivo.
2. Entra en Prueba, selecciona la copia y cancela un cambio de nombre antes de confirmar. El nombre debe mantenerse. Ahora renómbrala como Giro.png.
3. Abre Giro.png en Photos, pulsa R y exporta con Ctrl + S a Resultado.png. Tras el aviso de éxito, vuelve a Files y actualiza con F5. La copia debe medir 900 × 1600 y el original 1600 × 900.
4. Mueve Resultado.png a Subcarpeta. Envíalo a la papelera de Oxide y entra en .Oxide-Papelera. Selecciona el archivo, pulsa Restaurar y verifica que reaparece en Subcarpeta.

## Integración de escritorio

- En Inicio alterna entre tema oscuro y claro. Cambia la escala y vuelve a abrir Files para comprobar que conserva el ajuste.
- Abre Writer y escribe dos párrafos con acentos. Guarda una copia DOCX, ábrela desde Files y comprueba el contenido. Usa documentos sencillos de prueba.
- En Browser abre dos pestañas con sitios de confianza, guarda una dirección y búscala en Favoritos después de reiniciar Browser. Prueba cancelar una descarga. Evita usar cuentas personales durante las pruebas.
- Pulsa **Crystal Dock** en el lanzador o ejecuta `.\oxide-start.exe --dock`. La barra de Windows permanece disponible. Comprueba el hexágono (Inicio de Windows) y la lupa (búsqueda de Windows). Prueba a activar una ventana y a abrir otra con Mayús y clic.
- La flecha del Dock abre Ventanas. El reloj abre Avisos. Prueba la casilla Opaco, cierra el panel con Esc y vuelve a abrirlo para salir con Salir. También puedes usar Alt + F4 con el Dock activo. Revisa el tema claro y el oscuro al 100 % y al 125 %.
- En Files, Ctrl + F enfoca el filtro y Alt con las flechas izquierda, derecha y arriba recorre el historial o sube a la carpeta superior. En Photos, Mayús + R gira a la izquierda, + y − controlan el zoom y 1 muestra el tamaño original.

Cierra las aplicaciones al terminar. Registra el commit de VERSION.txt, versión de Windows, hipervisor, GPU virtual, escala de pantalla y resultado por paso. Si no aparece la ventana, revisa la compatibilidad DirectX 12 de la GPU virtual. No cambies la protección de Windows para abrir la aplicación.
) { throw 'Formato incorrecto' }
    $archivo = $Matches[2]
    if ((Get-FileHash -LiteralPath $archivo -ErrorAction Stop).Hash -ne $Matches[1]) { throw "Revisar $archivo" }
}
'Verificación completa'
~~~

## Recorrido de aceptación

Abre oxide-start.exe y busca CPU. Pulsa Enter y confirma que Monitor actualiza sus mediciones. Filtra por oxide, pausa y reanuda la vista. Vuelve a Inicio, limpia la búsqueda con Esc y pulsa Muestras. También puedes abrirlas directamente desde la VM:

~~~powershell
.\oxide-files.exe .\Muestras
~~~

| Paso | Qué debería ocurrir |
| --- | --- |
| Esperar la carga | Aparecen una subcarpeta y dos miniaturas de colores, una horizontal y una vertical. |
| Pulsar Ctrl + T y entrar en Subcarpeta | Aparece una cuadrícula con un círculo blanco. La pestaña anterior conserva las dos fotos. |
| Usar Ctrl + Tab y filtrar por Vertical | Solo aparece el PNG vertical. Borrar el filtro devuelve los tres elementos. |
| Abrir Horizonte con doble clic | Se abre Photos y el cuadrado amarillo queda arriba a la izquierda. |
| Pulsar R, ampliar y arrastrar | El cuadrado pasa arriba a la derecha. La rueda amplía sobre el cursor y el arrastre mueve la imagen ampliada. |
| Pulsar 0, F11 y Esc | La imagen vuelve a caber y se puede salir de pantalla completa. |
| Avanzar con la flecha derecha | Se muestra el patrón vertical. El círculo debe seguir siendo redondo. |
| Pulsar F5 y volver al primer archivo | El giro temporal no modifica el PNG original. |
| Cambiar la escala de pantalla en la VM entre 100 % y 150 % | Comprobar legibilidad y ausencia de botones cortados. |

## Operaciones con datos desechables

1. Crea una carpeta Prueba desde Nuevo en Muestras. Selecciona Horizonte y usa Acciones para copiarlo a Prueba. Repite la copia. Comprueba que el conflicto conserva el primer archivo.
2. Entra en Prueba, selecciona la copia y cancela un cambio de nombre antes de confirmar. El nombre debe mantenerse. Ahora renómbrala como Giro.png.
3. Abre Giro.png en Photos, pulsa R y exporta con Ctrl + S a Resultado.png. Tras el aviso de éxito, vuelve a Files y actualiza con F5. La copia debe medir 900 × 1600 y el original 1600 × 900.
4. Mueve Resultado.png a Subcarpeta. Envíalo a la papelera de Oxide y entra en .Oxide-Papelera. Selecciona el archivo, pulsa Restaurar y verifica que reaparece en Subcarpeta.

## Integración de escritorio

- En Inicio alterna entre tema oscuro y claro. Cambia la escala y vuelve a abrir Files para comprobar que conserva el ajuste.
- Abre Writer y escribe dos párrafos con acentos. Guarda una copia DOCX, ábrela desde Files y comprueba el contenido. Usa documentos sencillos de prueba.
- En Browser abre dos pestañas con sitios de confianza, guarda una dirección y búscala en Favoritos después de reiniciar Browser. Prueba cancelar una descarga. Evita usar cuentas personales durante las pruebas.
- Ejecuta `.\oxide-start.exe --bar` en PowerShell. Alterna entre las ventanas de Oxide y vuelve al escritorio normal al cerrar la barra.

Cierra las aplicaciones al terminar. Registra el commit de VERSION.txt, versión de Windows, hipervisor, GPU virtual, escala de pantalla y resultado por paso. Si no aparece la ventana, revisa la compatibilidad DirectX 12 de la GPU virtual. No cambies la protección de Windows para abrir la aplicación.
