# Publicar LiveEngine 1.0.0

## Datos del lanzamiento
- Etiqueta (tag): `v1.0.0`
- Titulo: `LiveEngine 1.0.0`
- Descripcion del repositorio: `Fondos animados para Windows, ligeros y sin cuentas. Hecho en Rust.`
- Temas (topics): `rust`, `windows`, `live-wallpaper`, `desktop`, `mpv`
- Notas: el contenido de `NOTAS-VERSION.md`

## Pasos
1. En GitHub: Add file > Upload files. Sube `src`, `assets`, `build.rs`, `Cargo.toml`,
   `Cargo.lock`, `instalador`, `LEEME.md`, `README.md`, `LICENSE`, `NOTAS-VERSION.md` y confirma.
2. Add file > Create new file. Nombre: `.github/workflows/publicar.yml`.
   Pega el contenido de ese archivo y confirma.
3. Actions > Publicar version > Run workflow > `v1.0.0` > Run workflow.
4. Cuando salga en verde: Releases > abre el borrador (Draft).
5. Revisa que tenga: LiveEngine-Setup.exe, LiveEngine.exe, SHA256.txt, MPV-INFO.txt, LICENSE y mpv-fuente-*.tar.gz.
6. Descarga LiveEngine-Setup.exe y pruebalo (lista de abajo).
7. Si todo va bien: edita el borrador > Publish release.
8. En la pagina principal, engrane de "About": pega la descripcion y los temas.

## Pruebas antes de publicar
- [ ] El instalador pregunta carpeta, acceso directo y abrir al finalizar
- [ ] Desinstalar quita la app, el inicio automatico y restaura el fondo
- [ ] Abre y muestra el icono
- [ ] Pone un video detras de los iconos
- [ ] Sin sonido no aparece en el panel multimedia
- [ ] Pausas de rendimiento
- [ ] Fondo de Windows: activar y desactivar
- [ ] Inicia con Windows y recupera el fondo
- [ ] Cerrar deja la app junto al reloj; "Salir" la cierra
- [ ] Probado en otra PC, si es posible

## Siguientes versiones
Sube los cambios, edita `NOTAS-VERSION.md`, cambia `version` en `Cargo.toml`
y ejecuta "Publicar version" con la nueva etiqueta (ej. `v1.0.1`).
