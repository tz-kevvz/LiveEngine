//! Widget de musica: una tarjeta con la portada, el titulo y los botones de lo que suena en Windows.
//!
//! Sin librerias externas. Lee el reproductor activo con la API multimedia de Windows (WinRT),
//! llamandola por la tabla de metodos de cada objeto COM. Los botones envian las teclas multimedia
//! de Windows, asi que funcionan con cualquier reproductor (Spotify, navegador, etc.).
//!
//! Proteccion: si una lectura deja la app cerrada de golpe, queda el archivo `musica-fallo` y el
//! widget no vuelve a leer hasta que se pulse "Restablecer" (Widgets). Cada fallo se anota en registro.txt.
use crate::{audio, carpeta_datos, config::Config, idioma::t, motor_aura, registrar, wide, Hwnd};
use std::{cell::{Cell, RefCell}, ffi::c_void, mem::transmute, ptr::{null, null_mut},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}, thread, time::Duration};

type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
struct Clase {
    style: u32, proc_: WndProc, cls_extra: i32, wnd_extra: i32, instance: Hwnd,
    icon: Hwnd, cursor: Hwnd, brush: Hwnd, menu: *const u16, name: *const u16,
}
#[repr(C)]
struct Cabecera { size: u32, width: i32, height: i32, planes: u16, bits: u16, compression: u32,
    image: u32, xppm: i32, yppm: i32, used: u32, important: u32, colores: [u32; 1] }
#[repr(C)]
struct Mezcla { op: u8, flags: u8, alfa: u8, formato: u8 }
#[repr(C)]
struct PosVentana { hwnd: Hwnd, despues: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32 }
#[repr(C)]
struct Caja { x: f32, y: f32, w: f32, h: f32 }
#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

