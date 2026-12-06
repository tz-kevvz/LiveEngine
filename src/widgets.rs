//! Widget de escritorio: una ventana transparente dibujada con GDI+.
use crate::{config::Config, diseno::{self, Fuente, Pieza}, idioma, texto::{self, Momento}, wide, Hwnd};
use std::{cell::RefCell, ffi::c_void, ptr::{null, null_mut}};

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
    fn GdipSetSmoothingMode(g: Hwnd, modo: i32) -> i32;
    fn GdipCreatePen1(argb: u32, ancho: f32, unidad: i32, pluma: *mut Hwnd) -> i32;
    fn GdipSetPenLineJoin(pluma: Hwnd, union: i32) -> i32;
    fn GdipDeletePen(pluma: Hwnd) -> i32;
    fn GdipDrawLines(g: Hwnd, pluma: Hwnd, puntos: *const [f32; 2], n: i32) -> i32;
    fn GdipCreatePath(relleno: i32, p: *mut Hwnd) -> i32;
    fn GdipAddPathArcI(p: Hwnd, x: i32, y: i32, w: i32, h: i32, inicio: f32, giro: f32) -> i32;
    fn GdipClosePathFigure(p: Hwnd) -> i32;
    fn GdipFillPath(g: Hwnd, b: Hwnd, p: Hwnd) -> i32;
    fn GdipDeletePath(p: Hwnd) -> i32;
}

const COLORES: [u32; 3] = [0xFFFF_FFFF, 0xFF67_E8F9, 0xFFF9_A8D4];
const TAMANOS: [i32; 3] = [75, 100, 135]; // porcentaje

