//! Fondo interactivo "Aura musical": manchas de luz con los colores de la portada de lo que suena, que
//! laten con el sonido. Reemplaza al video mientras esta activo.
//!
//! La ventana vive en su propio hilo (con su bucle de mensajes) como hija del fondo del escritorio, igual
//! que mpv, para que si la app se ocupa el Explorador no quede esperando. El dibujo esta en motor_aura.rs.
use crate::{audio, gui::Msg, motor_aura::Mundo, musica, wide, Hwnd, Rect};
use std::{cell::{Cell, RefCell}, ffi::c_void, mem, ptr::{null, null_mut},
    sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, mpsc}, thread, time::{Duration, Instant}};

type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
struct Clase {
    style: u32, proc_: WndProc, cls_extra: i32, wnd_extra: i32, instance: Hwnd,
    icon: Hwnd, cursor: Hwnd, brush: Hwnd, menu: *const u16, name: *const u16,
}
#[repr(C)]
struct Info { size: u32, width: i32, height: i32, planes: u16, bits: u16, compression: u32,
    image: u32, xppm: i32, yppm: i32, used: u32, important: u32 }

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
    fn GetMessageW(m: *mut Msg, h: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(h: Hwnd, msg: u32, w: usize, l: isize) -> i32;
    fn SetTimer(h: Hwnd, id: usize, ms: u32, f: *const c_void) -> usize;
    fn GetClientRect(h: Hwnd, r: *mut Rect) -> i32;
    fn GetParent(h: Hwnd) -> Hwnd;
    fn MoveWindow(h: Hwnd, x: i32, y: i32, w: i32, hh: i32, repintar: i32) -> i32;
    fn GetDC(h: Hwnd) -> Hwnd;
    fn ReleaseDC(h: Hwnd, dc: Hwnd) -> i32;
    fn ValidateRect(h: Hwnd, r: *const Rect) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn SetStretchBltMode(dc: Hwnd, modo: i32) -> i32;
    fn StretchDIBits(dc: Hwnd, xd: i32, yd: i32, wd: i32, hd: i32, xs: i32, ys: i32, ws: i32, hs: i32,
        bits: *const c_void, info: *const Info, uso: u32, rop: u32) -> i32;
}

/// Ventana del aura (0 = no hay). Se puede mirar desde cualquier hilo.
static VENTANA: AtomicUsize = AtomicUsize::new(0);
static PAUSADO: AtomicBool = AtomicBool::new(false);

// Estado del hilo de la ventana.
thread_local! {
    static MUNDO: RefCell<Mundo> = RefCell::new(Mundo::nuevo());
    static BUFER: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    /// Ancho y alto de la ventana, ancho y alto del dibujo (mas chico: se estira).
    static TAM: Cell<[i32; 4]> = const { Cell::new([0; 4]) };
    static ULTIMO: Cell<Option<Instant>> = const { Cell::new(None) };
    static CUENTA: Cell<u32> = const { Cell::new(0) };
}

/// Si el aura esta en pantalla.
pub fn viva() -> bool {
    let v = VENTANA.load(Ordering::Relaxed);
    v != 0 && unsafe { IsWindow(v as Hwnd) != 0 }
}

/// Pausa el dibujo (por ejemplo cuando una app lo tapa).
pub fn pausar(si: bool) { PAUSADO.store(si, Ordering::Relaxed); }

/// Pone el aura en el escritorio. Si ya esta, no hace nada.
pub fn iniciar() -> Result<(), String> {
    if viva() { audio::pedir(audio::AURA, true); return Ok(()); }
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || hilo(tx));
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => { audio::pedir(audio::AURA, true); Ok(()) }
        Ok(Err(e)) => Err(e),
        Err(_) => Err("la ventana del aura no respondio".into()),
    }
}

/// Quita el aura del escritorio.
pub fn detener() {
    audio::pedir(audio::AURA, false);
    let v = VENTANA.swap(0, Ordering::Relaxed);
    if v != 0 { unsafe { PostMessageW(v as Hwnd, 0x0010, 0, 0); } } // WM_CLOSE
}

fn hilo(aviso: mpsc::Sender<Result<(), String>>) {
    unsafe {
        let ventana = match crear() {
            Ok(v) => v,
            Err(e) => { let _ = aviso.send(Err(e)); return; }
        };
        VENTANA.store(ventana as usize, Ordering::Relaxed);
        let _ = aviso.send(Ok(()));
        let mut m: Msg = mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        // Si Windows cerro la ventana (por ejemplo, se reinicio el Explorador), se anota que ya no hay.
        let _ = VENTANA.compare_exchange(ventana as usize, 0, Ordering::Relaxed, Ordering::Relaxed);
    }
}

