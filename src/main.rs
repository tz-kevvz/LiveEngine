//! LiveEngine: fondos animados para Windows. Rust maneja el escritorio, mpv el video.
#![windows_subsystem = "windows"]
#![allow(non_snake_case)]
mod audio;
mod aura;
mod config;
mod diseno;
mod gui;
mod idioma;
mod letras;
mod motor_aura;
mod musica;
mod sistema;
mod texto;
mod version;
mod widgets;

use std::{env, ffi::c_void, fs::{self, OpenOptions}, io::Write, path::PathBuf, process::{Child, Command}, ptr::null, thread, time::Duration};

type Hwnd = *mut c_void;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }

#[link(name = "user32")]
extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
    fn FindWindowExW(parent: Hwnd, after: Hwnd, class: *const u16, title: *const u16) -> Hwnd;
    fn SendMessageTimeoutW(h: Hwnd, msg: u32, w: usize, l: isize, flags: u32, ms: u32, res: *mut usize) -> isize;
    fn SetProcessDPIAware() -> i32;
    fn IsWindow(h: Hwnd) -> i32;
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

unsafe fn child(parent: Hwnd, after: Hwnd, class: &str) -> Hwnd {
    FindWindowExW(parent, after, wide(class).as_ptr(), null())
}

/// Busca la ventana WorkerW que queda detras de los iconos del escritorio.
unsafe fn ventana_fondo() -> Option<Hwnd> {
    let progman = FindWindowW(wide("Progman").as_ptr(), null());
    if progman.is_null() { return None; }
    // Mensaje no documentado: pide al Explorador que cree el WorkerW.
    let mut res = 0usize;
    SendMessageTimeoutW(progman, 0x052C, 0xD, 0x1, 0, 1000, &mut res);
    thread::sleep(Duration::from_millis(300));

    // Windows 10 y 11 anteriores a 24H2: WorkerW de nivel superior.
    let mut top: Hwnd = std::ptr::null_mut();
    loop {
        top = child(std::ptr::null_mut(), top, "WorkerW");
        let dueno = if top.is_null() { progman } else { top };
        if !child(dueno, std::ptr::null_mut(), "SHELLDLL_DefView").is_null() && !top.is_null() {
            let w = child(std::ptr::null_mut(), top, "WorkerW");
            if !w.is_null() { return Some(w); }
        }
        if top.is_null() { break; }
    }
    // Windows 11 24H2 o posterior: WorkerW es hijo de Progman.
    let w = child(progman, std::ptr::null_mut(), "WorkerW");
    (!w.is_null()).then_some(w)
}

#[cfg(feature = "mpv-incluido")]
const MPV: &[u8] = include_bytes!("../vendor/mpv.exe");

/// Carpeta donde se guardan la lista de fondos y el mpv extraido.
fn carpeta_datos() -> PathBuf {
    let base = env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(env::temp_dir);
    let dir = base.join("LiveEngine");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Anota lo que pasa en registro.txt, para poder diagnosticar fallos.
fn registrar(texto: &str) {
    let archivo = carpeta_datos().join("registro.txt");
    if fs::metadata(&archivo).is_ok_and(|m| m.len() > 100_000) { let _ = fs::remove_file(&archivo); }
    let hora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(archivo) {
        let _ = writeln!(f, "{hora} {texto}");
    }
}

/// Ruta de mpv: el que va dentro del exe o, si se compilo sin el, el del PATH.
fn ruta_mpv() -> std::io::Result<PathBuf> {
    #[cfg(feature = "mpv-incluido")]
    {
        let destino = carpeta_datos().join("mpv.exe");
        if fs::metadata(&destino).map(|m| m.len()).ok() != Some(MPV.len() as u64) {
            fs::write(&destino, MPV)?;
        }
        Ok(destino)
    }
    #[cfg(not(feature = "mpv-incluido"))]
    Ok(PathBuf::from("mpv"))
}

/// Un fondo en reproduccion. Al soltarlo se cierra mpv.
struct Fondo { mpv: Child, pipe: String, pausado: bool, ventana: Hwnd }

impl Fondo {
    fn nuevo(video: &str, sonido: bool, rellenar: bool) -> Result<Fondo, String> {
        if !std::path::Path::new(video).is_file() {
            return Err(format!("{}\n{video}", idioma::t("No encuentro el archivo:")));
        }
        let ventana = unsafe { ventana_fondo() }.ok_or_else(|| idioma::t("No pude encontrar la ventana del escritorio.").to_string())?;
        let pipe = format!(r"\\.\pipe\liveengine-{}", std::process::id());
        let mpv = ruta_mpv()
            .and_then(|exe| Command::new(exe)
                .arg(format!("--wid={}", ventana as usize))
                .arg(format!("--input-ipc-server={pipe}"))
                .args(["--no-config", "--loop-file=inf", "--hwdec=auto-safe",
                       "--profile=fast", "--no-osc", "--no-input-default-bindings",
                       "--really-quiet"])
                .arg(if sonido { "--mute=no" } else { "--no-audio" })
                // Sin sonido, tampoco se anuncia como reproductor en el panel multimedia.
                .arg(if sonido { "--media-controls=yes" } else { "--media-controls=no" })
                .arg("--input-media-keys=no")
                .arg(if rellenar { "--panscan=1.0" } else { "--panscan=0.0" })
                .arg("--")
                .arg(video)
                .spawn())
            .map_err(|e| format!("{} {e}", idioma::t("No pude abrir mpv:")))?;
        Ok(Fondo { mpv, pipe, pausado: false, ventana })
    }

    /// false si mpv se cerro o Windows destruyo la ventana del escritorio.
    fn vivo(&mut self) -> bool {
        matches!(self.mpv.try_wait(), Ok(None)) && unsafe { IsWindow(self.ventana) != 0 }
    }

    /// Pausa o reanuda el video.
    fn pausar(&mut self, tapado: bool) {
        if tapado == self.pausado { return; }
        let cmd = format!("{{\"command\":[\"set_property\",\"pause\",{tapado}]}}\n");
        let enviado = OpenOptions::new().write(true).open(&self.pipe)
            .and_then(|mut f| f.write_all(cmd.as_bytes()));
        if enviado.is_ok() { self.pausado = tapado; }
    }
}

impl Drop for Fondo {
    fn drop(&mut self) {
        let _ = self.mpv.kill();
        let _ = self.mpv.wait();
    }
}

fn main() {
    std::panic::set_hook(Box::new(|p| registrar(&format!("ERROR {p}"))));
    unsafe { SetProcessDPIAware(); }
    gui::ejecutar();
}
