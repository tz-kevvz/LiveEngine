# LiveEngine

Fondos animados para Windows 10/11 con interfaz. El .exe ya lleva mpv dentro.

## Generar el .exe (sin instalar nada)
1. Crea una cuenta en github.com y un repositorio nuevo.
2. Descomprime este zip y sube TODO su contenido (incluida la carpeta .github)
   con "uploading an existing file". Confirma con "Commit changes".
3. Abre la pestana "Actions" y espera a que "Compilar LiveEngine" salga en verde.
4. Entra a esa ejecucion y, en "Artifacts", descarga "LiveEngine".
5. Descomprime y abre LiveEngine.exe.

Si "Actions" no muestra nada, la carpeta .github no se subio: usa
"Add file > Create new file", nombralo .github/workflows/compilar.yml
y pega el contenido de ese archivo.

## Usar
- + Agregar: elige un video o GIF.
- Aplicar (o doble clic): lo activa.
- Detener: quita el fondo.
- Minimiza la ventana para dejarlo corriendo; si la cierras, el fondo se detiene.

mpv es software libre (GPL); tenlo en cuenta si repartes el .exe.
