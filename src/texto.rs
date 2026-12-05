//! Textos de los widgets. Sin nada de Windows, para poder probarlos.

#[derive(Clone, Copy)]
pub struct Momento { pub anio: u16, pub mes: u16, pub dia_semana: u16, pub dia: u16, pub hora: u16, pub minuto: u16 }

const DIAS: [&str; 7] = ["DOMINGO", "LUNES", "MARTES", "MIÉRCOLES", "JUEVES", "VIERNES", "SÁBADO"];
const MESES: [&str; 12] = ["ENERO", "FEBRERO", "MARZO", "ABRIL", "MAYO", "JUNIO", "JULIO", "AGOSTO",
    "SEPTIEMBRE", "OCTUBRE", "NOVIEMBRE", "DICIEMBRE"];

/// Separa las letras para el estilo amplio del dia.
pub fn espaciar(t: &str) -> String {
    t.chars().map(String::from).collect::<Vec<_>>().join("\u{2009}\u{2009}")
}

/// (dia de la semana, fecha, hora)
pub fn reloj(m: Momento, veinticuatro: bool) -> (String, String, String) {
    let dia = DIAS[usize::from(m.dia_semana) % 7];
    let mes = MESES[usize::from(m.mes.saturating_sub(1)) % 12];
    let hora = if veinticuatro {
        format!("{:02}:{:02}", m.hora, m.minuto)
    } else {
        let h = match m.hora % 12 { 0 => 12, h => h };
        format!("{h}:{:02} {}", m.minuto, if m.hora < 12 { "a. m." } else { "p. m." })
    };
    (espaciar(dia), format!("{} {mes}, {}", m.dia, m.anio), hora)
}

pub fn saludo(hora: u16, nombre: &str) -> String {
    let base = match hora { 5..=11 => "Buenos días", 12..=18 => "Buenas tardes", _ => "Buenas noches" };
    match nombre.trim() {
        "" => format!("{base}!"),
        n => format!("{base}, {n}!"),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn formatos() {
        let m = Momento { anio: 2026, mes: 12, dia_semana: 6, dia: 5, hora: 14, minuto: 7 };
        let (d, f, h) = reloj(m, true);
        assert_eq!(d.replace('\u{2009}', ""), "SÁBADO");
        assert_eq!((f.as_str(), h.as_str()), ("5 DICIEMBRE, 2026", "14:07"));
        assert_eq!(reloj(m, false).2, "2:07 p. m.");
        assert_eq!(reloj(Momento { hora: 0, ..m }, false).2, "12:07 a. m.");
    }
    #[test]
    fn saludos() {
        assert_eq!(saludo(9, " Ana "), "Buenos días, Ana!");
        assert_eq!(saludo(14, ""), "Buenas tardes!");
        assert_eq!(saludo(2, ""), "Buenas noches!");
    }
}