unsafe fn crear() -> Result<Hwnd, String> {
    let padre = crate::ventana_fondo().ok_or_else(|| "no encuentro la ventana del escritorio".to_string())?;
    let mut r = Rect::default();
    GetClientRect(padre, &mut r);
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w < 64 || h < 64 { return Err("la ventana del escritorio no tiene tamano".into()); }

    let instancia = GetModuleHandleW(null());
    let clase = wide("LiveEngineAura");
    let c = Clase { style: 0, proc_: procedimiento, cls_extra: 0, wnd_extra: 0, instance: instancia,
        icon: null_mut(), cursor: null_mut(), brush: null_mut(), menu: null(), name: clase.as_ptr() };
    RegisterClassW(&c); // si ya existe, no pasa nada
    // WS_CHILD | WS_VISIBLE, hija del fondo del escritorio.
    let ventana = CreateWindowExW(0, clase.as_ptr(), wide("Aura").as_ptr(), 0x5000_0000, 0, 0, w, h, padre, 0,
        instancia, null());
    if ventana.is_null() { return Err("no se pudo crear la ventana del aura".into()); }
    medir(w, h);
    ULTIMO.set(None);
    SetTimer(ventana, 1, 40, null()); // 25 cuadros por segundo
    Ok(ventana)
}

/// Dibujo de a lo mas 960 de ancho: se estira a la pantalla, que para manchas suaves no se nota.
fn medir(w: i32, h: i32) {
    let aw = (w / 2).clamp(64, 960);
    let ah = ((aw as i64 * h as i64 / w.max(1) as i64) as i32).max(36);
    TAM.set([w, h, aw, ah]);
}

unsafe extern "system" fn procedimiento(h: Hwnd, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        0x0113 => { tic(h); return 0; } // WM_TIMER
        0x0014 => return 1,             // sin borrado de fondo
        0x000F => { ValidateRect(h, null()); dibujar(h); return 0; } // WM_PAINT
        0x0010 => { DestroyWindow(h); return 0; } // WM_CLOSE
        0x0002 => { PostQuitMessage(0); return 0; } // WM_DESTROY
        _ => {}
    }
    DefWindowProcW(h, msg, w, l)
}

/// Un cuadro de la animacion.
unsafe fn tic(h: Hwnd) {
    if PAUSADO.load(Ordering::Relaxed) { ULTIMO.set(None); return; }
    let ahora = Instant::now();
    let dt = ULTIMO.replace(Some(ahora)).map_or(0.04, |u| ahora.duration_since(u).as_secs_f32()).min(0.1);
    let n = CUENTA.get().wrapping_add(1);
    CUENTA.set(n);
    if n % 50 == 0 { ajustar(h); } // cada 2 s mira si cambio el tamano del escritorio
    let [_, _, aw, ah] = TAM.get();
    if aw <= 0 || ah <= 0 { return; }

    let escena = musica::escena();
    let pico = audio::pico();
    MUNDO.with_borrow_mut(|m| {
        m.paso(dt, escena.hay, escena.sonando, escena.colores, pico);
        BUFER.with_borrow_mut(|b| {
            b.resize((aw * ah) as usize, 0);
            m.pintar(b, aw as usize, ah as usize);
        });
    });
    dibujar(h);
}

/// Si el escritorio cambio de tamano (resolucion, pantallas), la ventana lo sigue.
unsafe fn ajustar(h: Hwnd) {
    let padre = GetParent(h);
    if padre.is_null() { return; }
    let mut r = Rect::default();
    GetClientRect(padre, &mut r);
    let (w, alto) = (r.right - r.left, r.bottom - r.top);
    let [ancho, hh, ..] = TAM.get();
    if w >= 64 && alto >= 64 && (w != ancho || alto != hh) {
        MoveWindow(h, 0, 0, w, alto, 0);
        medir(w, alto);
    }
}

unsafe fn dibujar(h: Hwnd) {
    let [w, alto, aw, ah] = TAM.get();
    BUFER.with_borrow(|b| {
        if aw <= 0 || ah <= 0 || b.len() < (aw * ah) as usize { return; }
        let dc = GetDC(h);
        if dc.is_null() { return; }
        SetStretchBltMode(dc, 4); // HALFTONE: estirado suave
        let info = Info { size: 40, width: aw, height: -ah, planes: 1, bits: 32, compression: 0, image: 0,
            xppm: 0, yppm: 0, used: 0, important: 0 };
        StretchDIBits(dc, 0, 0, w, alto, 0, 0, aw, ah, b.as_ptr().cast(), &info, 0, 0x00CC_0020);
        ReleaseDC(h, dc);
    });
}
