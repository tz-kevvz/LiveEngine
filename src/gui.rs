//! Interfaz Win32 sin librerias externas: barra lateral, paneles tipo vidrio y cuadricula con miniaturas.
use crate::{carpeta_datos, tienda::{self, Resultado}, wide, Fondo, Hwnd, Rect};
use std::{cell::{Cell, RefCell}, collections::HashMap, ffi::c_void, fs, mem, path::{Path, PathBuf},
    ptr::{null, null_mut}, sync::mpsc, thread};

type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
struct WndClass {
    style: u32, proc_: WndProc, cls_extra: i32, wnd_extra: i32, instance: Hwnd,
    icon: Hwnd, cursor: Hwnd, brush: Hwnd, menu: *const u16, name: *const u16,
}
#[repr(C)]
struct Msg { hwnd: Hwnd, message: u32, wparam: usize, lparam: isize, time: u32, x: i32, y: i32, private: u32 }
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

// Texto y campo en formato GDI (0x00BBGGRR).
const CAMPO_FONDO: u32 = 0x0046_2A22;
const TEXTO: u32 = 0x00FF_F4F0;
const TENUE: u32 = 0x00CC_B0A8;
// Vidrio y acentos en formato GDI+ (0xAARRGGBB).
const VIDRIO: u32 = 0x16FF_FFFF;
const VIDRIO_ENCIMA: u32 = 0x30FF_FFFF;
const BORDE: u32 = 0x38FF_FFFF;
const ACENTO: u32 = 0xE67C_4DFF;
const ACENTO_ENCIMA: u32 = 0xFF8F_66FF;
const CIAN: u32 = 0xFF22_D3EE;

const ENTER: usize = 1; // IDOK: lo envia IsDialogMessageW al pulsar Enter
const TAB_MIOS: usize = 100;
const TAB_EXPLORAR: usize = 101;
const CAMPO: usize = 102;
const BUSCAR: usize = 103;
const AGREGAR: usize = 106;
const QUITAR: usize = 107;
const DETENER: usize = 108;
const APLICAR: usize = 109;
const SITIOS: usize = 110;
const PAGINAS: [(&str, &str); 5] = [
    ("MoeWalls (anime)", "https://moewalls.com/"),
    ("MotionBGs", "https://motionbgs.com/"),
    ("Wallpapers.com", "https://wallpapers.com/live-wallpaper/anime-sunset-eeqqpnut5zugqezm/"),
    ("Mixkit (loops)", "https://mixkit.co/free-stock-video/loop/"),
    ("Pixabay (web)", "https://pixabay.com/videos/search/loop/"),
];
const WM_AVISO: u32 = 0x8000;
const WM_BANDEJA: u32 = 0x8001;

struct Elemento { ruta: String, titulo: String, miniatura: String }

enum Aviso {
    Resultados(u32, Result<Vec<Resultado>, String>),
    Miniatura,
    Descargado(Result<Elemento, String>),
}

