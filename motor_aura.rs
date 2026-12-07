//! Motor del fondo "Aura musical": colores de la portada, movimiento y dibujo. No usa nada de Windows,
//! asi que se puede probar aparte (rustc --test src/motor_aura.rs).

/// Color con rojo, verde y azul entre 0 y 1.
pub type Color = [f32; 3];

/// Colores de reposo: lo que se ve cuando no hay portada.
pub const REPOSO: [Color; 3] = [[0.30, 0.35, 0.85], [0.60, 0.25, 0.75], [0.15, 0.60, 0.75]];

pub fn color_de(argb: u32) -> Color {
    [((argb >> 16) & 255) as f32 / 255.0, ((argb >> 8) & 255) as f32 / 255.0, (argb & 255) as f32 / 255.0]
}

// ---------------------------------------------------------------- paleta de la portada

/// (matiz en grados, saturacion, valor) de un color con componentes de 0 a 1.
fn a_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    let h = if d == 0.0 { 0.0 }
        else if mx == r { 60.0 * ((g - b) / d).rem_euclid(6.0) }
        else if mx == g { 60.0 * ((b - r) / d + 2.0) }
        else { 60.0 * ((r - g) / d + 4.0) };
    (h, if mx == 0.0 { 0.0 } else { d / mx }, mx)
}

fn de_hsv(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as u32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x),
        3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    (r + m, g + m, b + m)
}

fn empaquetar(r: f32, g: f32, b: f32) -> u32 {
    let n = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    0xFF00_0000 | n(r) << 16 | n(g) << 8 | n(b)
}

/// Gira el matiz de un color (ARGB) los grados indicados.
pub fn rotar(argb: u32, grados: f32) -> u32 {
    let [r, g, b] = color_de(argb);
    let (h, s, v) = a_hsv(r, g, b);
    let (r, g, b) = de_hsv(h + grados, s, v);
    empaquetar(r, g, b)
}

/// Que nunca quede apagado sobre un fondo oscuro.
fn levantar(r: f32, g: f32, b: f32) -> u32 {
    let mx = r.max(g).max(b);
    let k = if mx > 0.0 && mx < 200.0 { 200.0 / mx } else { 1.0 };
    empaquetar(r * k / 255.0, g * k / 255.0, b * k / 255.0)
}

/// Los tres colores de la portada (pixeles BGRA): el principal que se le pasa y dos mas, de otros matices.
/// Si la imagen no tiene otros colores, se sacan girando el matiz del principal.
pub fn paleta(px: &[u8], principal: u32) -> [u32; 3] {
    let mut cubos = [[0f32; 4]; 12]; // r, g, b, peso por cada 30 grados de matiz
    let mut total = 0f32;
    for c in px.chunks_exact(4) {
        let (bb, gg, rr) = (f32::from(c[0]), f32::from(c[1]), f32::from(c[2]));
        let (mx, mn) = (rr.max(gg).max(bb), rr.min(gg).min(bb));
        if mx < 40.0 || mn > 225.0 { continue; }
        let w = (mx - mn) + 10.0;
        let (h, _, _) = a_hsv(rr, gg, bb);
        let i = (h / 30.0) as usize % 12;
        cubos[i][0] += rr * w; cubos[i][1] += gg * w; cubos[i][2] += bb * w; cubos[i][3] += w;
        total += w;
    }
    let [pr, pg, pb] = color_de(principal);
    let propio = (a_hsv(pr, pg, pb).0 / 30.0) as usize % 12;
    let lejos = |a: usize, b: usize| { let d = (a as i32 - b as i32).rem_euclid(12); d.min(12 - d) >= 2 };

    let mut orden: Vec<usize> = (0..12).filter(|&i| cubos[i][3] > 0.0).collect();
    orden.sort_by(|&a, &b| cubos[b][3].total_cmp(&cubos[a][3]));
    let (mut elegidos, mut usados) = (Vec::new(), vec![propio]);
    for i in orden {
        if elegidos.len() == 2 { break; }
        if cubos[i][3] > total * 0.08 && usados.iter().all(|&u| lejos(i, u)) {
            let w = cubos[i][3];
            elegidos.push(levantar(cubos[i][0] / w, cubos[i][1] / w, cubos[i][2] / w));
            usados.push(i);
        }
    }
    for giro in [40.0, -40.0] {
        if elegidos.len() < 2 { elegidos.push(rotar(principal, giro)); }
    }
    [principal, elegidos[0], elegidos[1]]
}

// ---------------------------------------------------------------- movimiento

/// Estado del fondo: colores actuales, intensidad del sonido y reloj de la animacion.
pub struct Mundo {
    pub colores: [Color; 3],
    pub nivel: f32,
    pub golpe: f32,
    pub intensidad: f32,
    pub t: f32,
    techo: f32,
    acumulado: Vec<[f32; 3]>,
}

