# Prueba de OxideOS en una VM local

Paquete portátil para Windows x64. Contiene cuatro aplicaciones independientes sin firma. No incluye Windows, ISO ni instalador.

1. Usa una VM de Windows 11 x64 con controlador gráfico compatible con DirectX 12. Guarda un punto de control. No necesitas compartir carpetas del anfitrión.
2. Descarga el ZIP de una ejecución correcta del repositorio kwbw/OxideOS dentro de la VM. Extrae todo en una carpeta local. Conserva los cuatro EXE juntos. No se requieren permisos de administrador.
3. Abre PowerShell en esa carpeta y compara los hashes de los ejecutables con SHA256SUMS.txt usando el comando siguiente. Si difieren, descarta esa copia. El manifiesto permite detectar daños y no sustituye una firma del editor.

~~~powershell
Get-FileHash -Algorithm SHA256 -Path .\oxide-*.exe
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

Cierra las aplicaciones al terminar. Registra el commit de VERSION.txt, versión de Windows, hipervisor, GPU virtual, escala de pantalla y resultado por paso. Si no aparece la ventana, revisa la compatibilidad DirectX 12 de la GPU virtual. No cambies la protección de Windows para abrir la aplicación.
