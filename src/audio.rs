//! Medidor de sonido: cuanto suena ahora mismo por la salida de audio de Windows (IAudioMeterInformation).
//!
//! Sirve para que el aura y las barras del widget de musica reaccionen a lo que escuchas, venga de donde
//! venga. Sin librerias externas: se llama por la tabla de metodos de cada objeto COM, como en musica.rs.
//! Proteccion: si abrir el medidor cierra la app de golpe queda el archivo `aura-fallo` y no se vuelve a
//! intentar hasta pulsar "Restablecer" (Widgets); mientras tanto el movimiento se simula.
use crate::{carpeta_datos, musica::{liberar, metodo}, registrar};
use std::{ffi::c_void, mem::transmute, ptr::{null, null_mut}, sync::{atomic::{AtomicBool, AtomicU32, Ordering},
    OnceLock}, thread, time::{Duration, Instant}};

/// Quien pide el medidor (el hilo solo trabaja mientras alguien lo pida).
pub const AURA: u32 = 1;
pub const BARRAS: u32 = 2;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);
const CLSID_ENUMERADOR: Guid = Guid(0xBCDE_0395, 0xE52F, 0x467C, [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E]);
const IID_ENUMERADOR: Guid = Guid(0xA956_64D2, 0x9614, 0x4F35, [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6]);
const IID_MEDIDOR: Guid = Guid(0xC022_16F6, 0x8C67, 0x4B5B, [0x9D, 0x00, 0xD0, 0x08, 0xE7, 0x3E, 0x00, 0x64]);

const ENUMERADOR_SALIDA_PREDETERMINADA: usize = 4; // IMMDeviceEnumerator::GetDefaultAudioEndpoint
const DISPOSITIVO_ACTIVAR: usize = 3; // IMMDevice::Activate
const MEDIDOR_PICO: usize = 3; // IAudioMeterInformation::GetPeakValue

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reservado: *const c_void, modo: u32) -> i32;
    fn CoCreateInstance(clase: *const Guid, externo: *mut c_void, contexto: u32, iid: *const Guid,
        objeto: *mut *mut c_void) -> i32;
}

static PIDEN: AtomicU32 = AtomicU32::new(0);
static PICO: AtomicU32 = AtomicU32::new(0); // f32 en bits
static FUNCIONA: AtomicBool = AtomicBool::new(false);
static BLOQUEADO: AtomicBool = AtomicBool::new(false);
static ARRANCADO: AtomicBool = AtomicBool::new(false);

fn archivo_fallo() -> std::path::PathBuf { carpeta_datos().join("aura-fallo") }

/// Segundos desde que empezo la app: reloj comun para las animaciones.
pub fn reloj() -> f32 {
    static INICIO: OnceLock<Instant> = OnceLock::new();
    INICIO.get_or_init(Instant::now).elapsed().as_secs_f32()
}

/// Pide o deja de pedir el medidor.
pub fn pedir(quien: u32, si: bool) {
    if si {
        PIDEN.fetch_or(quien, Ordering::Relaxed);
        iniciar();
    } else {
        PIDEN.fetch_and(!quien, Ordering::Relaxed);
    }
}

/// Lo que suena ahora (0 a 1), o None si el medidor no esta disponible.
pub fn pico() -> Option<f32> {
    FUNCIONA.load(Ordering::Relaxed).then(|| f32::from_bits(PICO.load(Ordering::Relaxed)))
}

/// Vuelve a permitir el medidor si uno anterior cerro la app.
pub fn reactivar() {
    let _ = std::fs::remove_file(archivo_fallo());
    BLOQUEADO.store(false, Ordering::Relaxed);
}

fn iniciar() {
    if ARRANCADO.load(Ordering::Relaxed) { return; }
    if archivo_fallo().exists() {
        if !BLOQUEADO.swap(true, Ordering::Relaxed) {
            registrar("audio: desactivado porque el intento anterior cerro la app (Widgets > Restablecer lo reactiva)");
        }
        return;
    }
    BLOQUEADO.store(false, Ordering::Relaxed);
    ARRANCADO.store(true, Ordering::Relaxed);
    thread::spawn(hilo);
}

fn hilo() {
    unsafe { CoInitializeEx(null(), 0); } // multihilo
    let mut medidor: *mut c_void = null_mut();
    let mut ultimo_error = String::new();
    loop {
        if PIDEN.load(Ordering::Relaxed) == 0 {
            if !medidor.is_null() { unsafe { liberar(medidor); } medidor = null_mut(); }
            FUNCIONA.store(false, Ordering::Relaxed);
            thread::sleep(Duration::from_millis(250));
            continue;
        }
        if medidor.is_null() {
            let marca = archivo_fallo();
            let _ = std::fs::write(&marca, b"1");
            let abierto = unsafe { abrir() };
            let _ = std::fs::remove_file(&marca);
            match abierto {
                Ok(m) => { medidor = m; ultimo_error.clear(); }
                Err(e) => {
                    // Cada fallo distinto se anota una sola vez.
                    if e != ultimo_error { registrar(&format!("audio: {e}")); ultimo_error = e; }
                    FUNCIONA.store(false, Ordering::Relaxed);
                    thread::sleep(Duration::from_secs(3));
                    continue;
                }
            }
        }
        let mut pico = 0f32;
        let hr = unsafe {
            let f: unsafe extern "system" fn(*mut c_void, *mut f32) -> i32 = transmute(metodo(medidor, MEDIDOR_PICO));
            f(medidor, &mut pico)
        };
        if hr == 0 {
            PICO.store(pico.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
            FUNCIONA.store(true, Ordering::Relaxed);
        } else {
            // El dispositivo cambio (por ejemplo, se conectaron audifonos): se vuelve a abrir.
            unsafe { liberar(medidor); }
            medidor = null_mut();
            FUNCIONA.store(false, Ordering::Relaxed);
        }
        thread::sleep(Duration::from_millis(33));
    }
}

/// Abre el medidor de la salida de audio predeterminada.
unsafe fn abrir() -> Result<*mut c_void, String> {
    let mut enumerador: *mut c_void = null_mut();
    let hr = CoCreateInstance(&CLSID_ENUMERADOR, null_mut(), 23, &IID_ENUMERADOR, &mut enumerador);
    if hr != 0 || enumerador.is_null() { return Err(format!("no hay acceso al audio (codigo {hr:#x})")); }
    let mut dispositivo: *mut c_void = null_mut();
    let f: unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> i32 =
        transmute(metodo(enumerador, ENUMERADOR_SALIDA_PREDETERMINADA));
    let hr = f(enumerador, 0, 0, &mut dispositivo); // salida, consola
    liberar(enumerador);
    if hr != 0 || dispositivo.is_null() { return Err(format!("no hay salida de audio (codigo {hr:#x})")); }
    let mut medidor: *mut c_void = null_mut();
    let g: unsafe extern "system" fn(*mut c_void, *const Guid, u32, *mut c_void, *mut *mut c_void) -> i32 =
        transmute(metodo(dispositivo, DISPOSITIVO_ACTIVAR));
    let hr = g(dispositivo, &IID_MEDIDOR, 23, null_mut(), &mut medidor);
    liberar(dispositivo);
    if hr != 0 || medidor.is_null() { return Err(format!("no se pudo abrir el medidor (codigo {hr:#x})")); }
    Ok(medidor)
}