impl Mundo {
    pub fn nuevo() -> Mundo {
        Mundo { colores: REPOSO, nivel: 0.0, golpe: 0.0, intensidad: 0.4, t: 0.0, techo: 0.12, acumulado: Vec::new() }
    }

    /// Avanza `dt` segundos. `pico` es lo que suena (0 a 1) o None si no hay medidor: entonces se simula.
    pub fn paso(&mut self, dt: f32, hay: bool, sonando: bool, colores: Option<[u32; 3]>, pico: Option<f32>) {
        let dt = dt.clamp(0.0, 0.1);
        let objetivo = colores.map_or(REPOSO, |c| c.map(color_de));
        let k = (dt * 2.0).min(1.0); // los colores tardan cerca de medio segundo en cambiar
        for (actual, meta) in self.colores.iter_mut().zip(objetivo) {
            for (a, m) in actual.iter_mut().zip(meta) { *a += (m - *a) * k; }
        }

        let sonando = hay && sonando;
        let meta = if !sonando { 0.0 } else if let Some(p) = pico {
            // El techo se adapta al volumen: la reaccion es la misma a volumen bajo o alto.
            self.techo = (self.techo * (1.0 - dt * 0.08)).max(p).max(0.12);
            (p / self.techo).clamp(0.0, 1.0).powf(1.3)
        } else {
            0.4 + 0.3 * (self.t * 5.3).sin().abs() * (0.6 + 0.4 * (self.t * 1.7).sin())
        };
        let anterior = self.nivel;
        let rapidez = if meta > anterior { 14.0 } else { 3.0 };
        self.nivel += (meta - anterior) * (dt * rapidez).min(1.0);
        if meta > anterior * 1.3 + 0.1 { self.golpe = 1.0; }
        self.golpe -= self.golpe * (dt * 4.5).min(1.0);

        self.t += dt * if sonando { 0.35 + 0.8 * self.nivel } else { 0.12 };
        let luz = if sonando { 0.85 } else if hay { 0.55 } else { 0.4 };
        self.intensidad += (luz - self.intensidad) * (dt * 1.5).min(1.0);
    }

