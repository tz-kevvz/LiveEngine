//! Interfaz Win32 sin librerias externas: barra lateral, paneles tipo vidrio, galeria y configuracion.
use crate::{audio, aura, carpeta_datos, diseno, idioma::{self, t}, musica, registrar, version, widgets, config::{url_moewalls, Config}, sistema, wide, Fondo, Hwnd, Rect};
use std::{cell::{Cell, RefCell}, collections::HashMap, ffi::c_void, fs, mem, path::{Path, PathBuf},
    ptr::{null, null_mut}};

type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
struct WndClass {
    style: u32, proc_: WndProc, cls_extra: i32, wnd_extra: i32, instance: Hwnd,
    icon: Hwnd, cursor: Hwnd, brush: Hwnd, menu: *const u16, name: *const u16,
}
#[repr(C)]
pub(crate) struct Msg { hwnd: Hwnd, message: u32, wparam: usize, lparam: isize, time: u32, x: i32, y: i32, private: u32 }
#[repr(C)]
struct OpenFileName {
    size: u32, owner: Hwnd, instance: Hwnd, filter: *const u16, custom_filter: *mut u16,
    max_custom_filter: u32, filter_index: u32, file: *mut u16, max_file: u32,
    file_title: *mut u16, max_file_title: u32, initial_dir: *const u16, title: *const u16,
    flags: u32, file_offset: u16, file_extension: u16, def_ext: *const u16, cust_data: isize,
    hook: *const c_void, template: *const u16, reserved: *mut c_void, reserved2: u32, flags_ex: u32,
}
#[repr(C)]
struct Paint { hdc: Hwnd, erase: i32, rect: Rect, restore: i32, update: i32, reserved: [u8; 32] }
#[repr(C)]
struct GdiInput { version: u32, debug: *const c_void, no_thread: i32, no_codecs: i32 }

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32,
        w: i32, h: i32, parent: Hwnd, menu: usize, instance: Hwnd, param: *const c_void) -> Hwnd;
    fn DefWindowProcW(h: Hwnd, msg: u32, w: usize, l: isize) -> isize;
    fn GetMessageW(m: *mut Msg, h: Hwnd, min: u32, max: u32) -> i32;
    fn IsDialogMessageW(h: Hwnd, m: *mut Msg) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(h: Hwnd, msg: u32, w: usize, l: isize) -> i32;
    fn SendMessageW(h: Hwnd, msg: u32, w: usize, l: isize) -> isize;
    fn SetTimer(h: Hwnd, id: usize, ms: u32, f: *const c_void) -> usize;
    fn LoadCursorW(instance: Hwnd, name: usize) -> Hwnd;
    fn MessageBoxW(h: Hwnd, text: *const u16, title: *const u16, kind: u32) -> i32;
    fn GetDpiForSystem() -> u32;
    fn GetClientRect(h: Hwnd, r: *mut Rect) -> i32;
    fn InvalidateRect(h: Hwnd, r: *const Rect, erase: i32) -> i32;
    fn MoveWindow(h: Hwnd, x: i32, y: i32, w: i32, hh: i32, repaint: i32) -> i32;
    fn ShowWindow(h: Hwnd, cmd: i32) -> i32;
    fn SetFocus(h: Hwnd) -> Hwnd;
    fn BeginPaint(h: Hwnd, p: *mut Paint) -> Hwnd;
    fn EndPaint(h: Hwnd, p: *const Paint) -> i32;
    fn DrawTextW(hdc: Hwnd, text: *const u16, len: i32, r: *mut Rect, format: u32) -> i32;
    fn GetWindowTextW(h: Hwnd, buf: *mut u16, max: i32) -> i32;
    fn SetWindowTextW(h: Hwnd, text: *const u16) -> i32;
}
#[link(name = "kernel32")]
extern "system" { fn GetModuleHandleW(name: *const u16) -> Hwnd; }
#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> Hwnd;
    fn DeleteObject(o: Hwnd) -> i32;
    fn SelectObject(hdc: Hwnd, o: Hwnd) -> Hwnd;
    fn CreateCompatibleDC(hdc: Hwnd) -> Hwnd;
    fn CreateCompatibleBitmap(hdc: Hwnd, w: i32, h: i32) -> Hwnd;
    fn DeleteDC(hdc: Hwnd) -> i32;
    fn BitBlt(d: Hwnd, x: i32, y: i32, w: i32, h: i32, s: Hwnd, sx: i32, sy: i32, rop: u32) -> i32;
    fn SetBkMode(hdc: Hwnd, mode: i32) -> i32;
    fn SetBkColor(hdc: Hwnd, color: u32) -> u32;
    fn SetTextColor(hdc: Hwnd, color: u32) -> u32;
    fn CreateFontW(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, under: u32,
        strike: u32, charset: u32, out: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> Hwnd;
}
#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const GdiInput, output: *mut c_void) -> i32;
    fn GdipCreateFromHDC(hdc: Hwnd, g: *mut Hwnd) -> i32;
    fn GdipDeleteGraphics(g: Hwnd) -> i32;
    fn GdipLoadImageFromFile(path: *const u16, img: *mut Hwnd) -> i32;
    fn GdipDrawImageRectI(g: Hwnd, img: Hwnd, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipSetSmoothingMode(g: Hwnd, modo: i32) -> i32;
    fn GdipCreatePath(relleno: i32, p: *mut Hwnd) -> i32;
    fn GdipAddPathArcI(p: Hwnd, x: i32, y: i32, w: i32, h: i32, inicio: f32, giro: f32) -> i32;
    fn GdipClosePathFigure(p: Hwnd) -> i32;
    fn GdipDeletePath(p: Hwnd) -> i32;
    fn GdipCreateSolidFill(argb: u32, b: *mut Hwnd) -> i32;
    fn GdipDeleteBrush(b: Hwnd) -> i32;
    fn GdipFillPath(g: Hwnd, b: Hwnd, p: Hwnd) -> i32;
    fn GdipCreatePen1(argb: u32, ancho: f32, unidad: i32, pluma: *mut Hwnd) -> i32;
    fn GdipDeletePen(pluma: Hwnd) -> i32;
    fn GdipDrawPath(g: Hwnd, pluma: Hwnd, p: Hwnd) -> i32;
    fn GdipSetClipPath(g: Hwnd, p: Hwnd, modo: i32) -> i32;
}
#[repr(C)]
struct SeguirRaton { size: u32, flags: u32, hwnd: Hwnd, tiempo: u32 }
#[link(name = "user32")]
extern "system" { fn TrackMouseEvent(e: *mut SeguirRaton) -> i32; }
#[link(name = "gdi32")]
extern "system" {
    fn SaveDC(hdc: Hwnd) -> i32;
    fn RestoreDC(hdc: Hwnd, guardado: i32) -> i32;
    fn IntersectClipRect(hdc: Hwnd, l: i32, t: i32, r: i32, b: i32) -> i32;
}
#[link(name = "comdlg32")]
extern "system" { fn GetOpenFileNameW(o: *mut OpenFileName) -> i32; }
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(h: Hwnd, op: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> Hwnd;
    fn DragAcceptFiles(h: Hwnd, aceptar: i32);
    fn DragQueryFileW(drop: Hwnd, i: u32, buf: *mut u16, max: u32) -> u32;
    fn DragFinish(drop: Hwnd);
}
#[link(name = "user32")]
extern "system" {
    fn CreatePopupMenu() -> Hwnd;
    fn AppendMenuW(menu: Hwnd, flags: u32, id: usize, texto: *const u16) -> i32;
    fn TrackPopupMenu(menu: Hwnd, flags: u32, x: i32, y: i32, r: i32, h: Hwnd, rect: *const Rect) -> i32;
    fn DestroyMenu(menu: Hwnd) -> i32;
    fn GetCursorPos(p: *mut [i32; 2]) -> i32;
}
#[repr(C)]
struct IconoBandeja {
    size: u32, hwnd: Hwnd, id: u32, flags: u32, mensaje: u32, icono: Hwnd, tip: [u16; 128],
    estado: u32, mascara: u32, info: [u16; 256], version: u32, titulo: [u16; 64],
    info_flags: u32, guid: [u32; 4], icono_globo: Hwnd,
}
#[link(name = "shell32")]
extern "system" { fn Shell_NotifyIconW(accion: u32, datos: *const IconoBandeja) -> i32; }
#[link(name = "user32")]
extern "system" {
    fn LoadIconW(instance: Hwnd, name: usize) -> Hwnd;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    fn SetForegroundWindow(h: Hwnd) -> i32;
    fn IsIconic(h: Hwnd) -> i32;
    fn DestroyWindow(h: Hwnd) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(attr: *const c_void, owner: i32, name: *const u16) -> Hwnd;
    fn GetLastError() -> u32;
}
#[link(name = "dwmapi")]
extern "system" { fn DwmSetWindowAttribute(h: Hwnd, attr: u32, value: *const c_void, size: u32) -> i32; }

