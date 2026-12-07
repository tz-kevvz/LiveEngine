//! Como se ve el widget: cada diseno convierte los apartados activos en piezas para dibujar.
//! Sin nada de Windows, para poder probarlo. Las medidas son al 100 %.
use crate::letras;

pub const NOMBRES: [&str; 5] = ["Trazos", "Clasico", "Reloj", "Lateral", "Tarjeta"];

/// Apartados activos; None = no se muestra.
#[derive(Default, Clone)]
pub struct Partes { pub dia: Option<String>, pub fecha: Option<String>, pub hora: Option<String>, pub saludo: Option<String> }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fuente { Condensada, Fina }

#[derive(Debug)]
pub enum Pieza {
    Texto { texto: String, x: i32, y: i32, w: i32, h: i32, tam: i32, fuente: Fuente, negrita: bool, centrado: bool },
    /// Linea de varios puntos, con el color elegido.
    Trazo { puntos: Vec<(f32, f32)>, grosor: f32 },
    /// Rectangulo del color elegido.
    Barra { x: i32, y: i32, w: i32, h: i32 },
    /// Fondo oscuro translucido con esquinas redondeadas.
    Panel { x: i32, y: i32, w: i32, h: i32, radio: i32 },
}

pub struct Dibujo { pub ancho: i32, pub alto: i32, pub piezas: Vec<Pieza> }

/// Apila textos de arriba hacia abajo.
struct Pila { x: i32, w: i32, y: i32, centrado: bool, piezas: Vec<Pieza> }

impl Pila {
    fn texto(&mut self, t: &str, tam: i32, fuente: Fuente, negrita: bool, despues: i32) {
        let h = tam * 3 / 2;
        self.piezas.push(Pieza::Texto { texto: t.to_string(), x: self.x, y: self.y, w: self.w, h, tam, fuente,
            negrita, centrado: self.centrado });
        self.y += h + despues;
    }
}

/// Nombre del dia con el alfabeto propio, centrado en `ancho`.
fn dia_en_trazos(dia: &str, ancho: i32, y: i32, piezas: &mut Vec<Pieza>) {
    const W: f32 = 50.0;
    const H: f32 = 64.0;
    const HUECO: f32 = 40.0;
    let n = dia.chars().count() as f32;
    let mut x = (ancho as f32 - n * W - (n - 1.0).max(0.0) * HUECO) / 2.0;
    let y = y as f32;
    for c in dia.chars() {
        let (base, tilde) = letras::base(c);
        for trazo in letras::glifo(base).unwrap_or(&[]) {
            let puntos = trazo.iter().map(|&(px, py)| (x + px as f32 * W / 10.0, y + py as f32 * H / 12.0)).collect();
            piezas.push(Pieza::Trazo { puntos, grosor: 4.5 });
        }
        if tilde {
            piezas.push(Pieza::Trazo { puntos: vec![(x + W * 0.4, y - 8.0), (x + W * 0.75, y - 19.0)], grosor: 4.5 });
        }
        x += W + HUECO;
    }
}

/// None si no hay ningun apartado activo.
pub fn componer(diseno: usize, p: &Partes) -> Option<Dibujo> {
    if p.dia.is_none() && p.fecha.is_none() && p.hora.is_none() && p.saludo.is_none() { return None; }
    use Fuente::*;
    let guiones = p.hora.as_ref().map(|h| format!("- {h} -"));
    let (ancho, mut pila, margen) = match diseno {
        3 => (640, Pila { x: 28, w: 612, y: 10, centrado: false, piezas: Vec::new() }, 10),
        4 => (560, Pila { x: 20, w: 520, y: 22, centrado: true, piezas: Vec::new() }, 22),
        _ => (820, Pila { x: 0, w: 820, y: 8, centrado: true, piezas: Vec::new() }, 8),
    };
    match diseno {
        // Reloj grande.
        2 => {
            if let Some(h) = &p.hora { pila.texto(h, 120, Fina, false, 0); }
            if let Some(d) = &p.dia { pila.texto(d, 34, Condensada, true, 2); }
            if let Some(f) = &p.fecha { pila.texto(f, 20, Condensada, false, 10); }
            if let Some(s) = &p.saludo { pila.texto(s, 26, Fina, false, 4); }
        }
        // Lateral: alineado a la izquierda con una barra.
        3 => {
            if let Some(s) = &p.saludo { pila.texto(s, 24, Fina, false, 4); }
            if let Some(d) = &p.dia { pila.texto(d, 54, Condensada, true, 0); }
            if let Some(f) = &p.fecha { pila.texto(f, 24, Condensada, false, 4); }
            if let Some(h) = &p.hora { pila.texto(h, 40, Fina, false, 0); }
            let alto = pila.y - 20;
            pila.piezas.push(Pieza::Barra { x: 8, y: 14, w: 5, h: alto });
        }
        // Tarjeta translucida.
        4 => {
            if let Some(s) = &p.saludo { pila.texto(s, 22, Fina, false, 4); }
            if let Some(h) = &p.hora { pila.texto(h, 72, Fina, false, 2); }
            if let Some(d) = &p.dia { pila.texto(d, 28, Condensada, true, 0); }
            if let Some(f) = &p.fecha { pila.texto(f, 18, Condensada, false, 0); }
            pila.piezas.insert(0, Pieza::Panel { x: 0, y: 0, w: ancho, h: pila.y + margen, radio: 28 });
        }
        // 0 = Trazos y 1 = Clasico comparten la distribucion.
        _ => {
            if let Some(d) = &p.dia {
                if diseno == 1 {
                    pila.texto(d, 68, Condensada, false, 0);
                } else {
                    dia_en_trazos(d, ancho, pila.y + 20, &mut pila.piezas);
                    pila.y += 106;
                }
            }
            if let Some(f) = &p.fecha { pila.texto(f, 24, Condensada, true, 4); }
            if let Some(h) = &guiones { pila.texto(h, 20, Condensada, false, 4); }
            if let Some(s) = &p.saludo {
                pila.y += 10;
                pila.texto(s, if diseno == 1 { 36 } else { 30 }, if diseno == 1 { Condensada } else { Fina }, false, 0);
            }
        }
    }
    Some(Dibujo { ancho, alto: pila.y + margen, piezas: pila.piezas })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn todo() -> Partes {
        Partes { dia: Some("MIÉRCOLES".into()), fecha: Some("05 DICIEMBRE, 2026.".into()),
            hora: Some("12:00 p. m.".into()), saludo: Some("Buenas tardes, Ana!".into()) }
    }
    #[test]
    fn todo_cabe_en_la_ventana() {
        let solo_hora = Partes { hora: todo().hora, ..Default::default() };
        for diseno in 0..NOMBRES.len() {
            for partes in [todo(), solo_hora.clone()] {
                let d = componer(diseno, &partes).unwrap();
                for pieza in &d.piezas {
                    match pieza {
                        Pieza::Texto { x, y, w, h, .. } | Pieza::Barra { x, y, w, h } | Pieza::Panel { x, y, w, h, .. } =>
                            assert!(*x >= 0 && *y >= 0 && x + w <= d.ancho && y + h <= d.alto, "{diseno}: {pieza:?}"),
                        Pieza::Trazo { puntos, .. } => for &(x, y) in puntos {
                            assert!(x >= 0.0 && y >= 0.0 && x <= d.ancho as f32 && y <= d.alto as f32, "{diseno}: {x},{y}");
                        },
                    }
                }
            }
        }
    }
    #[test]
    fn sin_apartados_no_hay_widget() {
        assert!(componer(0, &Partes::default()).is_none());
    }
}
