//! Integracion con Windows: energia, ventanas activas, inicio automatico y fondo del escritorio.
use crate::{config::Situacion, idioma::t, ruta_mpv, carpeta_datos, wide, Hwnd, Rect};
use std::{ffi::c_void, fs, path::PathBuf, process::Command, ptr::null_mut,
    sync::{atomic::{AtomicU32, Ordering}, Once}};

#[repr(C)]
#[derive(Default)]
struct Energia { linea: u8, bateria: u8, porcentaje: u8, ahorro: u8, restante: u32, total: u32 }

// "Ahorro de energia" de Windows 11 24H2: su nivel estandar no aparece en GetSystemPowerStatus.
#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);
static GUID_AHORRO: Guid = Guid(0x550E_8400, 0xE29B, 0x41D4, [0xA7, 0x16, 0x44, 0x66, 0x55, 0x44, 0x00, 0x00]);
static NIVEL_AHORRO: AtomicU32 = AtomicU32::new(0); // 0 = apagado

type Aviso = unsafe extern "system" fn(*const c_void, u32, *const u8) -> u32;
#[repr(C)]
struct Suscripcion { aviso: Aviso, contexto: *const c_void }

#[link(name = "powrprof")]
extern "system" {
    fn PowerSettingRegisterNotification(guid: *const Guid, flags: u32, destino: *const Suscripcion,
        registro: *mut *mut c_void) -> u32;
}

/// Windows llama aqui al registrarse y cada vez que cambia el modo.
unsafe extern "system" fn al_cambiar_ahorro(_: *const c_void, _: u32, dato: *const u8) -> u32 {
    if !dato.is_null() {
        // POWERBROADCAST_SETTING: GUID (16 bytes), longitud (4) y el valor.
        let largo = dato.add(16).cast::<u32>().read_unaligned();
        if largo >= 4 { NIVEL_AHORRO.store(dato.add(20).cast::<u32>().read_unaligned(), Ordering::Relaxed); }
    }
    0
}

fn vigilar_ahorro() {
    static UNA_VEZ: Once = Once::new();
    UNA_VEZ.call_once(|| unsafe {
        // Debe seguir viva mientras la app este abierta.
        let s = Box::leak(Box::new(Suscripcion { aviso: al_cambiar_ahorro, contexto: std::ptr::null() }));
        let mut registro = null_mut();
        // 2 = DEVICE_NOTIFY_CALLBACK. En Windows anteriores no avisa y queda el metodo clasico.
        PowerSettingRegisterNotification(&GUID_AHORRO, 2, s, &mut registro);
    });
}

#[link(name = "kernel32")]
extern "system" { fn GetUserDefaultUILanguage() -> u16; }

/// true si Windows no esta en espanol (0x0A es el codigo del espanol).
pub fn windows_en_ingles() -> bool { unsafe { GetUserDefaultUILanguage() & 0x3FF != 0x0A } }

#[link(name = "kernel32")]
extern "system" { fn GetSystemPowerStatus(e: *mut Energia) -> i32; }
#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> Hwnd;
    fn GetWindowThreadProcessId(h: Hwnd, pid: *mut u32) -> u32;
    fn IsZoomed(h: Hwnd) -> i32;
    fn IsIconic(h: Hwnd) -> i32;
    fn GetWindowRect(h: Hwnd, r: *mut Rect) -> i32;
    fn GetClassNameW(h: Hwnd, buf: *mut u16, max: i32) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SystemParametersInfoW(accion: u32, n: u32, dato: *mut c_void, flags: u32) -> i32;
}
#[link(name = "advapi32")]
extern "system" {
    fn RegSetKeyValueW(k: isize, sub: *const u16, nombre: *const u16, tipo: u32, dato: *const c_void, n: u32) -> i32;
    fn RegDeleteKeyValueW(k: isize, sub: *const u16, nombre: *const u16) -> i32;
    fn RegGetValueW(k: isize, sub: *const u16, nombre: *const u16, flags: u32, tipo: *mut u32,
        dato: *mut c_void, n: *mut u32) -> i32;
}

const HKCU: isize = 0x8000_0001u32 as i32 as isize;
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