    /// Dibuja en `buf` (w x h pixeles, 0x00RRGGBB). Cuatro manchas suaves que giran y laten con el sonido.
    pub fn pintar(&mut self, buf: &mut [u32], w: usize, h: usize) {
        if w == 0 || h == 0 || buf.len() < w * h { return; }
        // (velocidad x, velocidad y, fase x, fase y, recorrido x, recorrido y, radio, color, peso)
        const MANCHAS: [(f32, f32, f32, f32, f32, f32, f32, usize, f32); 4] = [
            (0.31, 0.23, 0.0, 1.3, 0.28, 0.22, 0.30, 0, 1.0),
            (0.27, 0.37, 2.1, 0.4, 0.30, 0.25, 0.26, 1, 0.9),
            (0.19, 0.29, 4.0, 2.2, 0.26, 0.28, 0.28, 2, 0.8),
            (0.41, 0.17, 1.1, 3.3, 0.34, 0.20, 0.20, 0, 0.7),
        ];
        let (wf, hf) = (w as f32, h as f32);
        let base = self.colores[0].map(|c| c * 0.05);
        self.acumulado.clear();
        for y in 0..h {
            let sombra = 0.8 + 0.3 * y as f32 / hf;
            let fila = [(base[0] + 0.015) * sombra, (base[1] + 0.015) * sombra, (base[2] + 0.03) * sombra];
            self.acumulado.extend(std::iter::repeat(fila).take(w));
        }
        let fuerza = self.intensidad * (0.5 + 0.65 * self.nivel + 0.5 * self.golpe);
        for (fx, fy, px, py, ax, ay, radio, c, peso) in MANCHAS {
            let cx = (0.5 + ax * (fx * self.t + px).sin()) * wf;
            let cy = (0.5 + ay * (fy * self.t + py).sin()) * hf;
            let r = radio * wf * (1.0 + 0.35 * self.nivel + 0.45 * self.golpe);
            let inv = 1.0 / (r * r);
            let color = self.colores[c].map(|v| v * fuerza * peso);
            let (x0, x1) = ((cx - r).floor().max(0.0) as usize, ((cx + r).ceil().max(0.0) as usize).min(w));
            let (y0, y1) = ((cy - r).floor().max(0.0) as usize, ((cy + r).ceil().max(0.0) as usize).min(h));
            for y in y0..y1 {
                let dy = y as f32 - cy;
                for x in x0..x1 {
                    let dx = x as f32 - cx;
                    let d2 = (dx * dx + dy * dy) * inv;
                    if d2 >= 1.0 { continue; }
                    let f = (1.0 - d2) * (1.0 - d2);
                    let a = &mut self.acumulado[y * w + x];
                    a[0] += color[0] * f; a[1] += color[1] * f; a[2] += color[2] * f;
                }
            }
        }
        for y in 0..h {
            for x in 0..w {
                let a = self.acumulado[y * w + x];
                // Un poco de ruido fijo evita las bandas en los degradados oscuros.
                let hash = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
                let ruido = ((hash >> 24) as f32 / 255.0 - 0.5) / 255.0;
                let tono = |v: f32| ((1.35 * v / (1.0 + 0.55 * v) + ruido).clamp(0.0, 1.0) * 255.0) as u32;
                buf[y * w + x] = tono(a[0]) << 16 | tono(a[1]) << 8 | tono(a[2]);
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn paleta_con_varios_colores() {
        // Mitad roja, mitad azul (BGRA): salen los dos y un tercero girado.
        let mut px = Vec::new();
        for i in 0..400 { px.extend_from_slice(if i % 2 == 0 { &[20u8, 30, 220, 255] } else { &[220, 40, 20, 255] }); }
        let p = paleta(&px, 0xFFDC_1E14);
        assert_eq!(p[0], 0xFFDC_1E14);
        let (r, b) = ((p[1] >> 16) & 255, p[1] & 255);
        assert!(b > r, "el segundo debe ser el azul: {:x}", p[1]);
        assert_ne!(p[2], p[0]);
        assert_ne!(p[2], p[1]);
    }

    #[test]
    fn paleta_de_un_solo_color_gira_el_matiz() {
        let px: Vec<u8> = (0..100).flat_map(|_| [20u8, 30, 200, 255]).collect();
        let p = paleta(&px, 0xFFC8_1E14);
        assert_ne!(p[1], p[0]);
        assert_ne!(p[2], p[1]);
        // Sin pixeles utiles tampoco falla.
        assert_eq!(paleta(&[], 0xFFFF_FFFF)[1], 0xFFFF_FFFF);
    }

    #[test]
    fn rotar_el_matiz() {
        assert_eq!(rotar(0xFFFF_0000, 120.0), 0xFF00_FF00);
        assert_eq!(rotar(0xFFFF_0000, 360.0), 0xFFFF_0000);
    }

    #[test]
    fn los_colores_se_acercan_a_la_portada() {
        let mut m = Mundo::nuevo();
        let rojo = 0xFFFF_2020;
        for _ in 0..200 { m.paso(0.04, true, true, Some([rojo; 3]), Some(0.3)); }
        assert!(m.colores[0][0] > 0.95 && m.colores[0][2] < 0.2, "{:?}", m.colores[0]);
        // Sin portada vuelve al reposo.
        for _ in 0..400 { m.paso(0.04, false, false, None, None); }
        assert!((m.colores[0][2] - REPOSO[0][2]).abs() < 0.01);
    }

    #[test]
    fn reacciona_al_sonido() {
        let mut m = Mundo::nuevo();
        for _ in 0..50 { m.paso(0.04, true, true, None, Some(0.02)); }
        let tranquilo = m.nivel;
        let mut mayor_golpe = 0f32;
        for _ in 0..10 { m.paso(0.04, true, true, None, Some(0.5)); mayor_golpe = mayor_golpe.max(m.golpe); }
        assert!(m.nivel > tranquilo + 0.3, "{} {}", tranquilo, m.nivel);
        assert!(mayor_golpe > 0.5);
        // En pausa o sin nada, baja.
        for _ in 0..200 { m.paso(0.04, true, false, None, Some(0.5)); }
        assert!(m.nivel < 0.05);
    }

    #[test]
    fn se_adapta_al_volumen() {
        // El mismo golpe a volumen bajo da casi la misma reaccion que a volumen alto.
        let nivel = |volumen: f32| {
            let mut m = Mundo::nuevo();
            for _ in 0..100 { m.paso(0.04, true, true, None, Some(0.1 * volumen)); }
            for _ in 0..8 { m.paso(0.04, true, true, None, Some(0.5 * volumen)); }
            m.nivel
        };
        assert!((nivel(1.0) - nivel(0.3)).abs() < 0.15);
    }

    #[test]
    fn dibuja_mas_claro_donde_hay_mancha() {
        let mut m = Mundo::nuevo();
        m.colores = [[1.0, 0.1, 0.1]; 3];
        for _ in 0..30 { m.paso(0.04, true, true, Some([0xFFFF_1A1A; 3]), Some(0.5)); }
        let (w, h) = (96, 54);
        let mut buf = vec![0u32; w * h];
        m.pintar(&mut buf, w, h);
        let brillo = |p: u32| ((p >> 16) & 255) + ((p >> 8) & 255) + (p & 255);
        let maximo = buf.iter().map(|&p| brillo(p)).max().unwrap();
        let minimo = buf.iter().map(|&p| brillo(p)).min().unwrap();
        assert!(maximo > minimo + 150, "{minimo} {maximo}");
        // Rojo: donde mas brilla, el rojo domina.
        let p = *buf.iter().max_by_key(|&&p| brillo(p)).unwrap();
        assert!(((p >> 16) & 255) > (p & 255));
        // Un buffer demasiado chico no hace nada ni falla.
        m.pintar(&mut [0u32; 4], w, h);
    }
}
