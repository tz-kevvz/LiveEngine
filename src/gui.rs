//! Interfaz con controles nativos de Windows, sin librerias externas.
use crate::{carpeta_datos, wide, Fondo, Hwnd, Rect};
use std::{cell::RefCell, ffi::c_void, fs, mem, ptr::{null, null_mut}};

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
struct DrawItem {
    ctl_type: u32, ctl_id: u32, item_id: u32, action: u32, state: u32,
    hwnd: Hwnd, hdc: Hwnd, rect: Rect, data: usize,
}

// Colores en formato 0x00BBGGRR.
const FONDO: u32 = 0x0014_1111;
const PANEL: u32 = 0x001F_1A1A;
const BOTON: u32 = 0x002E_2727;
const ACENTO: u32 = 0x00F1_6663;
const TEXTO: u32 = 0x00EE_E8E8;

#[link(name = "user32")]
extern "system" {
    fn FillRect(hdc: Hwnd, r: *const Rect, brush: Hwnd) -> i32;
    fn DrawTextW(hdc: Hwnd, text: *const u16, len: i32, r: *mut Rect, format: u32) -> i32;
    fn GetWindowTextW(h: Hwnd, buf: *mut u16, max: i32) -> i32;
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32,
        w: i32, h: i32, parent: Hwnd, menu: usize, instance: Hwnd, param: *const c_void) -> Hwnd;
    fn DefWindowProcW(h: Hwnd, msg: u32, w: usize, l: isize) -> isize;
    fn GetMessageW(m: *mut Msg, h: Hwnd, min: u32, max: u32) -> i32;
    fn IsDialogMessageW(h: Hwnd, m: *mut Msg) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn SendMessageW(h: Hwnd, msg: u32, w: usize, l: isize) -> isize;
    fn SetTimer(h: Hwnd, id: usize, ms: u32, f: *const c_void) -> usize;
    fn LoadCursorW(instance: Hwnd, name: usize) -> Hwnd;
    fn MessageBoxW(h: Hwnd, text: *const u16, title: *const u16, kind: u32) -> i32;
    fn GetDpiForSystem() -> u32;
}
#[link(name = "kernel32")]
extern "system" { fn GetModuleHandleW(name: *const u16) -> Hwnd; }
#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> Hwnd;
    fn DeleteObject(o: Hwnd) -> i32;
    fn SetBkMode(hdc: Hwnd, mode: i32) -> i32;
    fn SetBkColor(hdc: Hwnd, color: u32) -> u32;
    fn SetTextColor(hdc: Hwnd, color: u32) -> u32;
    fn CreateFontW(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, under: u32,
        strike: u32, charset: u32, out: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> Hwnd;
}
#[link(name = "dwmapi")]
extern "system" { fn DwmSetWindowAttribute(h: Hwnd, attr: u32, value: *const c_void, size: u32) -> i32; }
#[link(name = "uxtheme")]
extern "system" { fn SetWindowTheme(h: Hwnd, app: *const u16, ids: *const u16) -> i32; }
#[link(name = "comdlg32")]
extern "system" { fn GetOpenFileNameW(o: *mut OpenFileName) -> i32; }

const WM_DESTROY: u32 = 0x0002;
const WM_SETFONT: u32 = 0x0030;
const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const LB_ADDSTRING: u32 = 0x0180;
const LB_DELETESTRING: u32 = 0x0182;
const LB_SETCURSEL: u32 = 0x0186;
const LB_GETCURSEL: u32 = 0x0188;
const HIJO: u32 = 0x5001_0000; // WS_CHILD | WS_VISIBLE | WS_TABSTOP

const LISTA: usize = 100;
const AGREGAR: usize = 101;
const APLICAR: usize = 102;
const DETENER: usize = 103;
const QUITAR: usize = 104;

#[derive(Default)]
struct Estado { lista: usize, rutas: Vec<String>, fondo: Option<Fondo> }

thread_local!(static ESTADO: RefCell<Estado> = RefCell::new(Estado::default()));

fn archivo_lista() -> std::path::PathBuf { carpeta_datos().join("lista.txt") }

fn guardar(rutas: &[String]) { let _ = fs::write(archivo_lista(), rutas.join("\n")); }