struct Estado {
    mios: Vec<Elemento>, tienda: Vec<Resultado>, 
    sel: Option<usize>, scroll: i32, estado: String,
    fondo: Option<Fondo>, actual: String, descargando: bool, busqueda: u32,
    imagenes: HashMap<PathBuf, usize>,
    tx: mpsc::Sender<Aviso>, rx: mpsc::Receiver<Aviso>,
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
    static EXPLORANDO: Cell<bool> = const { Cell::new(false) };
    static EDITOR: Cell<usize> = const { Cell::new(0) };
    static RATON: Cell<(i32, i32)> = const { Cell::new((-1, -1)) };
    static ESCALA: Cell<i32> = const { Cell::new(96) };
    static FUENTE: Cell<usize> = const { Cell::new(0) };
    static BARRA_CREADA: Cell<u32> = const { Cell::new(0) };
    static BROCHA_PANEL: Hwnd = unsafe { CreateSolidBrush(CAMPO_FONDO) };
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

fn ruta_miniatura(id: u64) -> PathBuf { tienda::carpeta("cache").join(format!("commons-{id}.jpg")) }

unsafe fn repintar(h: Hwnd) { InvalidateRect(h, null(), 0); }

unsafe fn texto_buscado() -> String {
    let mut buf = [0u16; 256];
    let n = GetWindowTextW(editor(), buf.as_mut_ptr(), 256).max(0) as usize;
    String::from_utf16_lossy(&buf[..n])
}

unsafe fn mensaje(h: Hwnd, texto: &str) {
    MessageBoxW(h, wide(texto).as_ptr(), wide("LiveEngine").as_ptr(), 0x10);
}

struct Boton { id: usize, r: Rect, texto: &'static str, principal: bool }

unsafe fn cliente(h: Hwnd) -> Rect {
    let mut r = Rect::default();
    GetClientRect(h, &mut r);
    r
}

/// Todos los botones: barra lateral, buscador y barra inferior.
unsafe fn botones(h: Hwnd) -> Vec<Boton> {
    let c = cliente(h);
    let explorar = EXPLORANDO.get();
    let b = |id, x, y, w, alto, texto, principal| Boton { id, r: caja(x, y, w, alto), texto, principal };
    let lado = |id, y, texto, principal| b(id, px(24), y, px(160), px(38), texto, principal);
    let abajo = c.bottom - px(54);
    let mut v = vec![
        lado(TAB_MIOS, px(84), "Mis fondos", !explorar),
        lado(TAB_EXPLORAR, px(128), "Explorar", explorar),
        lado(SITIOS, px(172), "Sitios web", false),
        lado(DETENER, c.bottom - px(62), "Detener fondo", false),
        b(APLICAR, c.right - px(136), abajo, px(120), px(38), if explorar { "Descargar" } else { "Aplicar" }, true),
    ];
    if explorar {
        v.push(b(BUSCAR, c.right - px(112), px(16), px(96), px(40), "Buscar", true));
    } else {
        v.push(b(QUITAR, c.right - px(234), abajo, px(90), px(38), "Quitar", false));
        v.push(b(AGREGAR, c.right - px(352), abajo, px(110), px(38), "+ Agregar", false));
    }
    v
}

fn caja_busqueda(c: &Rect) -> Rect { caja(px(212), px(16), c.right - px(212) - px(124), px(40)) }

/// Coloca el campo de busqueda (el unico control nativo) y repinta.
unsafe fn acomodar(h: Hwnd) {
    let r = caja_busqueda(&cliente(h));
    MoveWindow(editor(), r.left + px(14), r.top + px(10), r.right - r.left - px(28), px(20), 1);
    ShowWindow(editor(), if EXPLORANDO.get() { 5 } else { 0 });
    repintar(h);
}

/// Zona de la cuadricula: columnas, tamano de cada tarjeta y rectangulo visible.
unsafe fn rejilla(h: Hwnd) -> (i32, i32, i32, Rect) {
    let c = cliente(h);
    let zona = Rect { left: px(212), top: px(70), right: c.right - px(16), bottom: c.bottom - px(68) };
    let ancho = (zona.right - zona.left - px(8)).max(1);
    let columnas = ((ancho + px(14)) / px(224)).max(1);
    let w = ((ancho - px(14) * (columnas - 1)) / columnas).max(px(60));
    (columnas, w, w * 9 / 16 + px(32), zona)
}

unsafe fn escribir(hdc: Hwnd, texto: &str, mut r: Rect, color: u32, formato: u32) {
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
    SetBkMode(hdc, 1);
    SelectObject(hdc, FUENTE.get() as Hwnd);
    let recursos = carpeta_datos();
    imagen(hdc, &mut e.imagenes, &recursos.join("fondo.jpg"), &c, 0);

    // Barra lateral.
    vidrio(hdc, &caja(px(12), px(12), px(184), c.bottom - px(24)), px(22), VIDRIO, Some(BORDE));
    imagen(hdc, &mut e.imagenes, &recursos.join("icono.png"), &caja(px(26), px(28), px(36), px(36)), 0);
    escribir(hdc, "LiveEngine", caja(px(72), px(28), px(118), px(36)), TEXTO, 0);

    let explorar = EXPLORANDO.get();
    let tarjetas: Vec<(String, PathBuf)> = if explorar {
        e.tienda.iter().map(|r| (r.titulo.clone(), ruta_miniatura(r.id))).collect()
    } else {
        e.mios.iter().map(|m| (m.titulo.clone(), PathBuf::from(&m.miniatura))).collect()
    };
    let (columnas, w, alto, zona) = rejilla(h);
    let filas = (tarjetas.len() as i32 + columnas - 1) / columnas;
    e.scroll = e.scroll.clamp(0, (filas * (alto + px(14)) - (zona.bottom - zona.top) + px(8)).max(0));

    let guardado = SaveDC(hdc);
    IntersectClipRect(hdc, zona.left, zona.top, zona.right, zona.bottom);
    for (i, (titulo, miniatura)) in tarjetas.iter().enumerate() {
        let x = zona.left + px(4) + (i as i32 % columnas) * (w + px(14));
        let y = zona.top + px(4) + (i as i32 / columnas) * (alto + px(14)) - e.scroll;
        if y + alto < zona.top || y > zona.bottom { continue; }
        let tarjeta = caja(x, y, w, alto);
        let encima = dentro(&tarjeta, RATON.get()) && dentro(&zona, RATON.get());
        if e.sel == Some(i) {
            vidrio(hdc, &caja(x - px(3), y - px(3), w + px(6), alto + px(6)), px(19), ACENTO, Some(CIAN));
        }
        vidrio(hdc, &tarjeta, px(16), if encima { VIDRIO_ENCIMA } else { VIDRIO }, Some(BORDE));
        let vista = caja(x + px(6), y + px(6), w - px(12), alto - px(38));
        if !imagen(hdc, &mut e.imagenes, miniatura, &vista, px(12)) {
            vidrio(hdc, &vista, px(12), VIDRIO, None);
            escribir(hdc, "Sin vista previa", vista, TENUE, 1);
        }
        escribir(hdc, titulo, caja(x + px(10), y + alto - px(30), w - px(20), px(26)), TEXTO, 0);
    }
    RestoreDC(hdc, guardado);

    if tarjetas.is_empty() {
        let aviso = if explorar {
            "Escribe un tema en ingles (rain, space, ocean...)"
        } else {
            "Arrastra un video aqui o descarga uno desde Explorar"
        };
        escribir(hdc, aviso, zona, TENUE, 1);
    }

    if explorar {
        vidrio(hdc, &caja_busqueda(&c), px(20), 0xFF22_2A46, Some(BORDE));
    } else {
        escribir(hdc, "Mis fondos", caja(px(216), px(16), px(300), px(40)), TEXTO, 0);
    }
    let pie = if explorar { format!("Wikimedia Commons  {}", e.estado) } else { e.estado.clone() };
    let ancho_pie = c.right - px(216) - if explorar { px(150) } else { px(366) };
    escribir(hdc, &pie, caja(px(216), c.bottom - px(54), ancho_pie, px(38)), TENUE, 0);

    for b in botones(h) {
        let encima = dentro(&b.r, RATON.get());
        let color = match (b.principal, encima) {
            (true, false) => ACENTO,
            (true, true) => ACENTO_ENCIMA,
            (false, false) => VIDRIO,
            (false, true) => VIDRIO_ENCIMA,
        };
        vidrio(hdc, &b.r, px(19), color, Some(BORDE));
        escribir(hdc, b.texto, b.r, TEXTO, 1);
    }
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

unsafe fn buscar(h: Hwnd) {
    let texto = texto_buscado();
    let ventana = h as usize;
    con(|e| {
        e.busqueda += 1;
        e.tienda.clear();
        e.sel = None;
        e.scroll = 0;
        e.estado = "- buscando...".into();
        let (tx, n) = (e.tx.clone(), e.busqueda);
        thread::spawn(move || {
            let avisar = |a| { let _ = tx.send(a); PostMessageW(ventana as Hwnd, WM_AVISO, 0, 0); };
            let res = tienda::buscar(&texto);
            let lista = res.as_ref().cloned().unwrap_or_default();
            avisar(Aviso::Resultados(n, res));
            for r in lista {
                if tienda::descargar(&r.miniatura, &ruta_miniatura(r.id)).is_ok() { avisar(Aviso::Miniatura); }
            }
        });
    });
    repintar(h);
}

unsafe fn aplicar(h: Hwnd, i: usize) {
    let Some(Some(ruta)) = con(|e| e.mios.get(i).map(|m| m.ruta.clone())) else { return };
    con(|e| e.fondo = None); // cierra el anterior antes de abrir otro
    match Fondo::nuevo(&ruta) {
        Ok(f) => { con(|e| { e.fondo = Some(f); e.actual = ruta; e.estado = "Fondo aplicado".into(); }); }
        Err(m) => mensaje(h, &m),
    }
    repintar(h);
}

unsafe fn descargar(h: Hwnd, i: usize) {
    let ventana = h as usize;
    con(|e| {
        let Some(r) = e.tienda.get(i).cloned() else { return };
        if e.descargando { return; }
        e.descargando = true;
        e.estado = "- descargando video...".into();
        let tx = e.tx.clone();
        thread::spawn(move || {
            let destino = tienda::carpeta("videos").join(format!("commons-{}.{}", r.id, r.ext));
            let res = tienda::descargar(&r.video, &destino).map(|()| {
                // La miniatura se copia fuera de la cache para conservarla.
                let mini = destino.with_extension("jpg");
                let _ = fs::copy(ruta_miniatura(r.id), &mini);
                Elemento { ruta: destino.to_string_lossy().into_owned(), titulo: r.titulo,
                           miniatura: mini.to_string_lossy().into_owned() }
            });
            let _ = tx.send(Aviso::Descargado(res));
            PostMessageW(ventana as Hwnd, WM_AVISO, 0, 0);
        });
    });
    repintar(h);
}

/// Procesa lo que mandan los hilos de busqueda y descarga.
unsafe fn recibir(h: Hwnd) {
    let mut error = None;
    let mut nuevo = None;
    con(|e| {
        while let Ok(a) = e.rx.try_recv() {
            match a {
                Aviso::Resultados(n, r) if n == e.busqueda => match r {
                    Ok(l) => { e.estado = format!("- {} resultados", l.len()); e.tienda = l; }
                    Err(m) => { e.estado.clear(); error = Some(m); }
                },
                Aviso::Descargado(r) => {
                    e.descargando = false;
                    match r {
                        Ok(el) => {
                            let i = e.mios.iter().position(|m| m.ruta == el.ruta).unwrap_or_else(|| {
                                e.mios.push(el);
                                e.mios.len() - 1
                            });
                            guardar(&e.mios);
                            e.estado = "- descargado".into();
                            nuevo = Some(i);
                        }
                        Err(m) => { e.estado.clear(); error = Some(m); }
                    }
                }
                _ => {}
            }
        }
    });
    if let Some(i) = nuevo { aplicar(h, i); }
    if let Some(m) = error { mensaje(h, &m); }
    repintar(h);
}

unsafe fn elegir_archivo(dueno: Hwnd) -> Option<String> {
    let filtro = wide("Videos y GIF\0*.mp4;*.webm;*.mkv;*.mov;*.avi;*.gif\0Todos los archivos\0*.*\0");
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
        if EXPLORANDO.get() { cambiar_pestana(h, false); }
        con(|e| e.sel = Some(i));
        aplicar(h, i);
    }
}

unsafe fn menu_sitios(h: Hwnd) {
    let menu = CreatePopupMenu();
    for (i, (nombre, _)) in PAGINAS.iter().enumerate() {
        AppendMenuW(menu, 0, i + 1, wide(nombre).as_ptr());
    }
    let mut p = [0i32; 2];
    GetCursorPos(&mut p);
    // 0x100 = TPM_RETURNCMD: devuelve la opcion elegida.
    let elegido = TrackPopupMenu(menu, 0x100, p[0], p[1], 0, h, null());
    DestroyMenu(menu);
    if let Some((_, url)) = usize::try_from(elegido - 1).ok().and_then(|i| PAGINAS.get(i)) {
        ShellExecuteW(h, wide("open").as_ptr(), wide(url).as_ptr(), null(), null(), 1);
    }
}

unsafe fn cambiar_pestana(h: Hwnd, explorar: bool) {
    EXPLORANDO.set(explorar);
    con(|e| { e.sel = None; e.scroll = 0; e.estado.clear(); });
    // Al volver a Explorar se repite la ultima busqueda (usa la cache de 24 h).
    acomodar(h);
    if explorar { buscar(h); }
}

unsafe fn accion(h: Hwnd, id: usize) {
    let sel = con(|e| e.sel).flatten();
    match id {
        TAB_MIOS => cambiar_pestana(h, false),
        TAB_EXPLORAR => cambiar_pestana(h, true),
        BUSCAR | ENTER if EXPLORANDO.get() => buscar(h),
        SITIOS => menu_sitios(h),
        AGREGAR => {
            if let Some(ruta) = elegir_archivo(h) {
                con(|e| { e.mios.push(elemento(&ruta)); e.sel = Some(e.mios.len() - 1); guardar(&e.mios); });
                repintar(h);
            }
        }
        QUITAR => {
            con(|e| {
                let Some(i) = e.sel.filter(|&i| i < e.mios.len()) else { return };
                let el = e.mios.remove(i);
                if el.ruta == e.actual { e.fondo = None; }
                // Solo se borran del disco los videos que descargo la app.
                if Path::new(&el.ruta).starts_with(tienda::carpeta("videos")) {
                    let _ = fs::remove_file(&el.ruta);
                }
                e.sel = None;
                guardar(&e.mios);
            });
            repintar(h);
        }
        DETENER => { con(|e| { e.fondo = None; e.estado = "Fondo detenido".into(); }); repintar(h); }
        APLICAR => if let Some(i) = sel {
            if EXPLORANDO.get() { descargar(h, i) } else { aplicar(h, i) }
        },
        ENTER => if let Some(i) = sel { aplicar(h, i) },
        _ => {}
    }
}

unsafe fn punto(l: isize) -> (i32, i32) { ((l & 0xFFFF) as i16 as i32, ((l >> 16) & 0xFFFF) as i16 as i32) }

/// Boton o tarjeta bajo el raton, para repintar solo cuando cambia.
unsafe fn bajo_raton(h: Hwnd, p: (i32, i32)) -> Option<usize> {
    if let Some(b) = botones(h).into_iter().find(|b| dentro(&b.r, p)) { return Some(b.id); }
    let (columnas, w, alto, zona) = rejilla(h);
    if !dentro(&zona, p) { return None; }
    let (dx, dy) = (p.0 - zona.left - px(4), p.1 - zona.top - px(4) + con(|e| e.scroll).unwrap_or(0));
    let (paso_x, paso_y) = (w + px(14), alto + px(14));
    if dx < 0 || dy < 0 || dx / paso_x >= columnas || dx % paso_x >= w || dy % paso_y >= alto { return None; }
    Some(1000 + (dy / paso_y * columnas + dx / paso_x) as usize)
}

unsafe fn clic(h: Hwnd, l: isize, doble: bool) {
    SetFocus(h);
    let p = punto(l);
    if let Some(b) = botones(h).into_iter().find(|b| dentro(&b.r, p)) {
        accion(h, b.id);
        repintar(h);
        return;
    }
    let (columnas, w, alto, zona) = rejilla(h);
    let sel = con(|e| {
        let total = if EXPLORANDO.get() { e.tienda.len() } else { e.mios.len() };
        e.sel = None;
        if dentro(&zona, p) {
            let (dx, dy) = (p.0 - zona.left - px(4), p.1 - zona.top - px(4) + e.scroll);
            let (col, fila) = (dx / (w + px(14)), dy / (alto + px(14)));
            let i = (fila * columnas + col) as usize;
            if dx >= 0 && dy >= 0 && col < columnas && dx % (w + px(14)) < w && dy % (alto + px(14)) < alto && i < total {
                e.sel = Some(i);
            }
        }
        e.sel
    }).flatten();
    repintar(h);
    if doble && sel.is_some() { accion(h, APLICAR); }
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
        AppendMenuW(menu, 0, id, wide(texto).as_ptr());
    }
    let mut p = [0i32; 2];
    GetCursorPos(&mut p);
    SetForegroundWindow(h); // para que el menu se cierre al hacer clic fuera
    let elegido = TrackPopupMenu(menu, 0x100, p[0], p[1], 0, h, null());
    DestroyMenu(menu);
    PostMessageW(h, 0, 0, 0);
    match elegido {
        1 => mostrar_ventana(h),
        2 => accion(h, DETENER),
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
            *datos.add(6) = px(780);
            *datos.add(7) = px(500);
        }
        0x0200 => { // raton encima: resaltar
            let antes = bajo_raton(h, RATON.get());
            RATON.set(punto(l));
            let mut seguir = SeguirRaton { size: mem::size_of::<SeguirRaton>() as u32, flags: 2, hwnd: h, tiempo: 0 };
            TrackMouseEvent(&mut seguir);
            if bajo_raton(h, RATON.get()) != antes { repintar(h); }
        }
        0x02A3 => { RATON.set((-1, -1)); repintar(h); } // el raton salio
        0x0133 => { // WM_CTLCOLOREDIT
            SetTextColor(w as Hwnd, TEXTO);
            SetBkColor(w as Hwnd, CAMPO_FONDO);
            return BROCHA_PANEL.with(|b| *b) as isize;
        }
        // WM_COMMAND: solo clics (aviso 0); se ignoran los avisos del campo de texto.
        0x0111 => if (w >> 16) & 0xFFFF == 0 { accion(h, w & 0xFFFF) },
        0x0113 => { con(|e| if let Some(f) = e.fondo.as_mut() { f.actualizar() }); }
        0x0233 => soltar(h, w as Hwnd), // WM_DROPFILES
        0x0201 => clic(h, l, false),
        0x0203 => clic(h, l, true),
        0x020A => { // rueda del raton
            let delta = ((w >> 16) & 0xFFFF) as i16 as i32;
            con(|e| e.scroll -= delta * px(80) / 120);
            repintar(h);
        }
        WM_AVISO => recibir(h),
        // Cerrar la ventana solo la oculta: el fondo sigue en segundo plano.
        0x0010 => { ShowWindow(h, 0); }
        WM_BANDEJA => match l as u32 {
            0x0202 | 0x0203 => mostrar_ventana(h), // clic izquierdo
            0x0205 => menu_bandeja(h),             // clic derecho
            _ => {}
        },
        // Si el Explorador se reinicia, hay que volver a poner el icono.
        m if m != 0 && m == BARRA_CREADA.get() => bandeja(h, 0),
        0x0002 => { bandeja(h, 2); con(|e| e.fondo = None); PostQuitMessage(0); }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}

pub fn ejecutar() {
    unsafe {
        // Una sola copia: si ya hay una en segundo plano, se muestra esa.
        CreateMutexW(null(), 0, wide("LiveEngine-instancia").as_ptr());
        if GetLastError() == 183 {
            let otra = crate::FindWindowW(wide("LiveEngine").as_ptr(), null());
            if !otra.is_null() { PostMessageW(otra, WM_BANDEJA, 0, 0x0202); }
            return;
        }

        // Imagenes de la interfaz, incluidas dentro del exe.
        let _ = fs::write(carpeta_datos().join("fondo.jpg"), include_bytes!("../assets/fondo.jpg"));
        let _ = fs::write(carpeta_datos().join("icono.png"), include_bytes!("../assets/icono.png"));

        let mut token = 0usize;
        let entrada = GdiInput { version: 1, debug: null(), no_thread: 0, no_codecs: 0 };
        GdiplusStartup(&mut token, &entrada, null_mut());

        let (tx, rx) = mpsc::channel();
        ESTADO.set(Some(Estado {
            mios: cargar_biblioteca(), tienda: Vec::new(),
            sel: None, scroll: 0, estado: String::new(), fondo: None, actual: String::new(),
            descargando: false, busqueda: 0, imagenes: HashMap::new(), tx, rx,
        }));
        ESCALA.set(GetDpiForSystem() as i32);
        let fuente = CreateFontW(-px(14), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr());
        FUENTE.set(fuente as usize);

        let instancia = GetModuleHandleW(null());
        let clase = wide("LiveEngine");
        let wc = WndClass {
            style: 0x000B, // redibujar al cambiar tamano + doble clic
            proc_: procedimiento, cls_extra: 0, wnd_extra: 0, instance: instancia,
            icon: LoadIconW(instancia, 1), cursor: LoadCursorW(null_mut(), 32512), brush: null_mut(),
            menu: null(), name: clase.as_ptr(),
        };
        RegisterClassW(&wc);
        // WS_OVERLAPPEDWINDOW (con maximizar) | WS_VISIBLE | WS_CLIPCHILDREN
        let ventana = CreateWindowExW(0, clase.as_ptr(), wide("LiveEngine").as_ptr(),
            0x12CF_0000, 80, 60, px(980), px(620), null_mut(), 0, instancia, null());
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
