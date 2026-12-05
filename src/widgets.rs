//! Widgets de escritorio: ventanas transparentes dibujadas con GDI+.
use crate::{config::Config, texto::{self, Momento}, wide, Hwnd};
use std::{cell::RefCell, ffi::c_void, mem, ptr::{null, null_mut}};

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
#[derive(Default)]
struct Hora { anio: u16, mes: u16, dia_semana: u16, dia: u16, hora: u16, minuto: u16, segundo: u16, ms: u16 }

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(h: *mut Hora);
    fn GetModuleHandleW(name: *const u16) -> Hwnd;
}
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
    fn SetWindowLongPtrW(h: Hwnd, i: i32, v: isize) -> isize;
    fn GetWindowRect(h: Hwnd, r: *mut crate::Rect) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn GetDpiForSystem() -> u32;
    fn GetDC(h: Hwnd) -> Hwnd;
    fn ReleaseDC(h: Hwnd, dc: Hwnd) -> i32;
    fn LoadCursorW(instance: Hwnd, name: usize) -> Hwnd;
    fn UpdateLayeredWindow(h: Hwnd, destino: Hwnd, pos: *const [i32; 2], tam: *const [i32; 2], origen: Hwnd,
        pos_origen: *const [i32; 2], clave: u32, mezcla: *const Mezcla, flags: u32) -> i32;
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
    fn GdipGetImageGraphicsContext(img: Hwnd, g: *mut Hwnd) -> i32;
    fn GdipDisposeImage(img: Hwnd) -> i32;
    fn GdipDeleteGraphics(g: Hwnd) -> i32;
    fn GdipSetTextRenderingHint(g: Hwnd, modo: i32) -> i32;
    fn GdipCreateFontFamilyFromName(nombre: *const u16, coleccion: Hwnd, f: *mut Hwnd) -> i32;
    fn GdipDeleteFontFamily(f: Hwnd) -> i32;
    fn GdipCreateFont(familia: Hwnd, tam: f32, estilo: i32, unidad: i32, f: *mut Hwnd) -> i32;
    fn GdipDeleteFont(f: Hwnd) -> i32;
    fn GdipCreateStringFormat(flags: i32, idioma: u16, f: *mut Hwnd) -> i32;
    fn GdipSetStringFormatAlign(f: Hwnd, a: i32) -> i32;
    fn GdipDeleteStringFormat(f: Hwnd) -> i32;
    fn GdipDrawString(g: Hwnd, t: *const u16, n: i32, fuente: Hwnd, caja: *const Caja, formato: Hwnd, b: Hwnd) -> i32;
    fn GdipCreateSolidFill(argb: u32, b: *mut Hwnd) -> i32;
    fn GdipDeleteBrush(b: Hwnd) -> i32;
    fn GdipFillRectangleI(g: Hwnd, b: Hwnd, x: i32, y: i32, w: i32, h: i32) -> i32;
}

pub const RELOJ: usize = 0;
pub const SALUDO: usize = 1;
const COLORES: [u32; 3] = [0xFFFF_FFFF, 0xFF67_E8F9, 0xFFF9_A8D4];
const TAMANOS: [i32; 3] = [75, 100, 135]; // porcentaje

#[derive(Default)]
struct Widget { ventana: usize, firma: String }

thread_local! {
    static WIDGETS: RefCell<[Widget; 2]> = RefCell::new(Default::default());
    /// Posicion nueva tras arrastrar: (widget, x, y).
    static MOVIDOS: RefCell<Vec<(usize, i32, i32)>> = const { RefCell::new(Vec::new()) };
    static EDITANDO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn movidos() -> Vec<(usize, i32, i32)> { MOVIDOS.with_borrow_mut(mem::take) }

unsafe extern "system" fn procedimiento(h: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        // En modo edicion toda la superficie sirve para arrastrar (HTCAPTION).
        0x0084 if EDITANDO.get() => return 2,
        // Fuera de edicion nunca sube por encima de otras ventanas.
        0x0046 if !EDITANDO.get() => {
            let p = &mut *(l as *mut PosVentana);
            if p.flags & 0x0004 == 0 { p.despues = 1 as Hwnd; } // HWND_BOTTOM
        }
        0x0232 => { // termino de arrastrar
            let mut r = crate::Rect::default();
            GetWindowRect(h, &mut r);
            let i = WIDGETS.with_borrow(|ws| ws.iter().position(|x| x.ventana == h as usize));
            if let Some(i) = i { MOVIDOS.with_borrow_mut(|m| m.push((i, r.left, r.top))); }
        }
        _ => {}
    }
    DefWindowProcW(h, msg, w, l)
}