pub fn situacion() -> Situacion {
    vigilar_ahorro();
    let mut s = Situacion::default();
    unsafe {
        let mut e = Energia::default();
        if GetSystemPowerStatus(&mut e) != 0 {
            s.bateria = e.linea == 0;
            s.ahorro = e.ahorro == 1;
        }
        s.ahorro |= NIVEL_AHORRO.load(Ordering::Relaxed) != 0;
        let h = GetForegroundWindow();
        if h.is_null() || IsIconic(h) != 0 { return s; }
        // Ni el escritorio, ni la barra de tareas, ni la propia LiveEngine cuentan como "una app".
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        let mut buf = [0u16; 64];
        let n = GetClassNameW(h, buf.as_mut_ptr(), 64).max(0) as usize;
        let clase = String::from_utf16_lossy(&buf[..n]);
        if pid == std::process::id() || ["Progman", "WorkerW", "Shell_TrayWnd"].contains(&clase.as_str()) { return s; }
        s.app_enfocada = true;
        let mut r = Rect::default();
        s.tapado = IsZoomed(h) != 0 || (GetWindowRect(h, &mut r) != 0 && r.left <= 0 && r.top <= 0
            && r.right >= GetSystemMetrics(0) && r.bottom >= GetSystemMetrics(1));
    }
    s
}

pub fn inicia_con_windows() -> bool {
    unsafe {
        RegGetValueW(HKCU, wide(RUN).as_ptr(), wide("LiveEngine").as_ptr(), 2, null_mut(), null_mut(), null_mut()) == 0
    }
}

pub fn iniciar_con_windows(activar: bool) -> Result<(), String> {
    let (sub, nombre) = (wide(RUN), wide("LiveEngine"));
    let codigo = if activar {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let valor = wide(&format!("\"{}\" --fondo", exe.display()));
        unsafe { RegSetKeyValueW(HKCU, sub.as_ptr(), nombre.as_ptr(), 1, valor.as_ptr().cast(), (valor.len() * 2) as u32) }
    } else {
        unsafe { RegDeleteKeyValueW(HKCU, sub.as_ptr(), nombre.as_ptr()) }
    };
    if codigo == 0 { Ok(()) } else { Err(format!("{} {codigo}).", t("Windows no permitio el cambio (error"))) }
}

/// Imagen que Windows tiene puesta como fondo.
pub fn fondo_actual() -> String {
    let mut buf = vec![0u16; 1024];
    unsafe { SystemParametersInfoW(0x73, buf.len() as u32, buf.as_mut_ptr().cast(), 0); }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(0);
    String::from_utf16_lossy(&buf[..n])
}

pub fn poner_fondo(ruta: &str) -> bool {
    let mut w = wide(ruta);
    unsafe { SystemParametersInfoW(20, 0, w.as_mut_ptr().cast(), 3) != 0 }
}

/// Saca un fotograma del video para usarlo como fondo normal de Windows.
pub fn fotograma(video: &str) -> Result<PathBuf, String> {
    let dir = carpeta_datos().join("fotograma");
    let _ = fs::create_dir_all(&dir);
    let salida = dir.join("00000001.jpg");
    let _ = fs::remove_file(&salida);
    let mut opcion = std::ffi::OsString::from("--vo-image-outdir=");
    opcion.push(&dir);
    ruta_mpv().and_then(|exe| Command::new(exe)
        .args(["--no-config", "--no-audio", "--vo=image", "--vo-image-format=jpg", "--start=10%",
               "--frames=1", "--loop-file=no", "--really-quiet",
               "--media-controls=no"])
        .arg(opcion).arg("--").arg(video).spawn())
        .and_then(|mut hijo| {
            // Maximo 15 segundos: un video problematico no debe dejar esto colgado.
            for _ in 0..150 {
                if hijo.try_wait()?.is_some() { return Ok(()); }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            hijo.kill()
        })
        .map_err(|e| format!("{} {e}", t("No pude abrir mpv:")))?;
    // Nombre distinto por video, para que Windows note el cambio.
    let marca = video.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b.into()));
    let destino = carpeta_datos().join(format!("fondo-windows-{marca:08x}.jpg"));
    fs::copy(&salida, &destino).map_err(|_| t("No pude sacar una imagen de este video.").to_string())?;
    Ok(destino)
}