// Identificadores de las interfaces de Windows que se usan.
const IID_FABRICA: Guid = Guid(0x2050_C4EE, 0x11A0, 0x57DE, [0xAE, 0xD7, 0xC9, 0x7C, 0x70, 0x33, 0x82, 0x45]);
const IID_ASINCRONO: Guid = Guid(0x0000_0036, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_FLUJO: Guid = Guid(0x905A_0FE1, 0xBC53, 0x11DF, [0x8C, 0x49, 0x00, 0x1E, 0x4F, 0xC6, 0x86, 0xDA]);
const IID_ISTREAM: Guid = Guid(0x0000_000C, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);

// Posicion de cada metodo en la tabla de su interfaz (los 6 primeros son IUnknown e IInspectable).
const FABRICA_PEDIR: usize = 6; // IGlobalSystemMediaTransportControlsSessionManagerStatics::RequestAsync
const GESTOR_SESION_ACTUAL: usize = 6; // ...SessionManager::GetCurrentSession
const SESION_PROPIEDADES: usize = 7; // ...Session::TryGetMediaPropertiesAsync
const SESION_REPRODUCCION: usize = 9; // ...Session::GetPlaybackInfo
const REPRODUCCION_ESTADO: usize = 7; // ...PlaybackInfo::PlaybackStatus (4 = sonando)
const PROP_TITULO: usize = 6; // ...MediaProperties::Title
const PROP_ARTISTA_ALBUM: usize = 8; // ...AlbumArtist
const PROP_ARTISTA: usize = 9; // ...Artist
const PROP_PORTADA: usize = 15; // ...Thumbnail
const REFERENCIA_ABRIR: usize = 6; // IRandomAccessStreamReference::OpenReadAsync
const ASINC_ESTADO: usize = 7; // IAsyncInfo::Status
const ASINC_RESULTADO: usize = 8; // IAsyncOperation<T>::GetResults

#[link(name = "runtimeobject")]
extern "system" {
    fn RoInitialize(tipo: i32) -> i32;
    fn RoGetActivationFactory(clase: *mut c_void, iid: *const Guid, fabrica: *mut *mut c_void) -> i32;
    fn WindowsCreateString(origen: *const u16, largo: u32, cadena: *mut *mut c_void) -> i32;
    fn WindowsDeleteString(cadena: *mut c_void) -> i32;
    fn WindowsGetStringRawBuffer(cadena: *mut c_void, largo: *mut u32) -> *const u16;
}
#[link(name = "shcore")]
extern "system" {
    fn CreateStreamOverRandomAccessStream(origen: *mut c_void, iid: *const Guid, destino: *mut *mut c_void) -> i32;
}
#[link(name = "kernel32")]
extern "system" { fn GetModuleHandleW(name: *const u16) -> Hwnd; }
#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const Clase) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32,
        w: i32, h: i32, parent: Hwnd, menu: usize, instance: Hwnd, param: *const c_void) -> Hwnd;
    fn DefWindowProcW(h: Hwnd, msg: u32, w: usize, l: isize) -> isize;
    fn DestroyWindow(h: Hwnd) -> i32;
    fn IsWindow(h: Hwnd) -> i32;
    fn ShowWindow(h: Hwnd, cmd: i32) -> i32;
    fn SetWindowPos(h: Hwnd, despues: isize, x: i32, y: i32, w: i32, hh: i32, flags: u32) -> i32;
    fn GetWindowRect(h: Hwnd, r: *mut crate::Rect) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetDpiForSystem() -> u32;
    fn GetDC(h: Hwnd) -> Hwnd;
    fn ReleaseDC(h: Hwnd, dc: Hwnd) -> i32;
    fn LoadCursorW(instance: Hwnd, name: usize) -> Hwnd;
    fn UpdateLayeredWindow(h: Hwnd, destino: Hwnd, pos: *const [i32; 2], tam: *const [i32; 2], origen: Hwnd,
        pos_origen: *const [i32; 2], clave: u32, mezcla: *const Mezcla, flags: u32) -> i32;
    fn keybd_event(tecla: u8, scan: u8, flags: u32, extra: usize);
    fn SetTimer(h: Hwnd, id: usize, ms: u32, f: *const c_void) -> usize;
    fn KillTimer(h: Hwnd, id: usize) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: Hwnd) -> Hwnd;
    fn CreateDIBSection(hdc: Hwnd, info: *const Cabecera, uso: u32, bits: *mut *mut u8, seccion: Hwnd, off: u32) -> Hwnd;
    fn SelectObject(hdc: Hwnd, o: Hwnd) -> Hwnd;
    fn DeleteObject(o: Hwnd) -> i32;
    fn DeleteDC(hdc: Hwnd) -> i32;
}
#[link(name = "gdiplus")]
extern "system" {
    fn GdipCreateBitmapFromScan0(w: i32, h: i32, paso: i32, formato: i32, bits: *mut u8, img: *mut Hwnd) -> i32;
    fn GdipCreateBitmapFromStream(flujo: *mut c_void, img: *mut Hwnd) -> i32;
    fn GdipGetImageGraphicsContext(img: Hwnd, g: *mut Hwnd) -> i32;
    fn GdipGetImageWidth(img: Hwnd, w: *mut u32) -> i32;
    fn GdipGetImageHeight(img: Hwnd, h: *mut u32) -> i32;
    fn GdipDisposeImage(img: Hwnd) -> i32;
    fn GdipDeleteGraphics(g: Hwnd) -> i32;
    fn GdipSetTextRenderingHint(g: Hwnd, modo: i32) -> i32;
    fn GdipSetSmoothingMode(g: Hwnd, modo: i32) -> i32;
    fn GdipSetInterpolationMode(g: Hwnd, modo: i32) -> i32;
    fn GdipCreateFontFamilyFromName(nombre: *const u16, coleccion: Hwnd, f: *mut Hwnd) -> i32;
    fn GdipDeleteFontFamily(f: Hwnd) -> i32;
    fn GdipCreateFont(familia: Hwnd, tam: f32, estilo: i32, unidad: i32, f: *mut Hwnd) -> i32;
    fn GdipDeleteFont(f: Hwnd) -> i32;
    fn GdipCreateStringFormat(flags: i32, idioma: u16, f: *mut Hwnd) -> i32;
    fn GdipSetStringFormatAlign(f: Hwnd, a: i32) -> i32;
    fn GdipSetStringFormatTrimming(f: Hwnd, modo: i32) -> i32;
    fn GdipDeleteStringFormat(f: Hwnd) -> i32;
    fn GdipDrawString(g: Hwnd, t: *const u16, n: i32, fuente: Hwnd, caja: *const Caja, formato: Hwnd, b: Hwnd) -> i32;
    fn GdipCreateSolidFill(argb: u32, b: *mut Hwnd) -> i32;
    fn GdipDeleteBrush(b: Hwnd) -> i32;
    fn GdipFillRectangleI(g: Hwnd, b: Hwnd, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipFillEllipseI(g: Hwnd, b: Hwnd, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipFillPolygon(g: Hwnd, b: Hwnd, puntos: *const [f32; 2], n: i32, modo: i32) -> i32;
    fn GdipCreatePath(relleno: i32, p: *mut Hwnd) -> i32;
    fn GdipAddPathArcI(p: Hwnd, x: i32, y: i32, w: i32, h: i32, inicio: f32, giro: f32) -> i32;
    fn GdipClosePathFigure(p: Hwnd) -> i32;
    fn GdipFillPath(g: Hwnd, b: Hwnd, p: Hwnd) -> i32;
    fn GdipDeletePath(p: Hwnd) -> i32;
    fn GdipSetClipPath(g: Hwnd, p: Hwnd, modo: i32) -> i32;
    fn GdipResetClip(g: Hwnd) -> i32;
    fn GdipDrawImageRectI(g: Hwnd, img: Hwnd, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipDrawImageRectRectI(g: Hwnd, img: Hwnd, dx: i32, dy: i32, dw: i32, dh: i32, sx: i32, sy: i32,
        sw: i32, sh: i32, unidad: i32, atributos: Hwnd, aviso: *const c_void, dato: *mut c_void) -> i32;
}

const COLORES: [u32; 3] = [0xFFFF_FFFF, 0xFF67_E8F9, 0xFFF9_A8D4];
const TAMANOS: [i32; 3] = [75, 100, 135]; // porcentaje
const ANCHO: f32 = 340.0;
const ALTO: f32 = 104.0;
const PORTADA_LADO: i32 = 96;
// Teclas multimedia de Windows.
const TECLA_ANTERIOR: u8 = 0xB1;
const TECLA_SIGUIENTE: u8 = 0xB0;
const TECLA_PAUSA: u8 = 0xB3;
// Centros (a 100 %) de los tres botones; la altura es comun.
const BOTONES_X: [f32; 3] = [130.0, 190.0, 250.0];
const BOTONES_Y: f32 = 78.0;

// ---------------------------------------------------------------- datos compartidos con el lector

struct Portada { px: Vec<u8>, color: u32, paleta: [u32; 3] }

#[derive(Clone)]
struct Datos { hay: bool, titulo: String, artista: String, reproduciendo: bool, portada: Option<Arc<Portada>>,
    version: u32, error: bool }

static DATOS: Mutex<Datos> = Mutex::new(Datos { hay: false, titulo: String::new(), artista: String::new(),
    reproduciendo: false, portada: None, version: 0, error: false });
static ACTIVO: AtomicBool = AtomicBool::new(false);
static ARRANCADO: AtomicBool = AtomicBool::new(false);
static FORZAR: AtomicBool = AtomicBool::new(false);

fn datos() -> Datos {
    match DATOS.lock() { Ok(d) => d.clone(), Err(e) => e.into_inner().clone() }
}

fn con_datos(f: impl FnOnce(&mut Datos)) {
    match DATOS.lock() { Ok(mut d) => f(&mut *d), Err(e) => f(&mut *e.into_inner()) }
}

fn archivo_fallo() -> std::path::PathBuf { carpeta_datos().join("musica-fallo") }

/// Lo que el fondo interactivo necesita saber de lo que suena.
pub struct Escena { pub hay: bool, pub sonando: bool, pub colores: Option<[u32; 3]> }

pub fn escena() -> Escena {
    let mut e = Escena { hay: false, sonando: false, colores: None };
    con_datos(|d| {
        e.hay = d.hay && !d.error;
        e.sonando = d.reproduciendo;
        e.colores = d.portada.as_ref().map(|p| p.paleta);
    });
    e
}

// ---------------------------------------------------------------- llamadas a objetos COM

pub(crate) unsafe fn metodo(obj: *mut c_void, i: usize) -> *const c_void { *(*(obj as *const *const *const c_void)).add(i) }

/// Llama a un metodo con la forma `f(this, *mut salida) -> HRESULT`.
unsafe fn pedir<T>(obj: *mut c_void, i: usize, salida: *mut T) -> i32 {
    let f: unsafe extern "system" fn(*mut c_void, *mut T) -> i32 = transmute(metodo(obj, i));
    f(obj, salida)
}

pub(crate) unsafe fn liberar(obj: *mut c_void) {
    if obj.is_null() { return; }
    let f: unsafe extern "system" fn(*mut c_void) -> u32 = transmute(metodo(obj, 2));
    f(obj);
}

unsafe fn consultar(obj: *mut c_void, iid: &Guid) -> *mut c_void {
    let f: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 = transmute(metodo(obj, 0));
    let mut r: *mut c_void = null_mut();
    if f(obj, iid, &mut r) == 0 { r } else { null_mut() }
}

/// Espera (hasta 3 s) a una operacion asincrona de Windows y devuelve su resultado. Consume `op`.
unsafe fn esperar(op: *mut c_void) -> Result<*mut c_void, String> {
    if op.is_null() { return Err("operacion vacia".into()); }
    let info = consultar(op, &IID_ASINCRONO);
    if info.is_null() { liberar(op); return Err("la operacion no es asincrona".into()); }
    let mut estado = 0i32;
    for _ in 0..300 {
        pedir(info, ASINC_ESTADO, &mut estado);
        if estado != 0 { break; }
        thread::sleep(Duration::from_millis(10));
    }
    liberar(info);
    let mut resultado: *mut c_void = null_mut();
    let hr = if estado == 1 { pedir(op, ASINC_RESULTADO, &mut resultado) } else { -1 };
    liberar(op);
    if hr != 0 { return Err(format!("la operacion no termino (estado {estado}, codigo {hr:#x})")); }
    Ok(resultado)
}

unsafe fn cadena(obj: *mut c_void, i: usize) -> String {
    let mut hs: *mut c_void = null_mut();
    if pedir(obj, i, &mut hs) != 0 || hs.is_null() { return String::new(); }
    let mut n = 0u32;
    let p = WindowsGetStringRawBuffer(hs, &mut n);
    let s = if p.is_null() { String::new() } else { String::from_utf16_lossy(std::slice::from_raw_parts(p, n as usize)) };
    WindowsDeleteString(hs);
    s
}

// ---------------------------------------------------------------- lector (hilo aparte)

/// Arranca el hilo que lee el reproductor, una sola vez.
fn iniciar_lector() {
    if ARRANCADO.load(Ordering::Relaxed) { return; }
    if archivo_fallo().exists() {
        if !datos().error {
            registrar("musica: desactivada porque la lectura anterior cerro la app (Widgets > Restablecer la reactiva)");
            con_datos(|d| d.error = true);
        }
        return;
    }
    con_datos(|d| d.error = false);
    ARRANCADO.store(true, Ordering::Relaxed);
    thread::spawn(lector);
}

fn lector() {
    let mut gestor: *mut c_void = null_mut();
    let mut ultima = (String::new(), String::new(), 0u32); // titulo, artista, intentos de portada
    let mut ultimo_error = String::new();
    unsafe { RoInitialize(1); } // multihilo
    loop {
        if ACTIVO.load(Ordering::Relaxed) {
            let marca = archivo_fallo();
            let _ = std::fs::write(&marca, b"1");
            let resultado = unsafe { leer(&mut gestor, &mut ultima) };
            let _ = std::fs::remove_file(&marca);
            match resultado {
                Ok(()) => ultimo_error.clear(),
                Err(e) => {
                    // Cada fallo distinto se anota una sola vez.
                    if e != ultimo_error { registrar(&format!("musica: {e}")); ultimo_error = e; }
                    unsafe { liberar(gestor); }
                    gestor = null_mut();
                    con_datos(|d| { d.hay = false; d.portada = None; });
                }
            }
        }
        for _ in 0..10 {
            thread::sleep(Duration::from_millis(100));
            if FORZAR.swap(false, Ordering::Relaxed) { thread::sleep(Duration::from_millis(400)); break; }
        }
    }
}

unsafe fn leer(gestor: &mut *mut c_void, ultima: &mut (String, String, u32)) -> Result<(), String> {
    if gestor.is_null() {
        let nombre = wide("Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager");
        let mut hs: *mut c_void = null_mut();
        if WindowsCreateString(nombre.as_ptr(), (nombre.len() - 1) as u32, &mut hs) != 0 { return Err("no se pudo crear el nombre".into()); }
        let mut fabrica: *mut c_void = null_mut();
        let hr = RoGetActivationFactory(hs, &IID_FABRICA, &mut fabrica);
        WindowsDeleteString(hs);
        if hr != 0 { return Err(format!("no hay acceso a los controles multimedia (codigo {hr:#x})")); }
        let mut op: *mut c_void = null_mut();
        let hr = pedir(fabrica, FABRICA_PEDIR, &mut op);
        liberar(fabrica);
        if hr != 0 { return Err(format!("RequestAsync fallo (codigo {hr:#x})")); }
        *gestor = esperar(op)?;
        if gestor.is_null() { return Err("Windows no entrego el administrador de sesiones".into()); }
    }

    let mut sesion: *mut c_void = null_mut();
    let hr = pedir(*gestor, GESTOR_SESION_ACTUAL, &mut sesion);
    if hr != 0 { return Err(format!("GetCurrentSession fallo (codigo {hr:#x})")); }
    if sesion.is_null() { // no hay nada abierto
        con_datos(|d| { d.hay = false; d.reproduciendo = false; d.portada = None; d.titulo.clear(); d.artista.clear(); });
        *ultima = (String::new(), String::new(), 0);
        return Ok(());
    }

    let mut op: *mut c_void = null_mut();
    let hr = pedir(sesion, SESION_PROPIEDADES, &mut op);
    if hr != 0 { liberar(sesion); return Err(format!("TryGetMediaPropertiesAsync fallo (codigo {hr:#x})")); }
    let props = match esperar(op) { Ok(p) if !p.is_null() => p, Ok(_) => { liberar(sesion); return Err("sin propiedades".into()); }
        Err(e) => { liberar(sesion); return Err(e); } };

    let titulo = cadena(props, PROP_TITULO);
    let mut artista = cadena(props, PROP_ARTISTA);
    if artista.is_empty() { artista = cadena(props, PROP_ARTISTA_ALBUM); }

    let mut reproduciendo = false;
    let mut info: *mut c_void = null_mut();
    if pedir(sesion, SESION_REPRODUCCION, &mut info) == 0 && !info.is_null() {
        let mut estado = 0i32;
        pedir(info, REPRODUCCION_ESTADO, &mut estado);
        reproduciendo = estado == 4;
        liberar(info);
    }

    // Si cambio la cancion se descarta la portada anterior y se vuelve a pedir (hasta 8 intentos:
    // algunos reproductores la entregan unos segundos despues).
    if ultima.0 != titulo || ultima.1 != artista {
        *ultima = (titulo.clone(), artista.clone(), 0);
        con_datos(|d| { d.portada = None; d.version = d.version.wrapping_add(1); });
    }
    if datos().portada.is_none() && ultima.2 < 8 {
        ultima.2 += 1;
        match cargar_portada(props) {
            Ok(Some(p)) => con_datos(|d| { d.portada = Some(Arc::new(p)); d.version = d.version.wrapping_add(1); }),
            Ok(None) => {}
            Err(e) => registrar(&format!("musica: portada: {e}")),
        }
    }
    liberar(props);
    liberar(sesion);

    let hay = !(titulo.is_empty() && artista.is_empty());
    con_datos(|d| { d.hay = hay; d.titulo = titulo; d.artista = artista; d.reproduciendo = reproduciendo; });
    Ok(())
}

unsafe fn cargar_portada(props: *mut c_void) -> Result<Option<Portada>, String> {
    let mut referencia: *mut c_void = null_mut();
    pedir(props, PROP_PORTADA, &mut referencia);
    if referencia.is_null() { return Ok(None); }
    let mut op: *mut c_void = null_mut();
    let hr = pedir(referencia, REFERENCIA_ABRIR, &mut op);
    liberar(referencia);
    if hr != 0 { return Err(format!("OpenReadAsync fallo (codigo {hr:#x})")); }
    let flujo = esperar(op)?;
    if flujo.is_null() { return Ok(None); }
    let acceso = consultar(flujo, &IID_FLUJO);
    liberar(flujo);
    if acceso.is_null() { return Err("el flujo de la portada no es IRandomAccessStream".into()); }
    let mut istream: *mut c_void = null_mut();
    let hr = CreateStreamOverRandomAccessStream(acceso, &IID_ISTREAM, &mut istream);
    liberar(acceso);
    if hr != 0 || istream.is_null() { return Err(format!("no se pudo leer el flujo (codigo {hr:#x})")); }
    let mut img = null_mut();
    let gdi = GdipCreateBitmapFromStream(istream, &mut img);
    let portada = if gdi == 0 && !img.is_null() { reducir(img) } else { None };
    if !img.is_null() { GdipDisposeImage(img); }
    liberar(istream);
    if portada.is_none() { return Err("GDI+ no entendio la imagen".into()); }
    Ok(portada)
}

/// Recorta la imagen al cuadrado central y la deja de 96 x 96 con transparencia premultiplicada.
unsafe fn reducir(img: Hwnd) -> Option<Portada> {
    let (mut w, mut h) = (0u32, 0u32);
    GdipGetImageWidth(img, &mut w);
    GdipGetImageHeight(img, &mut h);
    if w == 0 || h == 0 { return None; }
    let lado = w.min(h) as i32;
    let (sx, sy) = ((w as i32 - lado) / 2, (h as i32 - lado) / 2);
    let mut px = vec![0u8; (PORTADA_LADO * PORTADA_LADO * 4) as usize];
    let (mut destino, mut g) = (null_mut(), null_mut());
    if GdipCreateBitmapFromScan0(PORTADA_LADO, PORTADA_LADO, PORTADA_LADO * 4, 0x000E_200B, px.as_mut_ptr(), &mut destino) != 0 {
        return None;
    }
    GdipGetImageGraphicsContext(destino, &mut g);
    GdipSetInterpolationMode(g, 7);
    let ok = GdipDrawImageRectRectI(g, img, 0, 0, PORTADA_LADO, PORTADA_LADO, sx, sy, lado, lado, 2,
        null_mut(), null(), null_mut());
    GdipDeleteGraphics(g);
    GdipDisposeImage(destino);
    if ok != 0 { return None; }
    let color = dominante(&px);
    let paleta = motor_aura::paleta(&px, color);
    Some(Portada { px, color, paleta })
}

/// Color mas llamativo de la imagen (BGRA): pesa mas lo saturado y deja fuera negros y blancos.
fn dominante(px: &[u8]) -> u32 {
    let (mut r, mut g, mut b, mut peso) = (0f32, 0f32, 0f32, 0f32);
    for c in px.chunks_exact(4) {
        let (bb, gg, rr) = (f32::from(c[0]), f32::from(c[1]), f32::from(c[2]));
        let (mx, mn) = (rr.max(gg).max(bb), rr.min(gg).min(bb));
        if mx < 40.0 || mn > 225.0 { continue; }
        let w = (mx - mn) + 10.0;
        r += rr * w; g += gg * w; b += bb * w; peso += w;
    }
    if peso == 0.0 { return 0xFFFF_FFFF; }
    let (mut r, mut g, mut b) = (r / peso, g / peso, b / peso);
    // Que nunca quede apagado sobre el fondo oscuro de la tarjeta.
    let mx = r.max(g).max(b);
    if mx < 200.0 { let k = 200.0 / mx; r *= k; g *= k; b *= k; }
    0xFF00_0000 | (r.min(255.0) as u32) << 16 | (g.min(255.0) as u32) << 8 | b.min(255.0) as u32
}

// ---------------------------------------------------------------- ventana

thread_local! {
    static VENTANA: Cell<usize> = const { Cell::new(0) };
    static FIRMA: RefCell<String> = const { RefCell::new(String::new()) };
    static MOVIDO: Cell<Option<(i32, i32)>> = const { Cell::new(None) };
    static EDITANDO: Cell<bool> = const { Cell::new(false) };
    static ESCALA: Cell<f32> = const { Cell::new(1.0) };
    /// Con que se pinto la ultima vez, para redibujar las barras sin esperar al siguiente latido.
    static PARAMS: RefCell<Option<Parametros>> = const { RefCell::new(None) };
    static NIVEL: Cell<f32> = const { Cell::new(0.0) };
    static TECHO: Cell<f32> = const { Cell::new(0.12) };
    static ULTIMO_T: Cell<f32> = const { Cell::new(0.0) };
}

#[derive(Clone)]
struct Parametros { ancho: i32, alto: i32, escala: f32, datos: Datos, titulo: String, artista: String,
    acento: u32, editando: bool, barras: bool }

/// Altura (0 a 1) de las cinco barras: siguen lo que suena y, sin medidor, se simulan.
fn alturas_barras(sonando: bool) -> [f32; 5] {
    let t = audio::reloj();
    let dt = (t - ULTIMO_T.replace(t)).clamp(0.0, 0.2);
    let meta = if !sonando { 0.0 } else if let Some(p) = audio::pico() {
        // El techo se adapta al volumen: igual de animadas a volumen bajo o alto.
        let techo = (TECHO.get() * (1.0 - dt * 0.08)).max(p).max(0.12);
        TECHO.set(techo);
        (p / techo).clamp(0.0, 1.0).powf(1.3)
    } else {
        0.5 + 0.3 * (t * 4.0).sin()
    };
    let n = NIVEL.get();
    let nuevo = n + (meta - n) * (dt * if meta > n { 16.0 } else { 4.0 }).min(1.0);
    NIVEL.set(nuevo);
    std::array::from_fn(|i| {
        let onda = 0.55 + 0.45 * (t * (5.0 + 1.7 * i as f32) + i as f32 * 1.9).sin();
        0.12 + 0.88 * (nuevo * onda).min(1.0)
    })
}

/// Redibuja las barras (llega del temporizador de la ventana).
fn animar(h: Hwnd) {
    let Some(p) = PARAMS.with_borrow(|p| p.clone()) else { return };
    if !p.barras { return; }
    let barras = Some(alturas_barras(p.datos.hay && p.datos.reproduciendo));
    unsafe { pintar(h, p.ancho, p.alto, p.escala, &p.datos, &p.titulo, &p.artista, p.acento, p.editando, barras); }
}

pub fn movido() -> Option<(i32, i32)> { MOVIDO.take() }

fn tecla(codigo: u8) {
    unsafe {
        keybd_event(codigo, 0, 0, 0);
        keybd_event(codigo, 0, 2, 0); // soltar
    }
    if codigo == TECLA_PAUSA { con_datos(|d| if d.hay { d.reproduciendo = !d.reproduciendo }); }
    FORZAR.store(true, Ordering::Relaxed);
}

/// Un clic en la ventana: ve si cayo sobre alguno de los tres botones.
fn pulsar(x: i32, y: i32) {
    let s = ESCALA.get().max(0.1);
    let (lx, ly) = (x as f32 / s, y as f32 / s);
    if (ly - BOTONES_Y).abs() > 20.0 { return; }
    for (cx, codigo) in BOTONES_X.into_iter().zip([TECLA_ANTERIOR, TECLA_PAUSA, TECLA_SIGUIENTE]) {
        if (lx - cx).abs() <= 26.0 { return tecla(codigo); }
    }
}

unsafe extern "system" fn procedimiento(h: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        // En modo edicion toda la superficie sirve para arrastrar (HTCAPTION).
        0x0084 if EDITANDO.get() => return 2,
        // Hacer clic nunca le quita el foco a la app que estas usando.
        0x0021 => return 3,
        // Fuera de edicion nunca sube por encima de otras ventanas.
        0x0046 if !EDITANDO.get() => {
            let p = &mut *(l as *mut PosVentana);
            if p.flags & 0x0004 == 0 { p.despues = 1 as Hwnd; } // HWND_BOTTOM
        }
        0x0113 if w == 7 => { animar(h); return 0; } // temporizador de las barras
        0x0232 => { // termino de arrastrar
            let mut r = crate::Rect::default();
            GetWindowRect(h, &mut r);
            MOVIDO.set(Some((r.left, r.top)));
        }
        0x0202 if !EDITANDO.get() => { // clic soltado
            pulsar((l & 0xFFFF) as i16 as i32, ((l >> 16) & 0xFFFF) as i16 as i32);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(h, msg, w, l)
}

unsafe fn crear(x: i32, y: i32, ancho: i32, alto: i32) -> Hwnd {
    let instancia = GetModuleHandleW(null());
    let clase = wide("LiveEngineMusica");
    let c = Clase { style: 0, proc_: procedimiento, cls_extra: 0, wnd_extra: 0, instance: instancia,
        icon: null_mut(), cursor: LoadCursorW(null_mut(), 32512), brush: null_mut(), menu: null(),
        name: clase.as_ptr() };
    RegisterClassW(&c); // si ya existe, no pasa nada
    // Propiedad del escritorio (Progman): asi "Mostrar escritorio" no la esconde.
    let escritorio = crate::FindWindowW(wide("Progman").as_ptr(), null());
    // LAYERED | TOOLWINDOW | NOACTIVATE. Sin TRANSPARENT: esta si recibe clics.
    CreateWindowExW(0x0808_0080, clase.as_ptr(), wide("Musica").as_ptr(), 0x8000_0000,
        x, y, ancho, alto, escritorio, 0, instancia, null())
}

unsafe fn redondo(x: i32, y: i32, w: i32, h: i32, r: i32) -> Hwnd {
    let d = r * 2;
    let mut p = null_mut();
    GdipCreatePath(0, &mut p);
    GdipAddPathArcI(p, x, y, d, d, 180.0, 90.0);
    GdipAddPathArcI(p, x + w - d - 1, y, d, d, 270.0, 90.0);
    GdipAddPathArcI(p, x + w - d - 1, y + h - d - 1, d, d, 0.0, 90.0);
    GdipAddPathArcI(p, x, y + h - d - 1, d, d, 90.0, 90.0);
    GdipClosePathFigure(p);
    p
}

unsafe fn pintar(h: Hwnd, ancho: i32, alto: i32, escala: f32, d: &Datos, titulo: &str, artista: &str,
    acento: u32, editando: bool, barras: Option<[f32; 5]>) {
    let pantalla = GetDC(null_mut());
    let dc = CreateCompatibleDC(pantalla);
    let info = Cabecera { size: 40, width: ancho, height: -alto, planes: 1, bits: 32, compression: 0,
        image: 0, xppm: 0, yppm: 0, used: 0, important: 0, colores: [0] };
    let mut bits = null_mut();
    let dib = CreateDIBSection(pantalla, &info, 0, &mut bits, null_mut(), 0);
    if dib.is_null() { DeleteDC(dc); ReleaseDC(null_mut(), pantalla); return; }
    let anterior = SelectObject(dc, dib);

    let (mut img, mut g) = (null_mut(), null_mut());
    GdipCreateBitmapFromScan0(ancho, alto, ancho * 4, 0x000E_200B, bits, &mut img);
    GdipGetImageGraphicsContext(img, &mut g);
    GdipSetTextRenderingHint(g, 4);
    GdipSetSmoothingMode(g, 4);
    GdipSetInterpolationMode(g, 7);

    let en = |v: f32| (v * escala).round() as i32;
    let relleno = |argb: u32| { let mut b = null_mut(); GdipCreateSolidFill(argb, &mut b); b };
    let con_alfa = |alfa: u32| (acento & 0x00FF_FFFF) | (alfa << 24);

    // Tarjeta.
    let tarjeta = redondo(0, 0, ancho, alto, en(18.0));
    let fondo = relleno(0xB010_121A);
    GdipFillPath(g, fondo, tarjeta);
    GdipDeleteBrush(fondo);
    GdipDeletePath(tarjeta);
    if editando {
        let borde = relleno(0xFF22_D3EE);
        for (x, y, w, hh) in [(0, 0, ancho, 2), (0, alto - 2, ancho, 2), (0, 0, 2, alto), (ancho - 2, 0, 2, alto)] {
            GdipFillRectangleI(g, borde, x, y, w, hh);
        }
        GdipDeleteBrush(borde);
    }

    // Portada, o un recuadro con una nota si no hay.
    let (cx, cy, lado) = (en(14.0), en(13.0), en(78.0));
    let marco = redondo(cx, cy, lado, lado, en(12.0));
    let mut hay_portada = false;
    if let (true, Some(p)) = (d.hay, &d.portada) {
        let mut imagen = null_mut();
        if GdipCreateBitmapFromScan0(PORTADA_LADO, PORTADA_LADO, PORTADA_LADO * 4, 0x000E_200B,
            p.px.as_ptr() as *mut u8, &mut imagen) == 0 {
            GdipSetClipPath(g, marco, 0);
            GdipDrawImageRectI(g, imagen, cx, cy, lado, lado);
            GdipResetClip(g);
            GdipDisposeImage(imagen);
            hay_portada = true;
        }
    }
    if !hay_portada {
        let tinte = relleno(con_alfa(0x38));
        GdipFillPath(g, tinte, marco);
        GdipDeleteBrush(tinte);
    }
    GdipDeletePath(marco);

    // Textos.
    let familia = |nombre: &str| {
        let mut f = null_mut();
        if GdipCreateFontFamilyFromName(wide(nombre).as_ptr(), null_mut(), &mut f) != 0 {
            GdipCreateFontFamilyFromName(wide("Segoe UI").as_ptr(), null_mut(), &mut f);
        }
        f
    };
    let (texto_fam, simbolo_fam) = (familia("Segoe UI"), familia("Segoe UI Symbol"));
    let (mut izquierda, mut centro) = (null_mut(), null_mut());
    GdipCreateStringFormat(0x1000, 0, &mut izquierda); // una sola linea
    GdipSetStringFormatTrimming(izquierda, 3); // puntos suspensivos
    GdipCreateStringFormat(0x1000, 0, &mut centro);
    GdipSetStringFormatAlign(centro, 1);
    let texto = |fam: Hwnd, s: &str, x: f32, y: f32, w: f32, hh: f32, tam: f32, estilo: i32, argb: u32, formato: Hwnd| {
        let mut letra = null_mut();
        GdipCreateFont(fam, tam * escala, estilo, 2, &mut letra);
        let b = relleno(argb);
        let t = wide(s);
        let caja = Caja { x: x * escala, y: y * escala, w: w * escala, h: hh * escala };
        GdipDrawString(g, t.as_ptr(), -1, letra, &caja, formato, b);
        GdipDeleteBrush(b);
        GdipDeleteFont(letra);
    };
    if !hay_portada {
        texto(simbolo_fam, "\u{266A}", 14.0, 30.0, 78.0, 44.0, 32.0, 0, con_alfa(0xFF), centro);
    }
    texto(texto_fam, titulo, 106.0, 12.0, 222.0, 24.0, 17.0, 1, 0xFFFF_FFFF, izquierda);
    texto(texto_fam, artista, 106.0, 36.0, 222.0, 20.0, 13.0, 0, con_alfa(0xD0), izquierda);

    // Botones: anterior, reproducir o pausar, siguiente.
    let (marca, circulo) = (relleno(con_alfa(0xFF)), relleno(con_alfa(0x38)));
    let cyb = BOTONES_Y;
    let triangulo = |a: [(f32, f32); 3]| {
        let p = a.map(|(x, y)| [x * escala, y * escala]);
        GdipFillPolygon(g, marca, p.as_ptr(), 3, 0);
    };
    let barra = |x: f32, y: f32, w: f32, hh: f32| {
        GdipFillRectangleI(g, marca, en(x), en(y), en(w).max(1), en(hh));
    };
    let [ax, px_, sx] = BOTONES_X;
    triangulo([(ax + 9.0, cyb - 8.0), (ax + 9.0, cyb + 8.0), (ax - 5.0, cyb)]);
    barra(ax - 11.0, cyb - 8.0, 3.0, 16.0);
    triangulo([(sx - 9.0, cyb - 8.0), (sx - 9.0, cyb + 8.0), (sx + 5.0, cyb)]);
    barra(sx + 8.0, cyb - 8.0, 3.0, 16.0);
    GdipFillEllipseI(g, circulo, en(px_ - 19.0), en(cyb - 19.0), en(38.0), en(38.0));
    if d.hay && d.reproduciendo {
        barra(px_ - 6.0, cyb - 8.0, 4.5, 16.0);
        barra(px_ + 1.5, cyb - 8.0, 4.5, 16.0);
    } else {
        triangulo([(px_ - 5.0, cyb - 9.0), (px_ - 5.0, cyb + 9.0), (px_ + 9.0, cyb)]);
    }
    GdipDeleteBrush(marca);
    GdipDeleteBrush(circulo);

    // Barras animadas, a la derecha de los botones.
    if let Some(alturas) = barras {
        let tinta = relleno(con_alfa(0xE0));
        for (i, a) in alturas.into_iter().enumerate() {
            let alto_barra = 4.0 + 28.0 * a;
            GdipFillRectangleI(g, tinta, en(277.0 + i as f32 * 10.0), en(95.0 - alto_barra), en(6.0).max(1),
                en(alto_barra).max(1));
        }
        GdipDeleteBrush(tinta);
    }

    GdipDeleteStringFormat(izquierda);
    GdipDeleteStringFormat(centro);
    GdipDeleteFontFamily(texto_fam);
    GdipDeleteFontFamily(simbolo_fam);
    GdipDeleteGraphics(g);
    GdipDisposeImage(img);

    let mezcla = Mezcla { op: 0, flags: 0, alfa: 255, formato: 1 };
    // Posicion nula: la ventana se queda donde esta.
    UpdateLayeredWindow(h, pantalla, null(), &[ancho, alto], dc, &[0, 0], 0, &mezcla, 2);
    SelectObject(dc, anterior);
    DeleteObject(dib);
    DeleteDC(dc);
    ReleaseDC(null_mut(), pantalla);
}

/// Crea, redibuja o quita el widget segun la configuracion. Solo redibuja si algo cambio.
pub fn actualizar(cfg: &Config, editando: bool) {
    // El lector tambien hace falta para el aura, aunque el widget este oculto.
    let lector = cfg.m_activo || cfg.aura;
    if lector { iniciar_lector(); }
    ACTIVO.store(lector, Ordering::Relaxed);
    audio::pedir(audio::BARRAS, cfg.m_activo && cfg.m_barras);
    if !cfg.m_activo { return quitar_ventana(); }
    EDITANDO.set(editando);

    let d = datos();
    let acento = match cfg.m_color.min(3) {
        3 => d.portada.as_ref().map_or(COLORES[0], |p| p.color),
        i => COLORES[i],
    };
    let (titulo, artista) = if d.error {
        (t("Musica no disponible").to_string(), t("Pulsa Restablecer en Widgets para reintentar").to_string())
    } else if !d.hay {
        (t("Nada en reproduccion").to_string(), String::new())
    } else {
        (d.titulo.clone(), d.artista.clone())
    };

    unsafe {
        let escala = GetDpiForSystem() as f32 / 96.0 * TAMANOS[cfg.m_tamano.min(2)] as f32 / 100.0;
        ESCALA.set(escala);
        let (ancho, alto) = ((ANCHO * escala).round() as i32, (ALTO * escala).round() as i32);

        // Si el Explorador se reinicio, la ventana ya no existe.
        let mut ventana = VENTANA.get() as Hwnd;
        let nueva = ventana.is_null() || IsWindow(ventana) == 0;
        if nueva {
            let (px, py) = cfg.m_pos.unwrap_or_else(|| (GetSystemMetrics(0) - ancho - 40, GetSystemMetrics(1) / 8));
            // Que no quede fuera de las pantallas conectadas.
            let (vx, vy) = (GetSystemMetrics(76), GetSystemMetrics(77));
            let px = px.min(vx + GetSystemMetrics(78) - 40).max(vx - ancho + 40);
            let py = py.min(vy + GetSystemMetrics(79) - 40).max(vy);
            ventana = crear(px, py, ancho, alto);
            if ventana.is_null() { return; }
            VENTANA.set(ventana as usize);
        }

        let firma = format!("{titulo}|{artista}|{}|{}|{}|{acento:x}|{editando}|{ancho}|{alto}|{}", d.hay && d.reproduciendo,
            d.version, d.portada.is_some(), cfg.m_barras);
        if !nueva && FIRMA.with_borrow(|f| *f == firma) { return; }
        let barras = cfg.m_barras.then(|| alturas_barras(d.hay && d.reproduciendo));
        pintar(ventana, ancho, alto, escala, &d, &titulo, &artista, acento, editando, barras);
        PARAMS.set(Some(Parametros { ancho, alto, escala, datos: d.clone(), titulo: titulo.clone(),
            artista: artista.clone(), acento, editando, barras: cfg.m_barras }));
        // Las barras se mueven con su propio temporizador; el widget solo se redibuja por lo demas cuando cambia.
        if cfg.m_barras { SetTimer(ventana, 7, 80, null()); } else { KillTimer(ventana, 7); }
        ShowWindow(ventana, 8); // mostrar sin activar
        // Encima de todo mientras se edita; al fondo el resto del tiempo (sin mover ni redimensionar).
        if editando { SetWindowPos(ventana, -1, 0, 0, 0, 0, 0x0013); }
        else {
            SetWindowPos(ventana, -2, 0, 0, 0, 0, 0x0013);
            SetWindowPos(ventana, 1, 0, 0, 0, 0, 0x0013);
        }
        FIRMA.set(firma);
    }
}

/// Destruye la ventana (al ocultar el widget, salir o restablecer la posicion). El lector se queda en pausa.
pub fn cerrar() {
    ACTIVO.store(false, Ordering::Relaxed);
    quitar_ventana();
}

/// Destruye solo la ventana: el lector sigue si el aura lo necesita.
fn quitar_ventana() {
    PARAMS.set(None);
    let v = VENTANA.replace(0);
    if v != 0 { unsafe { DestroyWindow(v as Hwnd); } }
}

/// Vuelve a permitir la lectura si una anterior cerro la app.
pub fn reactivar() {
    let _ = std::fs::remove_file(archivo_fallo());
    con_datos(|d| d.error = false);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn color_dominante() {
        // Una imagen casi toda roja (BGRA) con algo de negro y blanco: sale rojo.
        let mut px = Vec::new();
        for i in 0..400 {
            px.extend_from_slice(match i % 10 { 0 => &[0u8, 0, 0, 255], 1 => &[255, 255, 255, 255], _ => &[20, 30, 200, 255] });
        }
        let c = dominante(&px);
        let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
        assert!(r > 180 && g < 90 && b < 90, "{r} {g} {b}");
        // Solo negro: color neutro.
        assert_eq!(dominante(&[0, 0, 0, 255, 0, 0, 0, 255]), 0xFFFF_FFFF);
    }
}