// Colores de texto en formato GDI (0x00BBGGRR).
const TEXTO: u32 = 0x00FF_F6F4;
const TENUE: u32 = 0x00D0_B4AC;
// Vidrio en formato GDI+ (0xAARRGGBB).
const VIDRIO: u32 = 0x14FF_FFFF;
const VIDRIO_ENCIMA: u32 = 0x2CFF_FFFF;
const BORDE: u32 = 0x2EFF_FFFF;

/// Colores de cada tema. `campo_gdi` y `campo` son el mismo color en los dos formatos.
struct Tema { nombre: &'static str, acento: u32, encima: u32, brillo: u32, campo: u32, campo_gdi: u32 }
const TEMAS: [Tema; 4] = [
    Tema { nombre: "Aurora", acento: 0xE67C_4DFF, encima: 0xFF93_6BFF, brillo: 0xFF22_D3EE, campo: 0xFF23_2346, campo_gdi: 0x0046_2323 },
    Tema { nombre: "Oceano", acento: 0xE608_91B2, encima: 0xFF06_A9CF, brillo: 0xFF5E_EAD4, campo: 0xFF12_2A40, campo_gdi: 0x0040_2A12 },
    Tema { nombre: "Ocaso", acento: 0xE6DB_2777, encima: 0xFFEC_4899, brillo: 0xFFFB_BF24, campo: 0xFF3A_1C32, campo_gdi: 0x0032_1C3A },
    Tema { nombre: "Grafito", acento: 0xE64B_5563, encima: 0xFF6B_7280, brillo: 0xFFE5_E7EB, campo: 0xFF26_2830, campo_gdi: 0x0030_2826 },
];

const ENTER: usize = 1; // IDOK: lo envia IsDialogMessageW al pulsar Enter
const CAMPO: usize = 102;
const WM_BANDEJA: u32 = 0x8001;
const WM_LISTO: u32 = 0x8002; // la imagen de fondo de Windows ya se puso

/// Resultado del hilo que prepara la imagen: (numero de pedido, video, resultado).
static LISTO: std::sync::Mutex<Option<(u32, String, Result<(), String>)>> = std::sync::Mutex::new(None);
const SITIOS: [(&str, &str); 4] = [
    ("MotionBGs", "https://motionbgs.com/"),
    ("Wallpapers.com", "https://wallpapers.com/live-wallpaper/anime-sunset-eeqqpnut5zugqezm/"),
    ("Mixkit", "https://mixkit.co/free-stock-video/loop/"),
    ("Pixabay", "https://pixabay.com/videos/search/loop/"),
];
const CATEGORIAS: [(&str, &str); 6] = [("Anime", "anime"), ("Juegos", "game"), ("Paisajes", "landscape"),
    ("Espacio", "space"), ("Ciudad", "city"), ("Lluvia", "rain")];
const PAGINAS: [(&str, &str); 4] = [
    ("Mis fondos", "Tu biblioteca de fondos animados"),
    ("Explorar", "Busca en MoeWalls, descarga y arrastra el video a LiveEngine"),
    ("Widgets", "Elige los apartados, el diseno y tu nombre para el saludo"),
    ("Configuracion", "Rendimiento, inicio y apariencia"),
];

#[derive(Clone, Copy, PartialEq)]
enum Opcion { MActivo, MBarras, Aura, WActivo, WDia, WFecha, WHora, WSaludo, WEditar, W24h, Avisar, Enfocada, Maximizada, Ahorro, Bateria, Inicio, Recordar, FondoWindows, Sonido, Rellenar }

#[derive(Clone, Copy, PartialEq)]
enum Accion {
    Ir(u8), Detener, Aplicar, Agregar, Quitar, Buscar, Categoria(usize), Sitio(usize),
    Poner(Opcion, bool), Tema(usize), Tamano(usize), Color(usize), Diseno(usize), Idioma(usize),
    GuardarNombre, Recolocar, Actualizar, MTamano(usize), MColor(usize),
}

struct Elemento { ruta: String, titulo: String, miniatura: String }

struct Estado {
    mios: Vec<Elemento>, cfg: Config, inicio: bool,
    sel: Option<usize>, scroll: i32, estado: String, editando: bool,
    fondo: Option<Fondo>, reintentos: u32, caidas: u32, pedido: u32,
    imagenes: HashMap<PathBuf, usize>,
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
    static PESTANA: Cell<u8> = const { Cell::new(0) };
    static EDITOR: Cell<usize> = const { Cell::new(0) };
    static RATON: Cell<(i32, i32)> = const { Cell::new((-1, -1)) };
    static ESCALA: Cell<i32> = const { Cell::new(96) };
    static FUENTE: Cell<usize> = const { Cell::new(0) };
    static TITULO: Cell<usize> = const { Cell::new(0) };
    static BARRA_CREADA: Cell<u32> = const { Cell::new(0) };
    static BROCHA: Cell<usize> = const { Cell::new(0) };
    static LATIDOS: Cell<u32> = const { Cell::new(0) };
    static HABIA: Cell<bool> = const { Cell::new(false) };
    static AURA_ESPERA: Cell<u32> = const { Cell::new(0) };
    static AURA_ERROR: RefCell<String> = const { RefCell::new(String::new()) };
}

fn px(v: i32) -> i32 { v * ESCALA.get() / 96 }
fn editor() -> Hwnd { EDITOR.get() as Hwnd }
fn caja(x: i32, y: i32, w: i32, h: i32) -> Rect { Rect { left: x, top: y, right: x + w, bottom: y + h } }
fn dentro(r: &Rect, (x, y): (i32, i32)) -> bool { x >= r.left && x < r.right && y >= r.top && y < r.bottom }

/// Ejecuta algo con el estado, salvo que ya este en uso (mensajes reentrantes).
fn con<R>(f: impl FnOnce(&mut Estado) -> R) -> Option<R> {
    ESTADO.with(|e| e.try_borrow_mut().ok()?.as_mut().map(f))
}

fn archivo_biblioteca() -> PathBuf { carpeta_datos().join("biblioteca.tsv") }
fn archivo_config() -> PathBuf { carpeta_datos().join("config.txt") }
fn guardar_config(c: &Config) { let _ = fs::write(archivo_config(), c.escribir()); }

fn elemento(ruta: &str) -> Elemento {
    let titulo = ruta.rsplit(['\\', '/']).next().unwrap_or(ruta).to_string();
    Elemento { ruta: ruta.into(), titulo, miniatura: String::new() }
}

fn cargar_biblioteca() -> Vec<Elemento> {
    fs::read_to_string(archivo_biblioteca())
        .or_else(|_| fs::read_to_string(carpeta_datos().join("lista.txt"))) // version anterior
        .unwrap_or_default().lines().filter(|l| !l.is_empty()).map(|l| {
            let mut p = l.split('\t');
            let mut e = elemento(p.next().unwrap_or(""));
            if let Some(t) = p.next() { e.titulo = t.into(); }
            if let Some(m) = p.next() { e.miniatura = m.into(); }
            e
        }).collect()
}

fn guardar(mios: &[Elemento]) {
    let t: Vec<String> = mios.iter().map(|e| format!("{}\t{}\t{}", e.ruta, e.titulo, e.miniatura)).collect();
    let _ = fs::write(archivo_biblioteca(), t.join("\n"));
}

unsafe fn repintar(h: Hwnd) { InvalidateRect(h, null(), 0); }

unsafe fn mensaje(h: Hwnd, texto: &str) {
    MessageBoxW(h, wide(t(texto)).as_ptr(), wide("LiveEngine").as_ptr(), 0x10);
}

unsafe fn cliente(h: Hwnd) -> Rect {
    let mut r = Rect::default();
    GetClientRect(h, &mut r);
    r
}

/// Area de contenido, a la derecha de la barra lateral.
unsafe fn zona(h: Hwnd) -> Rect {
    let c = cliente(h);
    let abajo = if PESTANA.get() == 0 { px(68) } else { px(14) };
    Rect { left: px(212), top: px(if matches!(PESTANA.get(), 1 | 2) { 128 } else { 80 }), right: c.right - px(16), bottom: c.bottom - abajo }
}

fn caja_busqueda(c: &Rect) -> Rect { caja(px(212), px(76), c.right - px(212) - px(196), px(40)) }

/// Filas de la pantalla de configuracion: (titulo de seccion) u (opcion, texto, alternativas).
enum Fila { Seccion(&'static str), Si(Opcion, &'static str, [&'static str; 2]), Apartados, Disenos, Temas, Tamanos, Colores, Idiomas, Posiciones, TamanosM, ColoresM }
const FILAS_WIDGETS: [Fila; 17] = [
    Fila::Seccion("Widget"),
    Fila::Si(Opcion::WActivo, "Mostrar widget", SINO),
    Fila::Apartados,
    Fila::Si(Opcion::WEditar, "Modo edicion (arrastra el widget)", SINO),
    Fila::Seccion("Estilo"),
    Fila::Disenos,
    Fila::Tamanos,
    Fila::Colores,
    Fila::Si(Opcion::W24h, "Formato de hora", ["12 h", "24 h"]),
    Fila::Seccion("Musica"),
    Fila::Si(Opcion::MActivo, "Mostrar widget de musica", SINO),
    Fila::TamanosM,
    Fila::ColoresM,
    Fila::Si(Opcion::MBarras, "Barras animadas", SINO),
    Fila::Posiciones,
    Fila::Seccion("Fondo interactivo"),
    Fila::Si(Opcion::Aura, "Aura musical (reemplaza al video)", SINO),
];
const PAUSA: [&str; 2] = ["Seguir", "Pausar"];
const SINO: [&str; 2] = ["No", "Si"];
const FILAS: [Fila; 15] = [
    Fila::Seccion("Rendimiento"),
    Fila::Si(Opcion::Enfocada, "Cuando otra app esta enfocada", PAUSA),
    Fila::Si(Opcion::Maximizada, "App maximizada o pantalla completa", PAUSA),
    Fila::Si(Opcion::Ahorro, "En ahorro de energia", PAUSA),
    Fila::Si(Opcion::Bateria, "Desconectado (usando bateria)", PAUSA),
    Fila::Seccion("General"),
    Fila::Si(Opcion::Inicio, "Iniciar con Windows", SINO),
    Fila::Si(Opcion::Recordar, "Recordar el ultimo fondo", SINO),
    Fila::Si(Opcion::FondoWindows, "Poner tambien como fondo de Windows", SINO),
    Fila::Si(Opcion::Sonido, "Sonido del video", SINO),
    Fila::Si(Opcion::Rellenar, "Tamano del video", ["Ajustar", "Rellenar"]),
    Fila::Si(Opcion::Avisar, "Avisar de versiones nuevas", SINO),
    Fila::Seccion("Apariencia"),
    Fila::Temas,
    Fila::Idiomas,
];

/// Rectangulo de cada fila de configuracion, ya desplazado.
unsafe fn filas(h: Hwnd, scroll: i32) -> Vec<(&'static Fila, Rect)> {
    let z = zona(h);
    let mut y = z.top - scroll;
    let lista: &'static [Fila] = if PESTANA.get() == 2 { &FILAS_WIDGETS } else { &FILAS };
    lista.iter().map(|f| {
        let alto = if matches!(f, Fila::Seccion(_)) { px(34) } else { px(46) };
        let r = caja(z.left, y, z.right - z.left, alto - px(6));
        y += alto;
        (f, r)
    }).collect()
}

fn valor(e: &Estado, o: Opcion) -> bool {
    match o {
        Opcion::Enfocada => e.cfg.pausa_enfocada, Opcion::Maximizada => e.cfg.pausa_maximizada,
        Opcion::Ahorro => e.cfg.pausa_ahorro, Opcion::Bateria => e.cfg.pausa_bateria,
        Opcion::Inicio => e.inicio, Opcion::Recordar => e.cfg.recordar,
        Opcion::FondoWindows => e.cfg.fondo_windows, Opcion::Sonido => e.cfg.sonido,
        Opcion::Rellenar => e.cfg.rellenar,
        Opcion::MActivo => e.cfg.m_activo, Opcion::MBarras => e.cfg.m_barras, Opcion::Aura => e.cfg.aura,
        Opcion::WActivo => e.cfg.w_activo, Opcion::WDia => e.cfg.w_dia, Opcion::WFecha => e.cfg.w_fecha,
        Opcion::WHora => e.cfg.w_hora, Opcion::WSaludo => e.cfg.w_saludo,
        Opcion::WEditar => e.editando, Opcion::W24h => e.cfg.w_24h, Opcion::Avisar => e.cfg.avisar,
    }
}

struct Boton { accion: Accion, r: Rect, texto: &'static str, activo: bool, recortar: bool }

/// Todos los botones visibles segun la pantalla.
unsafe fn botones(h: Hwnd, e: &Estado) -> Vec<Boton> {
    let c = cliente(h);
    let z = zona(h);
    let p = PESTANA.get();
    let b = |accion, r, texto, activo| Boton { accion, r, texto, activo, recortar: false };
    let mut v: Vec<Boton> = (0..4u8).map(|i| {
        b(Accion::Ir(i), caja(px(24), px(84 + 46 * i32::from(i)), px(160), px(40)), PAGINAS[usize::from(i)].0, p == i)
    }).collect();
    v.push(b(Accion::Detener, caja(px(24), c.bottom - px(62), px(160), px(38)), "Detener fondo", false));
    if e.cfg.avisar && version::disponible() {
        v.push(b(Accion::Actualizar, caja(px(24), c.bottom - px(108), px(160), px(38)), "Hay nueva version", true));
    }
    match p {
        0 => {
            let y = c.bottom - px(54);
            v.push(b(Accion::Aplicar, caja(c.right - px(136), y, px(120), px(38)), "Aplicar", true));
            v.push(b(Accion::Quitar, caja(c.right - px(234), y, px(90), px(38)), "Quitar", false));
            v.push(b(Accion::Agregar, caja(c.right - px(352), y, px(110), px(38)), "+ Agregar", false));
        }
        1 => {
            v.push(b(Accion::Buscar, caja(c.right - px(184), px(76), px(168), px(40)), "Buscar en MoeWalls", true));
            let w = (z.right - z.left - px(24)) / 3;
            for (i, (nombre, _)) in CATEGORIAS.iter().enumerate() {
                let (col, fila) = ((i % 3) as i32, (i / 3) as i32);
                v.push(b(Accion::Categoria(i), caja(z.left + col * (w + px(12)), z.top + fila * px(86), w, px(74)), nombre, false));
            }
            let w = (z.right - z.left - px(36)) / 4;
            for (i, (nombre, _)) in SITIOS.iter().enumerate() {
                v.push(b(Accion::Sitio(i), caja(z.left + i as i32 * (w + px(12)), z.top + px(212), w, px(38)), nombre, false));
            }
        }
        _ => {
            if p == 2 { v.push(b(Accion::GuardarNombre, caja(c.right - px(184), px(76), px(168), px(40)), "Guardar nombre", true)); }
            for (fila, r) in filas(h, e.scroll) {
            let mut poner = |accion, desde_derecha: i32, ancho: i32, texto, activo| v.push(Boton {
                accion, r: caja(r.right - px(desde_derecha), r.top + px(5), px(ancho), px(30)), texto, activo, recortar: true,
            });
            match fila {
                Fila::Si(o, _, textos) => {
                    let actual = valor(e, *o);
                    poner(Accion::Poner(*o, false), 196, 90, textos[0], !actual);
                    poner(Accion::Poner(*o, true), 102, 90, textos[1], actual);
                }
                Fila::Temas => for (i, t) in TEMAS.iter().enumerate() {
                    poner(Accion::Tema(i), 340 - i as i32 * 84, 78, t.nombre, e.cfg.tema == i);
                },
                Fila::Tamanos => for (i, t) in ["Chico", "Medio", "Grande"].into_iter().enumerate() {
                    poner(Accion::Tamano(i), 266 - i as i32 * 84, 78, t, e.cfg.w_tamano == i);
                },
                Fila::Colores => for (i, t) in ["Blanco", "Cian", "Rosa"].into_iter().enumerate() {
                    poner(Accion::Color(i), 266 - i as i32 * 84, 78, t, e.cfg.w_color == i);
                },
                Fila::TamanosM => for (i, t) in ["Chico", "Medio", "Grande"].into_iter().enumerate() {
                    poner(Accion::MTamano(i), 266 - i as i32 * 84, 78, t, e.cfg.m_tamano == i);
                },
                Fila::ColoresM => for (i, t) in ["Blanco", "Cian", "Rosa", "Portada"].into_iter().enumerate() {
                    poner(Accion::MColor(i), 340 - i as i32 * 84, 78, t, e.cfg.m_color == i);
                },
                Fila::Apartados => {
                    let opciones = [(Opcion::WDia, "Dia"), (Opcion::WFecha, "Fecha"), (Opcion::WHora, "Hora"),
                        (Opcion::WSaludo, "Saludo")];
                    for (i, (o, nombre)) in opciones.into_iter().enumerate() {
                        let activo = valor(e, o);
                        poner(Accion::Poner(o, !activo), 340 - i as i32 * 84, 78, nombre, activo);
                    }
                }
                Fila::Disenos => for (i, t) in diseno::NOMBRES.into_iter().enumerate() {
                    poner(Accion::Diseno(i), 424 - i as i32 * 84, 78, t, e.cfg.w_diseno == i);
                },
                Fila::Idiomas => for (i, t) in ["Automatico", "Español", "English"].into_iter().enumerate() {
                    poner(Accion::Idioma(i), 282 - i as i32 * 92, 86, t, e.cfg.idioma == i);
                },
                Fila::Posiciones => poner(Accion::Recolocar, 196, 184, "Restablecer", false),
                Fila::Seccion(_) => {}
            }
            }
        }
    }
    v
}

/// Boton bajo el punto (los de configuracion solo cuentan dentro de su zona).
unsafe fn boton_en(h: Hwnd, e: &Estado, p: (i32, i32)) -> Option<Accion> {
    let z = zona(h);
    botones(h, e).into_iter().find(|b| dentro(&b.r, p) && (!b.recortar || dentro(&z, p))).map(|b| b.accion)
}

/// Coloca el campo de busqueda (el unico control nativo) y repinta.
unsafe fn acomodar(h: Hwnd) {
    let r = caja_busqueda(&cliente(h));
    MoveWindow(editor(), r.left + px(14), r.top + px(10), r.right - r.left - px(28), px(20), 1);
    ShowWindow(editor(), if matches!(PESTANA.get(), 1 | 2) { 5 } else { 0 });
    repintar(h);
}

/// Cuadricula de Mis fondos: columnas, ancho y alto de tarjeta.
unsafe fn rejilla(h: Hwnd) -> (i32, i32, i32) {
    let z = zona(h);
    let ancho = (z.right - z.left - px(8)).max(1);
    let columnas = ((ancho + px(14)) / px(224)).max(1);
    let w = ((ancho - px(14) * (columnas - 1)) / columnas).max(px(60));
    (columnas, w, w * 9 / 16 + px(32))
}

unsafe fn tarjeta_en(h: Hwnd, e: &Estado, p: (i32, i32)) -> Option<usize> {
    let z = zona(h);
    if PESTANA.get() != 0 || !dentro(&z, p) { return None; }
    let (columnas, w, alto) = rejilla(h);
    let (dx, dy) = (p.0 - z.left - px(4), p.1 - z.top - px(4) + e.scroll);
    let (paso_x, paso_y) = (w + px(14), alto + px(14));
    if dx < 0 || dy < 0 || dx / paso_x >= columnas || dx % paso_x >= w || dy % paso_y >= alto { return None; }
    Some((dy / paso_y * columnas + dx / paso_x) as usize).filter(|&i| i < e.mios.len())
}

unsafe fn escribir(hdc: Hwnd, texto: &str, r: Rect, color: u32, formato: u32) {
    escribir_tal(hdc, t(texto), r, color, formato);
}

/// Sin traducir: para nombres de archivos.
unsafe fn escribir_tal(hdc: Hwnd, texto: &str, mut r: Rect, color: u32, formato: u32) {
    SetTextColor(hdc, color);
    // 0x8824: una linea, centrado vertical, puntos suspensivos, sin prefijos.
    DrawTextW(hdc, wide(texto).as_ptr(), -1, &mut r, 0x8824 | formato);
}

unsafe fn trazo(r: &Rect, radio: i32) -> Hwnd {
    let mut p = null_mut();
    GdipCreatePath(0, &mut p);
    let d = (radio * 2).min(r.bottom - r.top).min(r.right - r.left).max(1);
    GdipAddPathArcI(p, r.left, r.top, d, d, 180.0, 90.0);
    GdipAddPathArcI(p, r.right - d - 1, r.top, d, d, 270.0, 90.0);
    GdipAddPathArcI(p, r.right - d - 1, r.bottom - d - 1, d, d, 0.0, 90.0);
    GdipAddPathArcI(p, r.left, r.bottom - d - 1, d, d, 90.0, 90.0);
    GdipClosePathFigure(p);
    p
}

/// Rectangulo redondeado translucido, con borde opcional.
unsafe fn vidrio(hdc: Hwnd, r: &Rect, radio: i32, color: u32, borde: Option<u32>) {
    let mut g = null_mut();
    GdipCreateFromHDC(hdc, &mut g);
    GdipSetSmoothingMode(g, 4);
    let p = trazo(r, radio);
    let mut brocha = null_mut();
    GdipCreateSolidFill(color, &mut brocha);
    GdipFillPath(g, brocha, p);
    GdipDeleteBrush(brocha);
    if let Some(color) = borde {
        let mut pluma = null_mut();
        GdipCreatePen1(color, px(1).max(1) as f32, 2, &mut pluma);
        GdipDrawPath(g, pluma, p);
        GdipDeletePen(pluma);
    }
    GdipDeletePath(p);
    GdipDeleteGraphics(g);
}

/// Dibuja una imagen (con esquinas redondeadas si radio > 0). Devuelve false si no existe.
unsafe fn imagen(hdc: Hwnd, cache: &mut HashMap<PathBuf, usize>, ruta: &Path, r: &Rect, radio: i32) -> bool {
    let mut img = cache.get(ruta).map(|&p| p as Hwnd).unwrap_or(null_mut());
    if img.is_null() {
        if !ruta.is_file() { return false; }
        if GdipLoadImageFromFile(wide(&ruta.to_string_lossy()).as_ptr(), &mut img) != 0 { return false; }
        cache.insert(ruta.to_path_buf(), img as usize);
    }
    let mut g = null_mut();
    GdipCreateFromHDC(hdc, &mut g);
    GdipSetSmoothingMode(g, 4);
    let p = trazo(r, radio.max(1));
    if radio > 0 { GdipSetClipPath(g, p, 1); } // 1 = interseccion
    GdipDrawImageRectI(g, img, r.left, r.top, r.right - r.left, r.bottom - r.top);
    GdipDeletePath(p);
    GdipDeleteGraphics(g);
    true
}

unsafe fn dibujar(h: Hwnd, hdc: Hwnd, e: &mut Estado) {
    let c = cliente(h);
    let z = zona(h);
    let p = PESTANA.get();
    let tema = &TEMAS[e.cfg.tema];
    SetBkMode(hdc, 1);
    SelectObject(hdc, FUENTE.get() as Hwnd);
    let recursos = carpeta_datos();
    imagen(hdc, &mut e.imagenes, &recursos.join(format!("tema{}.jpg", e.cfg.tema)), &c, 0);

    // Barra lateral.
    vidrio(hdc, &caja(px(12), px(12), px(184), c.bottom - px(24)), px(22), VIDRIO, Some(BORDE));
    imagen(hdc, &mut e.imagenes, &recursos.join("icono.png"), &caja(px(26), px(28), px(36), px(36)), 0);
    SelectObject(hdc, TITULO.get() as Hwnd);
    escribir(hdc, "LiveEngine", caja(px(72), px(28), px(118), px(36)), TEXTO, 0);

    // Encabezado.
    let (titulo, subtitulo) = PAGINAS[usize::from(p)];
    escribir(hdc, titulo, caja(px(216), px(14), c.right - px(232), px(36)), TEXTO, 0);
    SelectObject(hdc, FUENTE.get() as Hwnd);
    escribir(hdc, subtitulo, caja(px(216), px(48), c.right - px(232), px(22)), TENUE, 0);

    if p == 0 {
        let (columnas, w, alto) = rejilla(h);
        let n = (e.mios.len() as i32 + columnas - 1) / columnas;
        e.scroll = e.scroll.clamp(0, (n * (alto + px(14)) - (z.bottom - z.top) + px(8)).max(0));
        let encima = tarjeta_en(h, e, RATON.get());
        let guardado = SaveDC(hdc);
        IntersectClipRect(hdc, z.left, z.top, z.right, z.bottom);
        for i in 0..e.mios.len() {
            let x = z.left + px(4) + (i as i32 % columnas) * (w + px(14));
            let y = z.top + px(4) + (i as i32 / columnas) * (alto + px(14)) - e.scroll;
            if y + alto < z.top || y > z.bottom { continue; }
            if e.sel == Some(i) {
                vidrio(hdc, &caja(x - px(3), y - px(3), w + px(6), alto + px(6)), px(19), tema.acento, Some(tema.brillo));
            }
            vidrio(hdc, &caja(x, y, w, alto), px(16), if encima == Some(i) { VIDRIO_ENCIMA } else { VIDRIO }, Some(BORDE));
            let vista = caja(x + px(6), y + px(6), w - px(12), alto - px(38));
            let miniatura = PathBuf::from(&e.mios[i].miniatura);
            if !imagen(hdc, &mut e.imagenes, &miniatura, &vista, px(12)) {
                vidrio(hdc, &vista, px(12), VIDRIO, None);
                imagen(hdc, &mut e.imagenes, &recursos.join("icono.png"),
                    &caja(x + w / 2 - px(22), y + (alto - px(32)) / 2 - px(22), px(44), px(44)), 0);
            }
            if e.mios[i].ruta == e.cfg.ultimo && e.fondo.is_some() {
                vidrio(hdc, &caja(x + px(14), y + px(14), px(12), px(12)), px(6), tema.brillo, None);
            }
            escribir_tal(hdc, &e.mios[i].titulo, caja(x + px(10), y + alto - px(30), w - px(20), px(26)), TEXTO, 0);
        }
        RestoreDC(hdc, guardado);
        if e.mios.is_empty() { escribir(hdc, "Arrastra un video aqui o pulsa + Agregar", z, TENUE, 1); }
        escribir(hdc, &e.estado, caja(px(216), c.bottom - px(54), c.right - px(582), px(38)), TENUE, 0);
    } else if p == 1 {
        vidrio(hdc, &caja_busqueda(&c), px(20), tema.campo, Some(BORDE));
        escribir(hdc, "Otros sitios", caja(z.left + px(4), z.top + px(180), px(200), px(26)), TENUE, 0);
        escribir(hdc, "Descarga solo videos (.mp4 o .webm), para tu uso personal.",
            caja(z.left + px(4), z.top + px(262), z.right - z.left, px(26)), TENUE, 0);
    } else {
        if p == 2 { vidrio(hdc, &caja_busqueda(&c), px(20), tema.campo, Some(BORDE)); }
        let lista = filas(h, e.scroll);
        let total = lista.last().map_or(0, |(_, r)| r.bottom + e.scroll - z.top);
        let limite = (total - (z.bottom - z.top)).max(0);
        if e.scroll > limite { e.scroll = limite; }
    }

    let encima = boton_en(h, e, RATON.get());
    let lista = botones(h, e);
    let guardado = SaveDC(hdc);
    // Fondo de las filas de configuracion, recortado a su zona.
    if p >= 2 {
        IntersectClipRect(hdc, z.left, z.top, z.right, z.bottom);
        for (fila, r) in filas(h, e.scroll) {
            match fila {
                Fila::Seccion(nombre) => escribir(hdc, nombre, caja(r.left + px(4), r.top, px(240), px(30)), TEXTO, 0),
                Fila::Si(_, texto, _) => {
                    vidrio(hdc, &r, px(14), VIDRIO, Some(BORDE));
                    escribir(hdc, texto, caja(r.left + px(16), r.top, r.right - r.left - px(220), r.bottom - r.top), TEXTO, 0);
                }
                Fila::Apartados | Fila::Disenos | Fila::Temas | Fila::Tamanos | Fila::Colores | Fila::Idiomas
                    | Fila::Posiciones | Fila::TamanosM | Fila::ColoresM => {
                    let nombre = match fila {
                        Fila::Apartados => "Apartados", Fila::Disenos => "Diseno", Fila::Temas => "Tema",
                        Fila::Tamanos | Fila::TamanosM => "Tamano", Fila::Colores | Fila::ColoresM => "Color", Fila::Idiomas => "Idioma", _ => "Posicion",
                    };
                    vidrio(hdc, &r, px(14), VIDRIO, Some(BORDE));
                    escribir(hdc, nombre, caja(r.left + px(16), r.top, px(120), r.bottom - r.top), TEXTO, 0);
                }
            }
        }
    }
    for b in lista.iter().filter(|b| b.recortar) { pintar_boton(hdc, b, tema, encima); }
    RestoreDC(hdc, guardado);
    for b in lista.iter().filter(|b| !b.recortar) { pintar_boton(hdc, b, tema, encima); }
}

unsafe fn pintar_boton(hdc: Hwnd, b: &Boton, tema: &Tema, encima: Option<Accion>) {
    let color = match (b.activo, encima == Some(b.accion)) {
        (true, false) => tema.acento,
        (true, true) => tema.encima,
        (false, false) => VIDRIO,
        (false, true) => VIDRIO_ENCIMA,
    };
    let radio = ((b.r.bottom - b.r.top) / 2).min(px(18));
    vidrio(hdc, &b.r, radio, color, Some(BORDE));
    // Marca lateral en la pantalla actual.
    if matches!(b.accion, Accion::Ir(_)) && b.activo {
        vidrio(hdc, &caja(b.r.left + px(8), b.r.top + px(11), px(4), px(18)), px(2), tema.brillo, None);
    }
    escribir(hdc, b.texto, b.r, TEXTO, 1);
}

/// Dibuja en memoria y copia de una vez, para evitar parpadeos.
unsafe fn pintar(h: Hwnd) {
    let mut p: Paint = mem::zeroed();
    let hdc = BeginPaint(h, &mut p);
    let mut r = Rect::default();
    GetClientRect(h, &mut r);
    let memoria = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, r.right.max(1), r.bottom.max(1));
    let anterior = SelectObject(memoria, bmp);
    con(|e| dibujar(h, memoria, e));
    BitBlt(hdc, 0, 0, r.right, r.bottom, memoria, 0, 0, 0x00CC_0020);
    SelectObject(memoria, anterior);
    DeleteObject(bmp);
    DeleteDC(memoria);
    EndPaint(h, &p);
}

/// Pone un video como fondo. Con `silencio` es automatico: sin errores ni cambios en Windows.
unsafe fn aplicar_ruta(h: Hwnd, ruta: String, silencio: bool) -> bool {
    let Some((cfg, pedido)) = con(|e| {
        e.fondo = None;
        e.pedido += 1; // cancela cualquier preparacion anterior
        if !silencio {
            e.caidas = 0;
            e.reintentos = 0;
            // Elegir un video reemplaza al aura.
            if e.cfg.aura { e.cfg.aura = false; guardar_config(&e.cfg); }
        }
        (e.cfg.clone(), e.pedido)
    }) else { return false };
    if !silencio { aura::detener(); }
    if !cfg.fondo_windows || silencio { return lanzar(h, ruta, silencio); }

    // La imagen se prepara en otro hilo para que la ventana no se congele.
    con(|e| e.estado = "Preparando fondo de Windows...".into());
    repintar(h);
    registrar("preparando imagen para Windows");
    let ventana = h as usize;
    std::thread::spawn(move || {
        let hecho = sistema::fotograma(&ruta).and_then(|img| {
            registrar("cambiando fondo de Windows");
            if sistema::poner_fondo(&img.to_string_lossy()) { Ok(()) }
            else { Err("Windows no acepto la imagen de fondo.".to_string()) }
        });
        // Windows rehace el escritorio al cambiar la imagen: se espera antes del video.
        std::thread::sleep(std::time::Duration::from_secs(2));
        if let Ok(mut listo) = LISTO.lock() { *listo = Some((pedido, ruta, hecho)); }
        PostMessageW(ventana as Hwnd, WM_LISTO, 0, 0);
    });
    true
}

unsafe fn lanzar(h: Hwnd, ruta: String, silencio: bool) -> bool {
    let Some(cfg) = con(|e| e.cfg.clone()) else { return false };
    registrar("abriendo video");
    match Fondo::nuevo(&ruta, cfg.sonido, cfg.rellenar) {
        Ok(f) => {
            con(|e| {
                e.fondo = Some(f);
                e.reintentos = 0;
                e.cfg.ultimo = ruta;
                e.estado = "Fondo aplicado".into();
                guardar_config(&e.cfg);
            });
            repintar(h);
            true
        }
        Err(m) => {
            registrar(&format!("fallo: {m}"));
            if !silencio { mensaje(h, &m); }
            repintar(h);
            false
        }
    }
}

/// La imagen de Windows termino: ahora se pone el video encima.
unsafe fn imagen_lista(h: Hwnd) {
    let Some((pedido, ruta, hecho)) = LISTO.lock().ok().and_then(|mut l| l.take()) else { return };
    if con(|e| e.pedido) != Some(pedido) { return; }
    if let Err(m) = hecho {
        registrar(&format!("fallo: {m}"));
        mensaje(h, &m);
    }
    lanzar(h, ruta, false);
}

unsafe fn aplicar(h: Hwnd, i: usize) {
    if let Some(Some(ruta)) = con(|e| e.mios.get(i).map(|m| m.ruta.clone())) { aplicar_ruta(h, ruta, false); }
}

unsafe fn elegir_archivo(dueno: Hwnd) -> Option<String> {
    let filtro = wide(&format!("{}\0*.mp4;*.webm;*.mkv;*.mov;*.avi;*.gif\0{}\0*.*\0",
        t("Videos y GIF"), t("Todos los archivos")));
    let mut buf = vec![0u16; 4096];
    let mut o: OpenFileName = mem::zeroed();
    o.size = mem::size_of::<OpenFileName>() as u32;
    o.owner = dueno;
    o.filter = filtro.as_ptr();
    o.file = buf.as_mut_ptr();
    o.max_file = buf.len() as u32;
    o.flags = 0x0000_1000 | 0x0000_0800 | 0x0000_0008; // debe existir, sin cambiar carpeta
    if GetOpenFileNameW(&mut o) == 0 { return None; }
    let fin = buf.iter().position(|&c| c == 0).unwrap_or(0);
    Some(String::from_utf16_lossy(&buf[..fin]))
}

/// Suma un archivo a la biblioteca (si no estaba) y devuelve su posicion.
fn anadir(e: &mut Estado, ruta: &str) -> usize {
    let i = e.mios.iter().position(|m| m.ruta == ruta).unwrap_or_else(|| {
        e.mios.push(elemento(ruta));
        e.mios.len() - 1
    });
    guardar(&e.mios);
    i
}

/// Archivos arrastrados a la ventana: se agregan y se aplica el primero.
unsafe fn soltar(h: Hwnd, drop: Hwnd) {
    let mut primero = None;
    // 0xFFFFFFFF devuelve cuantos archivos se soltaron.
    for i in 0..DragQueryFileW(drop, u32::MAX, null_mut(), 0) {
        let mut buf = vec![0u16; 4096];
        let n = DragQueryFileW(drop, i, buf.as_mut_ptr(), buf.len() as u32) as usize;
        let ruta = String::from_utf16_lossy(&buf[..n]);
        let ext = ruta.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        if !["mp4", "webm", "mkv", "mov", "avi", "gif", "ogv"].contains(&ext.as_str()) { continue; }
        let pos = con(|e| anadir(e, &ruta));
        primero = primero.or(pos);
    }
    DragFinish(drop);
    if let Some(i) = primero {
        cambiar_pestana(h, 0);
        con(|e| e.sel = Some(i));
        aplicar(h, i);
    }
}

unsafe fn cambiar_pestana(h: Hwnd, p: u8) {
    PESTANA.set(p);
    // El mismo campo sirve para buscar y para el nombre.
    let texto = if p == 2 { con(|e| e.cfg.nombre.clone()).unwrap_or_default() } else { String::new() };
    SetWindowTextW(editor(), wide(&texto).as_ptr());
    con(|e| { e.sel = None; e.scroll = 0; e.estado.clear(); e.inicio = sistema::inicia_con_windows(); });
    acomodar(h);
}

unsafe fn abrir(h: Hwnd, url: &str) {
    ShellExecuteW(h, wide("open").as_ptr(), wide(url).as_ptr(), null(), null(), 1);
}

unsafe fn buscar_en_moewalls(h: Hwnd) {
    let mut buf = [0u16; 128];
    let n = GetWindowTextW(editor(), buf.as_mut_ptr(), 128).max(0) as usize;
    abrir(h, &url_moewalls(&String::from_utf16_lossy(&buf[..n])));
}

fn usar_idioma(elegido: usize) {
    idioma::usar_ingles(match elegido { 1 => false, 2 => true, _ => sistema::windows_en_ingles() });
}

/// Aplica a los widgets la configuracion actual.
fn refrescar_widgets() {
    if let Some((cfg, editando)) = con(|e| (e.cfg.clone(), e.editando)) {
        widgets::actualizar(&cfg, editando);
        musica::actualizar(&cfg, editando);
    }
}

unsafe fn guardar_nombre() {
    let mut buf = [0u16; 41];
    let n = GetWindowTextW(editor(), buf.as_mut_ptr(), 41).max(0) as usize;
    let nombre = String::from_utf16_lossy(&buf[..n]).trim().to_string();
    con(|e| { e.cfg.nombre = nombre; guardar_config(&e.cfg); });
    refrescar_widgets();
}

/// Activa o quita el aura musical. Reemplaza al video: al quitarla vuelve el ultimo que estaba puesto.
unsafe fn poner_aura(h: Hwnd, v: bool) {
    con(|e| {
        e.cfg.aura = v;
        if v {
            // Fuera el video y cualquier reintento pendiente.
            e.fondo = None;
            e.reintentos = 0;
            e.caidas = 0;
            e.pedido += 1;
            e.estado = "Aura musical activa".into();
        } else {
            e.estado.clear();
        }
        guardar_config(&e.cfg);
    });
    refrescar_widgets(); // el lector de musica tambien trabaja para el aura
    if v {
        if let Err(m) = aura::iniciar() {
            registrar(&format!("aura: {m}"));
            // Se sigue intentando en cada latido (el escritorio puede tardar en estar listo).
        }
    } else {
        aura::detener();
        let ultimo = con(|e| (e.cfg.recordar && !e.cfg.ultimo.is_empty()).then(|| e.cfg.ultimo.clone())).flatten();
        if let Some(ruta) = ultimo { aplicar_ruta(h, ruta, true); }
    }
    repintar(h);
}

unsafe fn poner_opcion(h: Hwnd, o: Opcion, v: bool) {
    if con(|e| valor(e, o)) == Some(v) { return; }
    if o == Opcion::Inicio {
        if let Err(m) = sistema::iniciar_con_windows(v) { mensaje(h, &m); }
        con(|e| e.inicio = sistema::inicia_con_windows());
        return repintar(h);
    }
    if o == Opcion::Aura { return poner_aura(h, v); }
    if matches!(o, Opcion::MActivo | Opcion::MBarras | Opcion::WActivo | Opcion::WDia | Opcion::WFecha | Opcion::WHora
        | Opcion::WSaludo | Opcion::WEditar | Opcion::W24h) {
        con(|e| {
            match o {
                Opcion::MActivo => e.cfg.m_activo = v,
                Opcion::MBarras => e.cfg.m_barras = v,
                Opcion::WActivo => e.cfg.w_activo = v,
                Opcion::WDia => e.cfg.w_dia = v,
                Opcion::WFecha => e.cfg.w_fecha = v,
                Opcion::WHora => e.cfg.w_hora = v,
                Opcion::WSaludo => e.cfg.w_saludo = v,
                Opcion::W24h => e.cfg.w_24h = v,
                _ => e.editando = v,
            }
            guardar_config(&e.cfg);
        });
        refrescar_widgets();
        return repintar(h);
    }
    // El fondo original de Windows se guarda al activar y se restaura al desactivar.
    let antes = if o == Opcion::FondoWindows && v { sistema::fondo_actual() } else { String::new() };
    let restaurar = con(|e| {
        match o {
            Opcion::Enfocada => e.cfg.pausa_enfocada = v,
            Opcion::Maximizada => e.cfg.pausa_maximizada = v,
            Opcion::Ahorro => e.cfg.pausa_ahorro = v,
            Opcion::Bateria => e.cfg.pausa_bateria = v,
            Opcion::Recordar => e.cfg.recordar = v,
            Opcion::Sonido => e.cfg.sonido = v,
            Opcion::Rellenar => e.cfg.rellenar = v,
            Opcion::Avisar => e.cfg.avisar = v,
            Opcion::FondoWindows => {
                e.cfg.fondo_windows = v;
                if v { e.cfg.anterior = antes.clone(); }
            }
            Opcion::Inicio | Opcion::MActivo | Opcion::MBarras | Opcion::Aura | Opcion::WActivo | Opcion::WDia
                | Opcion::WFecha | Opcion::WHora | Opcion::WSaludo | Opcion::WEditar | Opcion::W24h => {}
        }
        guardar_config(&e.cfg);
        (o == Opcion::FondoWindows && !v).then(|| e.cfg.anterior.clone())
    }).flatten();
    if let Some(anterior) = restaurar.filter(|a| !a.is_empty()) { sistema::poner_fondo(&anterior); }
    if o == Opcion::Avisar && v { version::comprobar(); }
    // Estas opciones requieren volver a abrir el video.
    let reabrir = matches!(o, Opcion::Sonido | Opcion::Rellenar) || (o == Opcion::FondoWindows && v);
    if reabrir {
        if let Some(Some(ruta)) = con(|e| e.fondo.is_some().then(|| e.cfg.ultimo.clone())) {
            aplicar_ruta(h, ruta, false);
        }
    }
    repintar(h);
}

unsafe fn ejecutar_accion(h: Hwnd, a: Accion) {
    let sel = con(|e| e.sel).flatten();
    match a {
        Accion::Ir(p) => cambiar_pestana(h, p),
        Accion::Buscar => buscar_en_moewalls(h),
        Accion::Categoria(i) => abrir(h, &url_moewalls(CATEGORIAS[i].1)),
        Accion::Sitio(i) => abrir(h, SITIOS[i].1),
        Accion::Poner(o, v) => poner_opcion(h, o, v),
        Accion::Tema(i) => {
            con(|e| { e.cfg.tema = i; guardar_config(&e.cfg); });
            DeleteObject(BROCHA.get() as Hwnd);
            BROCHA.set(CreateSolidBrush(TEMAS[i].campo_gdi) as usize);
        }
        Accion::Tamano(i) | Accion::Color(i) | Accion::Diseno(i) => {
            con(|e| {
                match a {
                    Accion::Tamano(_) => e.cfg.w_tamano = i,
                    Accion::Diseno(_) => e.cfg.w_diseno = i,
                    _ => e.cfg.w_color = i,
                }
                guardar_config(&e.cfg);
            });
            // Al cambiar el tamano o el diseno se vuelve a crear la ventana.
            if !matches!(a, Accion::Color(_)) { widgets::cerrar(); }
            refrescar_widgets();
        }
        Accion::MTamano(i) | Accion::MColor(i) => {
            con(|e| {
                if matches!(a, Accion::MTamano(_)) { e.cfg.m_tamano = i; } else { e.cfg.m_color = i; }
                guardar_config(&e.cfg);
            });
            // Al cambiar el tamano se vuelve a crear la ventana.
            if matches!(a, Accion::MTamano(_)) { musica::cerrar(); }
            refrescar_widgets();
        }
        Accion::Idioma(i) => {
            con(|e| { e.cfg.idioma = i; e.estado.clear(); guardar_config(&e.cfg); });
            usar_idioma(i);
            refrescar_widgets();
        }
        Accion::Actualizar => abrir(h, version::PAGINA),
        Accion::GuardarNombre => guardar_nombre(),
        Accion::Recolocar => {
            con(|e| { e.cfg.w_pos = None; e.cfg.m_pos = None; guardar_config(&e.cfg); });
            widgets::cerrar();
            musica::cerrar();
            musica::reactivar();
            audio::reactivar();
            refrescar_widgets();
        }
        Accion::Agregar => if let Some(ruta) = elegir_archivo(h) {
            con(|e| { let i = anadir(e, &ruta); e.sel = Some(i); });
        },
        Accion::Quitar => {
            con(|e| {
                let Some(i) = e.sel.filter(|&i| i < e.mios.len()) else { return };
                let el = e.mios.remove(i);
                if el.ruta == e.cfg.ultimo {
                    e.fondo = None;
                    e.cfg.ultimo.clear();
                    guardar_config(&e.cfg);
                }
                // Solo se borran del disco los videos que descargo una version anterior de la app.
                if Path::new(&el.ruta).starts_with(carpeta_datos().join("videos")) {
                    let _ = fs::remove_file(&el.ruta);
                }
                e.sel = None;
                guardar(&e.mios);
            });
        }
        Accion::Detener => {
            con(|e| {
                e.fondo = None;
                e.reintentos = 0;
                e.pedido += 1;
                e.cfg.ultimo.clear();
                e.cfg.aura = false;
                e.estado = "Fondo detenido".into();
                guardar_config(&e.cfg);
            });
            aura::detener();
        }
        Accion::Aplicar => if let Some(i) = sel { aplicar(h, i) },
    }
    repintar(h);
}

/// Cada 500 ms: pausas segun la configuracion y reintentos del arranque automatico.
unsafe fn latido(h: Hwnd) {
    let situacion = sistema::situacion();
    let pendiente = con(|e| {
        let pausar = e.cfg.debe_pausar(situacion);
        // Si el video se cayo, se vuelve a abrir (hasta 3 veces).
        if e.fondo.as_mut().is_some_and(|f| !f.vivo()) {
            registrar("el video se cerro solo");
            e.fondo = None;
            e.caidas += 1;
            if e.caidas <= 3 { e.reintentos = 17; }
            else { e.estado = "El fondo se cerro varias veces".into(); }
        }
        if let Some(f) = e.fondo.as_mut() { f.pausar(pausar); }
        if e.reintentos == 0 { return None; }
        e.reintentos -= 1;
        // Un intento cada 2 s: al encender, el escritorio puede tardar.
        (e.reintentos % 4 == 0).then(|| e.cfg.ultimo.clone())
    }).flatten();
    if let Some(ruta) = pendiente {
        aplicar_ruta(h, ruta, true);
    }
    // El aura se pausa igual que el video y, si no esta (arranque o Explorador reiniciado), se vuelve a poner.
    if con(|e| e.cfg.aura) == Some(true) {
        aura::pausar(con(|e| e.cfg.debe_pausar(situacion)).unwrap_or(false));
        if !aura::viva() {
            let espera = AURA_ESPERA.get();
            if espera == 0 {
                if let Err(m) = aura::iniciar() {
                    if AURA_ERROR.replace(m.clone()) != m { registrar(&format!("aura: {m}")); }
                }
                AURA_ESPERA.set(4); // un intento cada 2 s
            } else {
                AURA_ESPERA.set(espera - 1);
            }
        }
    }
    // Guarda donde se soltaron los widgets y actualiza la hora.
    if let Some(posicion) = widgets::movido() {
        con(|e| { e.cfg.w_pos = Some(posicion); guardar_config(&e.cfg); });
    }
    if let Some(posicion) = musica::movido() {
        con(|e| { e.cfg.m_pos = Some(posicion); guardar_config(&e.cfg); });
    }
    refrescar_widgets();

    // Busca versiones nuevas cada 6 horas (el latido es cada 500 ms).
    let n = LATIDOS.get().wrapping_add(1);
    LATIDOS.set(n);
    if n % 43_200 == 0 && con(|e| e.cfg.avisar) == Some(true) { version::comprobar(); }
    // El boton aparece en cuanto llega la respuesta.
    let hay = version::disponible();
    if HABIA.replace(hay) != hay { repintar(h); }
}

unsafe fn punto(l: isize) -> (i32, i32) { ((l & 0xFFFF) as i16 as i32, ((l >> 16) & 0xFFFF) as i16 as i32) }

/// Boton o tarjeta bajo el raton, para repintar solo cuando cambia.
unsafe fn bajo_raton(h: Hwnd) -> (Option<Accion>, Option<usize>) {
    con(|e| (boton_en(h, e, RATON.get()), tarjeta_en(h, e, RATON.get()))).unwrap_or((None, None))
}

unsafe fn clic(h: Hwnd, l: isize, doble: bool) {
    SetFocus(h);
    let p = punto(l);
    if let Some(a) = con(|e| boton_en(h, e, p)).flatten() { return ejecutar_accion(h, a); }
    let sel = con(|e| { e.sel = tarjeta_en(h, e, p); e.sel }).flatten();
    repintar(h);
    if let (true, Some(i)) = (doble, sel) { aplicar(h, i); }
}

/// accion: 0 = poner el icono junto al reloj, 2 = quitarlo.
unsafe fn bandeja(h: Hwnd, accion: u32) {
    let mut d: IconoBandeja = mem::zeroed();
    d.size = mem::size_of::<IconoBandeja>() as u32;
    d.hwnd = h;
    d.id = 1;
    d.flags = 1 | 2 | 4; // mensaje, icono y texto
    d.mensaje = WM_BANDEJA;
    d.icono = LoadIconW(GetModuleHandleW(null()), 1); // el icono dentro del exe
    for (destino, c) in d.tip.iter_mut().zip("LiveEngine".encode_utf16()) { *destino = c; }
    Shell_NotifyIconW(accion, &d);
}

unsafe fn mostrar_ventana(h: Hwnd) {
    ShowWindow(h, if IsIconic(h) != 0 { 9 } else { 5 });
    SetForegroundWindow(h);
}

unsafe fn menu_bandeja(h: Hwnd) {
    let menu = CreatePopupMenu();
    for (id, texto) in [(1, "Abrir LiveEngine"), (2, "Detener fondo"), (3, "Salir")] {
        AppendMenuW(menu, 0, id, wide(t(texto)).as_ptr());
    }
    let mut p = [0i32; 2];
    GetCursorPos(&mut p);
    SetForegroundWindow(h); // para que el menu se cierre al hacer clic fuera
    let elegido = TrackPopupMenu(menu, 0x100, p[0], p[1], 0, h, null());
    DestroyMenu(menu);
    PostMessageW(h, 0, 0, 0);
    match elegido {
        1 => mostrar_ventana(h),
        2 => ejecutar_accion(h, Accion::Detener),
        3 => { DestroyWindow(h); }
        _ => {}
    }
}

unsafe extern "system" fn procedimiento(h: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        0x0005 => if !editor().is_null() { acomodar(h) }, // WM_SIZE
        0x000F => pintar(h),
        0x0014 => return 1, // sin borrado de fondo
        0x0024 => { // WM_GETMINMAXINFO: tamano minimo
            let datos = l as *mut i32;
            *datos.add(6) = px(800);
            *datos.add(7) = px(500);
        }
        0x0200 => { // raton encima: resaltar
            let antes = bajo_raton(h);
            RATON.set(punto(l));
            let mut seguir = SeguirRaton { size: mem::size_of::<SeguirRaton>() as u32, flags: 2, hwnd: h, tiempo: 0 };
            TrackMouseEvent(&mut seguir);
            if bajo_raton(h) != antes { repintar(h); }
        }
        0x02A3 => { RATON.set((-1, -1)); repintar(h); } // el raton salio
        0x0133 => { // WM_CTLCOLOREDIT
            SetTextColor(w as Hwnd, TEXTO);
            SetBkColor(w as Hwnd, TEMAS[con(|e| e.cfg.tema).unwrap_or(0)].campo_gdi);
            return BROCHA.get() as isize;
        }
        0x0111 => if (w >> 16) & 0xFFFF == 0 && w & 0xFFFF == ENTER { // tecla Enter
            match PESTANA.get() {
                1 => buscar_en_moewalls(h),
                2 => guardar_nombre(),
                0 => ejecutar_accion(h, Accion::Aplicar),
                _ => {}
            }
        },
        0x0113 => latido(h),
        WM_LISTO => imagen_lista(h),
        0x0233 => soltar(h, w as Hwnd), // WM_DROPFILES
        0x0201 => clic(h, l, false),
        0x0203 => clic(h, l, true),
        0x020A => { // rueda del raton
            let delta = ((w >> 16) & 0xFFFF) as i16 as i32;
            con(|e| e.scroll = (e.scroll - delta * px(80) / 120).max(0));
            repintar(h);
        }
        // Cerrar la ventana solo la oculta: el fondo sigue en segundo plano.
        0x0010 => {
            con(|e| e.editando = false);
            refrescar_widgets();
            ShowWindow(h, 0);
        }
        WM_BANDEJA => match l as u32 {
            0x0202 | 0x0203 => mostrar_ventana(h), // clic izquierdo
            0x0205 => menu_bandeja(h),             // clic derecho
            _ => {}
        },
        // Si el Explorador se reinicia, hay que volver a poner el icono.
        m if m != 0 && m == BARRA_CREADA.get() => bandeja(h, 0),
        0x0002 => { bandeja(h, 2); widgets::cerrar(); musica::cerrar(); aura::detener(); con(|e| e.fondo = None); PostQuitMessage(0); }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}

/// Quita el inicio automatico y restaura el fondo anterior. Lo usa el desinstalador.
fn deshacer_cambios() {
    let _ = sistema::iniciar_con_windows(false);
    let mut cfg = Config::leer(&fs::read_to_string(archivo_config()).unwrap_or_default());
    if cfg.fondo_windows {
        if !cfg.anterior.is_empty() { sistema::poner_fondo(&cfg.anterior); }
        cfg.fondo_windows = false;
        guardar_config(&cfg);
    }
}

pub fn ejecutar() {
    if std::env::args().any(|a| a == "--desinstalar") { return deshacer_cambios(); }
    // "--fondo" es como arranca con Windows: sin ventana, solo el fondo.
    let oculto = std::env::args().any(|a| a == "--fondo");
    unsafe {
        // Una sola copia: si ya hay una en segundo plano, se muestra esa.
        CreateMutexW(null(), 0, wide("LiveEngine-instancia").as_ptr());
        if GetLastError() == 183 {
            let otra = crate::FindWindowW(wide("LiveEngine").as_ptr(), null());
            if !otra.is_null() && !oculto { PostMessageW(otra, WM_BANDEJA, 0, 0x0202); }
            return;
        }

        // Imagenes de la interfaz, incluidas dentro del exe.
        let recursos: [(&str, &[u8]); 5] = [
            ("icono.png", include_bytes!("../assets/icono.png")),
            ("tema0.jpg", include_bytes!("../assets/tema0.jpg")),
            ("tema1.jpg", include_bytes!("../assets/tema1.jpg")),
            ("tema2.jpg", include_bytes!("../assets/tema2.jpg")),
            ("tema3.jpg", include_bytes!("../assets/tema3.jpg")),
        ];
        for (nombre, datos) in recursos { let _ = fs::write(carpeta_datos().join(nombre), datos); }

        let mut token = 0usize;
        let entrada = GdiInput { version: 1, debug: null(), no_thread: 0, no_codecs: 0 };
        GdiplusStartup(&mut token, &entrada, null_mut());

        let cfg = Config::leer(&fs::read_to_string(archivo_config()).unwrap_or_default());
        usar_idioma(cfg.idioma);
        if cfg.avisar { version::comprobar(); }
        let inicio = sistema::inicia_con_windows();
        if inicio { let _ = sistema::iniciar_con_windows(true); } // por si el exe cambio de carpeta
        let reintentos = if !cfg.aura && cfg.recordar && !cfg.ultimo.is_empty() { 61 } else { 0 };
        BROCHA.set(CreateSolidBrush(TEMAS[cfg.tema].campo_gdi) as usize);
        ESTADO.set(Some(Estado {
            mios: cargar_biblioteca(), cfg, inicio, sel: None, scroll: 0, estado: String::new(), editando: false,
            fondo: None, reintentos, caidas: 0, pedido: 0, imagenes: HashMap::new(),
        }));

        ESCALA.set(GetDpiForSystem() as i32);
        let letra = |alto, peso| CreateFontW(-px(alto), 0, 0, 0, peso, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr());
        let fuente = letra(14, 400);
        FUENTE.set(fuente as usize);
        TITULO.set(letra(20, 600) as usize);

        let instancia = GetModuleHandleW(null());
        let clase = wide("LiveEngine");
        let wc = WndClass {
            style: 0x000B, // redibujar al cambiar tamano + doble clic
            proc_: procedimiento, cls_extra: 0, wnd_extra: 0, instance: instancia,
            icon: LoadIconW(instancia, 1), cursor: LoadCursorW(null_mut(), 32512), brush: null_mut(),
            menu: null(), name: clase.as_ptr(),
        };
        RegisterClassW(&wc);
        // WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN, mas WS_VISIBLE si no arranca oculto.
        let estilo = if oculto { 0x02CF_0000 } else { 0x12CF_0000 };
        let ventana = CreateWindowExW(0, clase.as_ptr(), wide("LiveEngine").as_ptr(),
            estilo, 80, 60, px(1000), px(640), null_mut(), 0, instancia, null());
        let oscuro: i32 = 1;
        DwmSetWindowAttribute(ventana, 20, &oscuro as *const i32 as *const c_void, 4);

        // Unico control nativo: el campo de busqueda (WS_CHILD | WS_TABSTOP | desplazamiento).
        let campo = CreateWindowExW(0, wide("EDIT").as_ptr(), wide("").as_ptr(), 0x4001_0080,
            0, 0, 10, 10, ventana, CAMPO, instancia, null());
        SendMessageW(campo, 0x0030, fuente as usize, 1);
        EDITOR.set(campo as usize);
        DragAcceptFiles(ventana, 1);
        acomodar(ventana);
        BARRA_CREADA.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
        bandeja(ventana, 0);

        SetTimer(ventana, 1, 500, null());
        let mut m: Msg = mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(ventana, &mut m) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
}