unsafe fn crear(x: i32, y: i32, ancho: i32, alto: i32) -> Hwnd {
    let instancia = GetModuleHandleW(null());
    let clase = wide("LiveEngineWidget");
    let c = Clase { style: 0, proc_: procedimiento, cls_extra: 0, wnd_extra: 0, instance: instancia,
        icon: null_mut(), cursor: LoadCursorW(null_mut(), 32646), brush: null_mut(), menu: null(),
        name: clase.as_ptr() };
    RegisterClassW(&c); // si ya existe, no pasa nada
    // Propiedad del escritorio (Progman): asi "Mostrar escritorio" no la esconde.
    let escritorio = crate::FindWindowW(wide("Progman").as_ptr(), null());
    // LAYERED | TOOLWINDOW | NOACTIVATE, ventana WS_POPUP.
    CreateWindowExW(0x0808_0080, clase.as_ptr(), wide("Widget").as_ptr(), 0x8000_0000,
        x, y, ancho, alto, escritorio, 0, instancia, null())
}

struct Linea { texto: String, y: i32, alto: i32, tam: i32, negrita: bool }

unsafe fn pintar(h: Hwnd, ancho: i32, alto: i32, lineas: &[Linea], color: u32, editando: bool) {
    let pantalla = GetDC(null_mut());
    let dc = CreateCompatibleDC(pantalla);
    let info = Cabecera { size: 40, width: ancho, height: -alto, planes: 1, bits: 32, compression: 0,
        image: 0, xppm: 0, yppm: 0, used: 0, important: 0, colores: [0] };
    let mut bits = null_mut();
    let dib = CreateDIBSection(pantalla, &info, 0, &mut bits, null_mut(), 0);
    if dib.is_null() { DeleteDC(dc); ReleaseDC(null_mut(), pantalla); return; }
    let anterior = SelectObject(dc, dib);

    // Imagen con transparencia premultiplicada sobre la misma memoria.
    let (mut img, mut g) = (null_mut(), null_mut());
    GdipCreateBitmapFromScan0(ancho, alto, ancho * 4, 0x000E_200B, bits, &mut img);
    GdipGetImageGraphicsContext(img, &mut g);
    GdipSetTextRenderingHint(g, 4);

    let relleno = |argb: u32| { let mut b = null_mut(); GdipCreateSolidFill(argb, &mut b); b };
    if editando {
        let (fondo, borde) = (relleno(0x7000_0000), relleno(0xFF22_D3EE));
        GdipFillRectangleI(g, fondo, 0, 0, ancho, alto);
        for (x, y, w, hh) in [(0, 0, ancho, 2), (0, alto - 2, ancho, 2), (0, 0, 2, alto), (ancho - 2, 0, 2, alto)] {
            GdipFillRectangleI(g, borde, x, y, w, hh);
        }
        GdipDeleteBrush(fondo);
        GdipDeleteBrush(borde);
    }

    // Bahnschrift viene con Windows; si no esta, se usa Segoe UI.
    let mut familia = null_mut();
    if GdipCreateFontFamilyFromName(wide("Bahnschrift").as_ptr(), null_mut(), &mut familia) != 0 {
        GdipCreateFontFamilyFromName(wide("Segoe UI").as_ptr(), null_mut(), &mut familia);
    }
    let mut formato = null_mut();
    GdipCreateStringFormat(0x1000, 0, &mut formato); // una sola linea
    GdipSetStringFormatAlign(formato, 1); // centrado
    let (sombra, tinta) = (relleno(0x9000_0000), relleno(color));
    for l in lineas {
        let mut fuente = null_mut();
        GdipCreateFont(familia, l.tam as f32, i32::from(l.negrita), 2, &mut fuente);
        let t = wide(&l.texto);
        for (desfase, brocha) in [(2.0, sombra), (0.0, tinta)] {
            let caja = Caja { x: desfase, y: l.y as f32 + desfase, w: ancho as f32, h: l.alto as f32 };
            GdipDrawString(g, t.as_ptr(), -1, fuente, &caja, formato, brocha);
        }
        GdipDeleteFont(fuente);
    }
    GdipDeleteBrush(sombra);
    GdipDeleteBrush(tinta);
    GdipDeleteStringFormat(formato);
    GdipDeleteFontFamily(familia);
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

/// Crea, redibuja o quita los widgets segun la configuracion. Solo redibuja si algo cambio.
pub fn actualizar(cfg: &Config, editando: bool) {
    let mut t = Hora::default();
    unsafe { GetLocalTime(&mut t); }
    let m = Momento { anio: t.anio, mes: t.mes, dia_semana: t.dia_semana, dia: t.dia, hora: t.hora, minuto: t.minuto };
    EDITANDO.set(editando);

    for i in [RELOJ, SALUDO] {
        let activo = if i == RELOJ { cfg.w_reloj } else { cfg.w_saludo };
        let (mut ventana, firma) = WIDGETS.with_borrow(|w| (w[i].ventana as Hwnd, w[i].firma.clone()));
        unsafe {
            if !activo {
                if !ventana.is_null() {
                    DestroyWindow(ventana);
                    WIDGETS.with_borrow_mut(|w| w[i] = Widget::default());
                }
                continue;
            }
            // Escala segun la pantalla y el tamano elegido.
            let e = |v: i32| v * GetDpiForSystem() as i32 / 96 * TAMANOS[cfg.w_tamano.min(2)] / 100;
            let (ancho, alto, lineas) = if i == RELOJ {
                let (dia, fecha, hora) = texto::reloj(m, cfg.w_24h);
                (e(720), e(180), vec![
                    Linea { texto: dia, y: 0, alto: e(96), tam: e(68), negrita: false },
                    Linea { texto: fecha, y: e(100), alto: e(36), tam: e(24), negrita: true },
                    Linea { texto: format!("- {hora} -"), y: e(140), alto: e(32), tam: e(20), negrita: false },
                ])
            } else {
                (e(720), e(70), vec![
                    Linea { texto: texto::saludo(m.hora, &cfg.nombre), y: e(10), alto: e(56), tam: e(36), negrita: false },
                ])
            };

            // Si el Explorador se reinicio, la ventana ya no existe.
            let nueva = ventana.is_null() || IsWindow(ventana) == 0;
            if nueva {
                let guardada = cfg.w_pos[i];
                let (px, py) = guardada.unwrap_or_else(|| {
                    let x = (GetSystemMetrics(0) - ancho) / 2;
                    (x, GetSystemMetrics(1) / 8 + if i == SALUDO { e(200) } else { 0 })
                });
                // Que no quede fuera de las pantallas conectadas.
                let (vx, vy) = (GetSystemMetrics(76), GetSystemMetrics(77));
                let px = px.min(vx + GetSystemMetrics(78) - 40).max(vx - ancho + 40);
                let py = py.min(vy + GetSystemMetrics(79) - 40).max(vy);
                ventana = crear(px, py, ancho, alto);
                if ventana.is_null() { continue; }
                WIDGETS.with_borrow_mut(|w| w[i] = Widget { ventana: ventana as usize, firma: String::new() });
            }

            let nueva_firma = format!("{}|{editando}|{ancho}|{}",
                lineas.iter().map(|l| l.texto.as_str()).collect::<Vec<_>>().join("|"), cfg.w_color);
            if !nueva && nueva_firma == firma { continue; }
            // Fuera de edicion los clics lo atraviesan (WS_EX_TRANSPARENT).
            SetWindowLongPtrW(ventana, -20, if editando { 0x0808_0080 } else { 0x0808_00A0 });
            pintar(ventana, ancho, alto, &lineas, COLORES[cfg.w_color.min(2)], editando);
            ShowWindow(ventana, 8); // mostrar sin activar
            // Encima de todo mientras se edita; al fondo el resto del tiempo (sin mover ni redimensionar).
            if editando { SetWindowPos(ventana, -1, 0, 0, 0, 0, 0x0013); }
            else {
                SetWindowPos(ventana, -2, 0, 0, 0, 0, 0x0013);
                SetWindowPos(ventana, 1, 0, 0, 0, 0, 0x0013);
            }
            WIDGETS.with_borrow_mut(|w| w[i].firma = nueva_firma);
        }
    }
}

/// Destruye las ventanas (al salir o al restablecer posiciones).
pub fn cerrar() {
    for i in [RELOJ, SALUDO] {
        let v = WIDGETS.with_borrow_mut(|w| mem::take(&mut w[i]).ventana);
        if v != 0 { unsafe { DestroyWindow(v as Hwnd); } }
    }
}
