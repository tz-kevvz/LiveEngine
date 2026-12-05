# LiveEngine

Fondos animados para Windows, escritos en Rust. Reproduce videos detras de los
iconos del escritorio usando [mpv](https://mpv.io).

## Funciones
- Biblioteca de fondos: agrega o arrastra videos y GIF.
- Pausa configurable: app enfocada, pantalla completa, ahorro de energia y bateria.
- Inicio con Windows y recuperacion del ultimo fondo.
- Opcion de poner una imagen del video como fondo normal de Windows.
- Widgets de escritorio: dia, fecha, hora y saludo, que puedes arrastrar.
- Sonido opcional, cuatro temas y ejecucion en segundo plano.
- Acceso a MoeWalls y otros sitios desde el navegador.

## Instalacion
1. Descarga `LiveEngine-Setup.exe` desde la seccion **Releases** y ejecutalo.
2. Elige la carpeta y si quieres un acceso en el escritorio.

Se instala solo para tu usuario, sin permisos de administrador. Tambien hay una
version portatil (`LiveEngine.exe`). Pensado para Windows 10 y 11 de 64 bits.

## Aviso sobre la firma
LiveEngine **no está firmado digitalmente**, así que Windows no puede verificar
quién lo publica.

- **SmartScreen** puede mostrar una advertencia al abrir el instalador.
- **Smart App Control** puede bloquear el instalador, la aplicación o el
  reproductor incluido (mpv). No permite hacer excepciones para un solo programa.

No recomendamos desactivar la protección de Windows solo para usar LiveEngine.
En caso de que desee desactivarlo para instalar esta app, revise si fue descargado desde este reposotorio, puede reactivarlo despues de la instalacion.
Descarga la app únicamente desde la sección **Releases** de este repositorio.
Cada lanzamiento incluye `SHA256.txt` para comprobar que el archivo no cambió
(en PowerShell: `Get-FileHash .\LiveEngine-Setup.exe`). Esa comprobación no
sustituye una firma digital.

## Privacidad
LiveEngine no pide cuentas ni envia datos. Guarda tu lista, configuracion y un
registro de errores en `%LOCALAPPDATA%\LiveEngine`. Los botones de busqueda
abren sitios externos en tu navegador, con sus propias politicas.

## Desinstalar
Configuracion de Windows > Aplicaciones instaladas > LiveEngine > Desinstalar.
(Version portatil: desactiva "Iniciar con Windows" y el fondo de Windows, sal
desde el icono junto al reloj y borra el `.exe` y `%LOCALAPPDATA%\LiveEngine`.)

## Fondos
La app no incluye fondos. Los videos de terceros pertenecen a sus autores;
respeta las condiciones del sitio donde los descargues.

## Licencia
LiveEngine se publica bajo la [GPL-3.0](LICENSE).
El ejecutable incluye una compilacion de **mpv** (GPL) hecha por
[zhongfly/mpv-winbuild](https://github.com/zhongfly/mpv-winbuild), que a su vez
incluye FFmpeg y otras bibliotecas. La version exacta y los enlaces a su codigo
fuente van en el archivo `MPV-INFO.txt` de cada lanzamiento.

LiveEngine no esta afiliado a Wallpaper Engine, Lively Wallpaper ni MoeWalls.
