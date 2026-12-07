//! Preferencias del usuario y decisiones que no dependen de Windows (se pueden probar aparte).

#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    pub pausa_enfocada: bool, pub pausa_maximizada: bool, pub pausa_ahorro: bool, pub pausa_bateria: bool,
    pub recordar: bool, pub sonido: bool, pub rellenar: bool, pub fondo_windows: bool,
    pub tema: usize, pub ultimo: String, pub anterior: String,
    // Widget
    pub w_activo: bool, pub w_dia: bool, pub w_fecha: bool, pub w_hora: bool, pub w_saludo: bool,
    pub w_24h: bool, pub w_tamano: usize, pub w_color: usize, pub w_diseno: usize,
    pub nombre: String, pub w_pos: Option<(i32, i32)>,
    // Widget de musica (color 3 = el de la portada)
    pub m_activo: bool, pub m_tamano: usize, pub m_color: usize, pub m_pos: Option<(i32, i32)>, pub m_barras: bool,
    // Fondo interactivo: el aura musical reemplaza al video.
    pub aura: bool,
    // Idioma (0 = el de Windows, 1 = espanol, 2 = ingles) y aviso de versiones.
    pub idioma: usize, pub avisar: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config { pausa_enfocada: false, pausa_maximizada: true, pausa_ahorro: true, pausa_bateria: false,
            recordar: true, sonido: false, rellenar: true, fondo_windows: false,
            tema: 0, ultimo: String::new(), anterior: String::new(),
            w_activo: false, w_dia: true, w_fecha: true, w_hora: true, w_saludo: true,
            w_24h: true, w_tamano: 1, w_color: 0, w_diseno: 0,
            nombre: String::new(), w_pos: None, m_activo: false, m_tamano: 1, m_color: 3, m_pos: None, m_barras: false,
            aura: false, idioma: 0, avisar: true }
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
                "w_activo" => c.w_activo = si,
                "w_dia" => c.w_dia = si,
                "w_fecha" => c.w_fecha = si,
                "w_hora" => c.w_hora = si,
                "w_diseno" => c.w_diseno = v.parse().ok().filter(|&t| t < 5).unwrap_or(0),
                "idioma" => c.idioma = v.parse().ok().filter(|&t| t < 3).unwrap_or(0),
                "avisar" => c.avisar = si,
                "w_saludo" => c.w_saludo = si,
                "w_24h" => c.w_24h = si,
                "w_tamano" => c.w_tamano = v.parse().ok().filter(|&t| t < 3).unwrap_or(1),
                "w_color" => c.w_color = v.parse().ok().filter(|&t| t < 3).unwrap_or(0),
                "nombre" => c.nombre = v.into(),
                "w_pos" => c.w_pos = leer_pos(v),
                "m_activo" => c.m_activo = si,
                "m_tamano" => c.m_tamano = v.parse().ok().filter(|&t| t < 3).unwrap_or(1),
                "m_color" => c.m_color = v.parse().ok().filter(|&t| t < 4).unwrap_or(3),
                "m_pos" => c.m_pos = leer_pos(v),
                "m_barras" => c.m_barras = si,
                "aura" => c.aura = si,
                _ => {}
            }
        }
        c.migrar_widgets(texto);
        c
    }

    /// Las pruebas de la 1.1 tenian dos widgets separados (reloj y saludo): se unen en uno.
    fn migrar_widgets(&mut self, texto: &str) {
        let valor = |k: &str| texto.lines().find_map(|l| l.split_once('=').filter(|p| p.0 == k).map(|p| p.1));
        if valor("w_activo").is_some() { return; }
        let Some(reloj) = valor("w_reloj") else { return };
        let (reloj, saludo) = (reloj == "1", valor("w_saludo") == Some("1"));
        self.w_activo = reloj || saludo;
        if self.w_activo {
            (self.w_dia, self.w_fecha, self.w_hora, self.w_saludo) = (reloj, reloj, reloj, saludo);
        } else {
            self.w_saludo = true;
        }
        self.w_pos = valor(if reloj { "w_pos0" } else { "w_pos1" }).and_then(leer_pos);
    }

    pub fn escribir(&self) -> String {
        let n = |b: bool| u8::from(b);
        format!("pausa_enfocada={}\npausa_maximizada={}\npausa_ahorro={}\npausa_bateria={}\nrecordar={}\n\
            sonido={}\nrellenar={}\nfondo_windows={}\ntema={}\nultimo={}\nanterior={}\n",
            n(self.pausa_enfocada), n(self.pausa_maximizada), n(self.pausa_ahorro), n(self.pausa_bateria),
            n(self.recordar), n(self.sonido), n(self.rellenar), n(self.fondo_windows),
            self.tema, self.ultimo, self.anterior)
            + &format!("w_activo={}\nw_dia={}\nw_fecha={}\nw_hora={}\nw_saludo={}\n",
                n(self.w_activo), n(self.w_dia), n(self.w_fecha), n(self.w_hora), n(self.w_saludo))
            + &format!("w_24h={}\nw_tamano={}\nw_color={}\nw_diseno={}\nnombre={}\nidioma={}\navisar={}\n",
                n(self.w_24h), self.w_tamano, self.w_color, self.w_diseno, self.nombre, self.idioma, n(self.avisar))
            + &self.w_pos.map(|(x, y)| format!("w_pos={x},{y}\n")).unwrap_or_default()
            + &format!("m_activo={}\nm_tamano={}\nm_color={}\nm_barras={}\naura={}\n", n(self.m_activo), self.m_tamano,
                self.m_color, n(self.m_barras), n(self.aura))
            + &self.m_pos.map(|(x, y)| format!("m_pos={x},{y}\n")).unwrap_or_default()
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
        let c = Config { w_activo: true, w_hora: false, w_24h: false, w_tamano: 2, w_diseno: 4, nombre: "Ana".into(),
            w_pos: Some((-30, 40)), idioma: 2, avisar: false, ..Config::default() };
        assert_eq!(Config::leer(&c.escribir()), c);
    }
    #[test]
    fn musica() {
        let c = Config { m_activo: true, m_tamano: 2, m_color: 1, m_pos: Some((-5, 80)), m_barras: true, aura: true,
            ..Config::default() };
        assert_eq!(Config::leer(&c.escribir()), c);
        // Valores fuera de rango vuelven al predeterminado; sin las claves, la musica empieza apagada.
        let c = Config::leer("m_tamano=9\nm_color=7\n");
        assert_eq!((c.m_tamano, c.m_color, c.m_activo), (1, 3, false));
        assert!(!Config::leer("tema=1\n").m_activo);
        // Las barras y el aura empiezan apagados.
        let c = Config::leer("tema=1\n");
        assert!(!c.m_barras && !c.aura);
    }
    #[test]
    fn une_los_widgets_anteriores() {
        let c = Config::leer("w_reloj=1\nw_saludo=0\nw_pos0=5,6\n");
        assert!(c.w_activo && c.w_dia && c.w_hora && !c.w_saludo);
        assert_eq!(c.w_pos, Some((5, 6)));
        let c = Config::leer("w_reloj=0\nw_saludo=1\nw_pos1=7,8\n");
        assert!(c.w_activo && !c.w_dia && c.w_saludo);
        assert_eq!(c.w_pos, Some((7, 8)));
        assert_eq!(Config::leer("w_reloj=0\nw_saludo=0\n"), Config::default());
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