unsafe fn mostrar(lista: usize, ruta: &str) {
    let nombre = ruta.rsplit(['\\', '/']).next().unwrap_or(ruta);
    SendMessageW(lista as Hwnd, LB_ADDSTRING, 0, wide(nombre).as_ptr() as isize);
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

unsafe fn accion(ventana: Hwnd, id: usize, aviso: u32) {
    // El dialogo procesa mensajes: se abre sin tener el estado prestado.
    if id == AGREGAR {
        if let Some(ruta) = elegir_archivo(ventana) {
            ESTADO.with_borrow_mut(|e| {
                mostrar(e.lista, &ruta);
                e.rutas.push(ruta);
                SendMessageW(e.lista as Hwnd, LB_SETCURSEL, e.rutas.len() - 1, 0);
                guardar(&e.rutas);
            });
        }
        return;
    }
    let error = ESTADO.with_borrow_mut(|e| {
        let i = SendMessageW(e.lista as Hwnd, LB_GETCURSEL, 0, 0);
        let elegido = usize::try_from(i).ok().filter(|&i| i < e.rutas.len());
        match (id, elegido) {
            (APLICAR, Some(i)) | (LISTA, Some(i)) if id == APLICAR || aviso == 2 => {
                e.fondo = None; // cierra el anterior antes de abrir otro
                match Fondo::nuevo(&e.rutas[i]) {
                    Ok(f) => e.fondo = Some(f),
                    Err(m) => return Some(m),
                }
            }
            (DETENER, _) => e.fondo = None,
            (QUITAR, Some(i)) => {
                e.rutas.remove(i);
                SendMessageW(e.lista as Hwnd, LB_DELETESTRING, i, 0);
                guardar(&e.rutas);
            }
            _ => {}
        }
        None
    });
    if let Some(m) = error {
        MessageBoxW(ventana, wide(&m).as_ptr(), wide("LiveEngine").as_ptr(), 0x10);
    }
}

thread_local!(static BROCHA_PANEL: Hwnd = unsafe { CreateSolidBrush(PANEL) });

unsafe fn dibujar_boton(d: &DrawItem) {
    let principal = d.ctl_id as usize == APLICAR;
    let presionado = d.state & 1 != 0;
    let color = match (principal, presionado) {
        (_, true) => PANEL,
        (true, false) => ACENTO,
        (false, false) => BOTON,
    };
    let brocha = CreateSolidBrush(color);
    let mut r = Rect { left: d.rect.left, top: d.rect.top, right: d.rect.right, bottom: d.rect.bottom };
    FillRect(d.hdc, &r, brocha);
    DeleteObject(brocha);
    let mut texto = [0u16; 32];
    GetWindowTextW(d.hwnd, texto.as_mut_ptr(), 32);
    SetBkMode(d.hdc, 1);
    SetTextColor(d.hdc, TEXTO);
    DrawTextW(d.hdc, texto.as_ptr(), -1, &mut r, 0x25); // centrado, una linea
}

unsafe extern "system" fn procedimiento(h: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_COMMAND => accion(h, w & 0xFFFF, ((w >> 16) & 0xFFFF) as u32),
        WM_TIMER => ESTADO.with(|e| {
            if let Ok(mut e) = e.try_borrow_mut() {
                if let Some(f) = e.fondo.as_mut() { f.actualizar(); }
            }
        }),
        0x002B => { // WM_DRAWITEM: botones planos
            dibujar_boton(&*(l as *const DrawItem));
            return 1;
        }
        0x0134 => { // WM_CTLCOLORLISTBOX
            SetTextColor(w as Hwnd, TEXTO);
            SetBkColor(w as Hwnd, PANEL);
            return BROCHA_PANEL.with(|b| *b) as isize;
        }
        WM_DESTROY => {
            ESTADO.with_borrow_mut(|e| e.fondo = None);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}

pub fn ejecutar() {
    unsafe {
        let instancia = GetModuleHandleW(null());
        let clase = wide("LiveEngine");
        let wc = WndClass {
            style: 0, proc_: procedimiento, cls_extra: 0, wnd_extra: 0, instance: instancia,
            icon: null_mut(), cursor: LoadCursorW(null_mut(), 32512), brush: CreateSolidBrush(FONDO),
            menu: null(), name: clase.as_ptr(),
        };
        RegisterClassW(&wc);
        let dpi = GetDpiForSystem() as i32;
        let px = |v: i32| v * dpi / 96;
        let ventana = CreateWindowExW(0, clase.as_ptr(), wide("LiveEngine").as_ptr(),
            0x10CA_0000, 100, 100, px(480), px(360), null_mut(), 0, instancia, null());

        let oscuro: i32 = 1; // barra de titulo oscura
        DwmSetWindowAttribute(ventana, 20, &oscuro as *const i32 as *const c_void, 4);
        let fuente = CreateFontW(-px(14), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr());

        let control = |tipo: &str, texto: &str, estilo: u32, id: usize, x, y, w, h| {
            let c = CreateWindowExW(0, wide(tipo).as_ptr(), wide(texto).as_ptr(), HIJO | estilo,
                px(x), px(y), px(w), px(h), ventana, id, instancia, null());
            SendMessageW(c, WM_SETFONT, fuente as usize, 1);
            c
        };
        // WS_VSCROLL | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT
        let hwnd_lista = control("LISTBOX", "", 0x0020_0101, LISTA, 16, 16, 432, 244);
        SendMessageW(hwnd_lista, 0x01A0, 0, px(28) as isize); // alto de cada fila
        SetWindowTheme(hwnd_lista, wide("DarkMode_Explorer").as_ptr(), null());
        // 0xB = BS_OWNERDRAW: los dibuja dibujar_boton.
        control("BUTTON", "+ Agregar", 0xB, AGREGAR, 16, 276, 102, 34);
        control("BUTTON", "Quitar", 0xB, QUITAR, 126, 276, 80, 34);
        control("BUTTON", "Detener", 0xB, DETENER, 258, 276, 80, 34);
        control("BUTTON", "Aplicar", 0xB, APLICAR, 346, 276, 102, 34);
        let lista = hwnd_lista as usize;

        let rutas: Vec<String> = fs::read_to_string(archivo_lista()).unwrap_or_default()
            .lines().filter(|l| !l.is_empty()).map(String::from).collect();
        for r in &rutas { mostrar(lista, r); }
        ESTADO.with_borrow_mut(|e| { e.lista = lista; e.rutas = rutas; });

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