thread_local! {
    static VENTANA: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Lo ultimo que se dibujo, para no repintar sin necesidad.
    static FIRMA: RefCell<String> = const { RefCell::new(String::new()) };
    /// Posicion nueva tras arrastrar.
    static MOVIDO: std::cell::Cell<Option<(i32, i32)>> = const { std::cell::Cell::new(None) };
    static EDITANDO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn movido() -> Option<(i32, i32)> { MOVIDO.take() }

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
            MOVIDO.set(Some((r.left, r.top)));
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

unsafe fn pintar(h: Hwnd, ancho: i32, alto: i32, piezas: &[Pieza], escala: f32, color: u32, editando: bool) {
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
    GdipSetSmoothingMode(g, 4);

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

    // Bahnschrift y Segoe UI Light vienen con Windows; si faltan, se usa Segoe UI.
    let familia = |nombre: &str| {
        let mut f = null_mut();
        if GdipCreateFontFamilyFromName(wide(nombre).as_ptr(), null_mut(), &mut f) != 0 {
            GdipCreateFontFamilyFromName(wide("Segoe UI").as_ptr(), null_mut(), &mut f);
        }
        f
    };
    let familias = [familia("Bahnschrift"), familia("Segoe UI Light")];
    let (mut centro, mut izquierda) = (null_mut(), null_mut());
    GdipCreateStringFormat(0x1000, 0, &mut centro); // una sola linea
    GdipSetStringFormatAlign(centro, 1);
    GdipCreateStringFormat(0x1000, 0, &mut izquierda);

    let (sombra, tinta) = (relleno(0x9000_0000), relleno(color));
    let en = |v: i32| (v as f32 * escala).round() as i32;
    for pieza in piezas {
        match pieza {
            Pieza::Texto { texto, x, y, w, h: hh, tam, fuente, negrita, centrado } => {
                let i = match fuente { Fuente::Condensada => 0, Fuente::Fina => 1 };
                let mut letra = null_mut();
                GdipCreateFont(familias[i], *tam as f32 * escala, i32::from(*negrita), 2, &mut letra);
                let t = wide(texto);
                let formato = if *centrado { centro } else { izquierda };
                for (desfase, brocha) in [(2.0, sombra), (0.0, tinta)] {
                    let caja = Caja { x: *x as f32 * escala + desfase, y: *y as f32 * escala + desfase,
                        w: *w as f32 * escala, h: *hh as f32 * escala };
                    GdipDrawString(g, t.as_ptr(), -1, letra, &caja, formato, brocha);
                }
                GdipDeleteFont(letra);
            }
            Pieza::Trazo { puntos, grosor } => {
                for (desfase, argb) in [(2.0, 0x9000_0000), (0.0, color)] {
                    let p: Vec<[f32; 2]> = puntos.iter()
                        .map(|&(x, y)| [x * escala + desfase, y * escala + desfase]).collect();
                    let mut pluma = null_mut();
                    GdipCreatePen1(argb, grosor * escala, 2, &mut pluma);
                    GdipSetPenLineJoin(pluma, 2); // uniones redondeadas
                    GdipDrawLines(g, pluma, p.as_ptr(), p.len() as i32);
                    GdipDeletePen(pluma);
                }
            }
            Pieza::Barra { x, y, w, h: hh } => {
                GdipFillRectangleI(g, tinta, en(*x), en(*y), en(*w), en(*hh));
            }
            Pieza::Panel { x, y, w, h: hh, radio } => {
                let (x, y, w, hh, d) = (en(*x), en(*y), en(*w), en(*hh), en(*radio) * 2);
                let mut p = null_mut();
                GdipCreatePath(0, &mut p);
                GdipAddPathArcI(p, x, y, d, d, 180.0, 90.0);
                GdipAddPathArcI(p, x + w - d - 1, y, d, d, 270.0, 90.0);
                GdipAddPathArcI(p, x + w - d - 1, y + hh - d - 1, d, d, 0.0, 90.0);
                GdipAddPathArcI(p, x, y + hh - d - 1, d, d, 90.0, 90.0);
                GdipClosePathFigure(p);
                let fondo = relleno(0x8000_0000);
                GdipFillPath(g, fondo, p);
                GdipDeleteBrush(fondo);
                GdipDeletePath(p);
            }
        }
    }
    GdipDeleteBrush(sombra);
    GdipDeleteBrush(tinta);
    GdipDeleteStringFormat(centro);
    GdipDeleteStringFormat(izquierda);
    for f in familias { GdipDeleteFontFamily(f); }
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
    let mut t = Hora::default();
    unsafe { GetLocalTime(&mut t); }
    let m = Momento { anio: t.anio, mes: t.mes, dia_semana: t.dia_semana, dia: t.dia, hora: t.hora, minuto: t.minuto };
    EDITANDO.set(editando);

    let ingles = idioma::ingles();
    let (dia, fecha, hora) = texto::reloj(m, cfg.w_24h, ingles);
    let partes = diseno::Partes {
        dia: cfg.w_dia.then_some(dia),
        fecha: cfg.w_fecha.then_some(fecha),
        hora: cfg.w_hora.then_some(hora),
        saludo: cfg.w_saludo.then(|| texto::saludo(m.hora, &cfg.nombre, ingles)),
    };
    let Some(dibujo) = diseno::componer(cfg.w_diseno, &partes).filter(|_| cfg.w_activo) else { return cerrar() };

    unsafe {
        // Escala segun la pantalla y el tamano elegido.
        let escala = GetDpiForSystem() as f32 / 96.0 * TAMANOS[cfg.w_tamano.min(2)] as f32 / 100.0;
        let e = |v: i32| (v as f32 * escala).round() as i32;
        let (ancho, alto) = (e(dibujo.ancho), e(dibujo.alto));

        // Si el Explorador se reinicio, la ventana ya no existe.
        let mut ventana = VENTANA.get() as Hwnd;
        let nueva = ventana.is_null() || IsWindow(ventana) == 0;
        if nueva {
            let (px, py) = cfg.w_pos.unwrap_or_else(|| ((GetSystemMetrics(0) - ancho) / 2, GetSystemMetrics(1) / 8));
            // Que no quede fuera de las pantallas conectadas.
            let (vx, vy) = (GetSystemMetrics(76), GetSystemMetrics(77));
            let px = px.min(vx + GetSystemMetrics(78) - 40).max(vx - ancho + 40);
            let py = py.min(vy + GetSystemMetrics(79) - 40).max(vy);
            ventana = crear(px, py, ancho, alto);
            if ventana.is_null() { return; }
            VENTANA.set(ventana as usize);
        }

        let firma = format!("{}|{:?}|{:?}|{:?}|{:?}|{editando}|{ancho}|{alto}|{}", cfg.w_diseno,
            partes.dia, partes.fecha, partes.hora, partes.saludo, cfg.w_color);
        if !nueva && FIRMA.with_borrow(|f| *f == firma) { return; }
        // Fuera de edicion los clics lo atraviesan (WS_EX_TRANSPARENT).
        SetWindowLongPtrW(ventana, -20, if editando { 0x0808_0080 } else { 0x0808_00A0 });
        pintar(ventana, ancho, alto, &dibujo.piezas, escala, COLORES[cfg.w_color.min(2)], editando);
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

/// Destruye la ventana (al ocultar el widget, salir o restablecer la posicion).
pub fn cerrar() {
    let v = VENTANA.replace(0);
    if v != 0 { unsafe { DestroyWindow(v as Hwnd); } }
}
