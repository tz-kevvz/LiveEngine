# LiveEngine

**Español** | [English](#english)

Fondos animados para Windows, escritos en Rust. Reproduce videos detras de los
iconos del escritorio usando [mpv](https://mpv.io).

## Funciones
- Biblioteca de fondos: agrega o arrastra videos y GIF.
- Pausa configurable: app enfocada, pantalla completa, ahorro de energia y bateria.
- Inicio con Windows y recuperacion del ultimo fondo.
- Opcion de poner una imagen del video como fondo normal de Windows.
- Widget de escritorio con 5 diseños: activa dia, fecha, hora y saludo, y arrastralo.
- Widget de musica aparte: portada, titulo, artista y botones de anterior, pausa y siguiente. Funciona con Spotify, el navegador y cualquier reproductor que se anuncie a Windows, y puede tomar su color de la portada, con barras animadas opcionales.
- Aura musical (fondo interactivo): manchas de luz con los colores de la portada que laten con lo que suena. Reemplaza al video y se activa en Widgets.
- En español e ingles.
- Aviso cuando se publica una version nueva.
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
Descarga la app únicamente desde la sección **Releases** de este repositorio.
Cada lanzamiento incluye `SHA256.txt` para comprobar que el archivo no cambió
(en PowerShell: `Get-FileHash .\LiveEngine-Setup.exe`). Esa comprobación no
sustituye una firma digital.

## Privacidad
LiveEngine no pide cuentas ni recopila datos. Guarda tu lista, configuracion y un
registro de errores en `%LOCALAPPDATA%\LiveEngine`.

Para avisarte de versiones nuevas, consulta a GitHub al abrirse y cada 6 horas.
Como en cualquier conexion, GitHub recibe tu direccion IP; no se envia nada de tu
biblioteca ni de tu configuracion. Puedes apagarlo en **Configuracion > Avisar de
versiones nuevas**. La app no descarga ni instala actualizaciones por su cuenta:
el boton solo abre la pagina de descarga.

El widget de musica lee en tu equipo lo que Windows sabe del reproductor activo (titulo,
artista y portada) y envia las teclas multimedia. No guarda ni envia nada de eso. Las barras y el aura miden
cuanto suena por la salida de audio (solo el nivel, nunca el sonido) y tampoco guardan nada.

Los botones de busqueda abren sitios externos en tu navegador, con sus propias
politicas.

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

---

## English

Animated wallpapers for Windows, written in Rust. Videos and GIFs play behind
your desktop icons using [mpv](https://mpv.io).

### Features
- Wallpaper library with drag and drop.
- Configurable pause: focused app, fullscreen, energy saver and battery.
- Start with Windows and restore the last wallpaper.
- Optionally set a frame of the video as the regular Windows wallpaper.
- Desktop widget with 5 designs: day, date, time and greeting.
- Separate music widget: cover art, title, artist and previous / pause / next buttons. Works with Spotify, the browser and any player that reports to Windows, and can take its color from the cover, with optional animated bars.
- Music aura (interactive wallpaper): lights in the colors of the cover that pulse with what you hear. It replaces the video and is turned on in Widgets.
- English and Spanish.
- Optional sound, four themes and background mode.
- Notifies you when a new version is published.

### Install
Download `LiveEngine-Setup.exe` from **Releases** and run it. It installs for your
user only. A portable `LiveEngine.exe` is also available. 64-bit Windows 10 and 11.

### About code signing
LiveEngine is **not digitally signed**, so Windows cannot verify the publisher.
SmartScreen may show a warning, and Smart App Control may block the installer,
the app or the bundled player (mpv), with no per-app exception. We do not
recommend turning off Windows protection just to use LiveEngine. Download it only
from this repository's **Releases**; `SHA256.txt` lets you check the file did not
change, but it is not a substitute for a signature.

### Privacy
No accounts and no data collection. Your settings stay in
`%LOCALAPPDATA%\LiveEngine`. To announce new versions the app contacts GitHub on
startup and every 6 hours (GitHub sees your IP address). Turn it off in
**Settings > Notify about new versions**. Nothing is downloaded or installed
automatically. The music widget reads what Windows already knows about the active player
(title, artist, cover) on your PC and sends media keys; none of it is stored or sent. The bars and the aura measure how loud
your audio output is (the level only, never the sound) and store nothing either.

### Wallpapers and license
No wallpapers are included; third-party videos belong to their authors.
Licensed under [GPL-3.0](LICENSE). Includes mpv (GPL) built by
[zhongfly/mpv-winbuild](https://github.com/zhongfly/mpv-winbuild); see
`MPV-INFO.txt` in each release. Not affiliated with Wallpaper Engine, Lively
Wallpaper or MoeWalls.
