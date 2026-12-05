//! Preferencias del usuario y decisiones que no dependen de Windows (se pueden probar aparte).

#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    pub pausa_enfocada: bool, pub pausa_maximizada: bool, pub pausa_ahorro: bool, pub pausa_bateria: bool,
    pub recordar: bool, pub sonido: bool, pub rellenar: bool, pub fondo_windows: bool,
    pub tema: usize, pub ultimo: String, pub anterior: String,
    // Widgets
    pub w_reloj: bool, pub w_saludo: bool, pub w_24h: bool, pub w_tamano: usize, pub w_color: usize,
    pub nombre: String, pub w_pos: [Option<(i32, i32)>; 2],
}

impl Default for Config {
    fn default() -> Self {
        Config { pausa_enfocada: false, pausa_maximizada: true, pausa_ahorro: true, pausa_bateria: false,
            recordar: true, sonido: false, rellenar: true, fondo_windows: false,
            tema: 0, ultimo: String::new(), anterior: String::new(),
            w_reloj: false, w_saludo: false, w_24h: true, w_tamano: 1, w_color: 0,
            nombre: String::new(), w_pos: [None; 2] }
    }
}

/// Lo que pasa en el equipo en este momento.
#[derive(Default, Clone, Copy)]
pub struct Situacion { pub app_enfocada: bool, pub tapado: bool, pub ahorro: bool, pub bateria: bool }

impl Config {
    pub fn debe_pausar(&self, s: Situacion) -> bool {
        (self.pausa_enfocada && s.app_enfocada) || (self.pausa_maximizada && s.tapado)
            || (self.pausa_ahorro && s.ahorro) || (self.pausa_bateria && s.bateria)
    }

    pub fn leer(texto: &str) -> Config {
        let mut c = Config::default();
        for (k, v) in texto.lines().filter_map(|l| l.split_once('=')) {
            let si = v == "1";
            match k {
                "pausa_enfocada" => c.pausa_enfocada = si,
                "pausa_maximizada" => c.pausa_maximizada = si,
                "pausa_ahorro" => c.pausa_ahorro = si,
                "pausa_bateria" => c.pausa_bateria = si,
                "recordar" => c.recordar = si,
                "sonido" => c.sonido = si,
                "rellenar" => c.rellenar = si,
                "fondo_windows" => c.fondo_windows = si,
                "tema" => c.tema = v.parse().ok().filter(|&t| t < 4).unwrap_or(0),
                "ultimo" => c.ultimo = v.into(),
                "anterior" => c.anterior = v.into(),
                "w_reloj" => c.w_reloj = si,
                "w_saludo" => c.w_saludo = si,
                "w_24h" => c.w_24h = si,
                "w_tamano" => c.w_tamano = v.parse().ok().filter(|&t| t < 3).unwrap_or(1),
                "w_color" => c.w_color = v.parse().ok().filter(|&t| t < 3).unwrap_or(0),
                "nombre" => c.nombre = v.into(),
                "w_pos0" => c.w_pos[0] = leer_pos(v),
                "w_pos1" => c.w_pos[1] = leer_pos(v),
                _ => {}
            }
        }
        c
    }

    pub fn escribir(&self) -> String {
        let n = |b: bool| u8::from(b);
        format!("pausa_enfocada={}\npausa_maximizada={}\npausa_ahorro={}\npausa_bateria={}\nrecordar={}\n\
            sonido={}\nrellenar={}\nfondo_windows={}\ntema={}\nultimo={}\nanterior={}\n",
            n(self.pausa_enfocada), n(self.pausa_maximizada), n(self.pausa_ahorro), n(self.pausa_bateria),
            n(self.recordar), n(self.sonido), n(self.rellenar), n(self.fondo_windows),
            self.tema, self.ultimo, self.anterior)
            + &format!("w_reloj={}\nw_saludo={}\nw_24h={}\nw_tamano={}\nw_color={}\nnombre={}\n",
                n(self.w_reloj), n(self.w_saludo), n(self.w_24h), self.w_tamano, self.w_color, self.nombre)
            + &self.w_pos.iter().enumerate().filter_map(|(i, p)| p.map(|(x, y)| format!("w_pos{i}={x},{y}\n")))
                .collect::<String>()
    }
}

fn leer_pos(v: &str) -> Option<(i32, i32)> {
    let (x, y) = v.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

/// Direccion de busqueda de MoeWalls.
pub fn url_moewalls(texto: &str) -> String {
    let q: String = texto.trim().bytes().map(|b| match b {
        b' ' => "+".to_string(),
        b if b.is_ascii_alphanumeric() => (b as char).to_string(),
        b => format!("%{b:02X}"),
    }).collect();
    if q.is_empty() { "https://moewalls.com/".into() } else { format!("https://moewalls.com/?s={q}") }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn guarda_y_lee() {
        let c = Config { pausa_bateria: true, sonido: true, tema: 2, ultimo: r"C:\a = b.mp4".into(), ..Config::default() };
        assert_eq!(Config::leer(&c.escribir()), c);
        assert_eq!(Config::leer("tema=99\nbasura"), Config::default());
    }
    #[test]
    fn widgets() {
        let c = Config { w_reloj: true, w_24h: false, w_tamano: 2, nombre: "Ana".into(),
            w_pos: [Some((-30, 40)), None], ..Config::default() };
        assert_eq!(Config::leer(&c.escribir()), c);
    }
    #[test]
    fn pausas() {
        let mut c = Config::default();
        let bat = Situacion { bateria: true, ..Default::default() };
        assert!(!c.debe_pausar(bat));
        c.pausa_bateria = true;
        assert!(c.debe_pausar(bat));
        assert!(c.debe_pausar(Situacion { ahorro: true, ..Default::default() }));
        assert!(!c.debe_pausar(Situacion { app_enfocada: true, ..Default::default() }));
    }
    #[test]
    fn busqueda() {
        assert_eq!(url_moewalls(" one piece&x "), "https://moewalls.com/?s=one+piece%26x");
        assert_eq!(url_moewalls(""), "https://moewalls.com/");
    }
}
