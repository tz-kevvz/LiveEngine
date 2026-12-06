//! Textos de los widgets. Sin nada de Windows, para poder probarlos.

#[derive(Clone, Copy)]
pub struct Momento { pub anio: u16, pub mes: u16, pub dia_semana: u16, pub dia: u16, pub hora: u16, pub minuto: u16 }

const DIAS: [[&str; 7]; 2] = [
    ["DOMINGO", "LUNES", "MARTES", "MIÉRCOLES", "JUEVES", "VIERNES", "SÁBADO"],
    ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"],
];
const MESES: [[&str; 12]; 2] = [
    ["ENERO", "FEBRERO", "MARZO", "ABRIL", "MAYO", "JUNIO", "JULIO", "AGOSTO", "SEPTIEMBRE", "OCTUBRE",
     "NOVIEMBRE", "DICIEMBRE"],
    ["JANUARY", "FEBRUARY", "MARCH", "APRIL", "MAY", "JUNE", "JULY", "AUGUST", "SEPTEMBER", "OCTOBER",
     "NOVEMBER", "DECEMBER"],
];

/// (dia de la semana, fecha, hora)
pub fn reloj(m: Momento, veinticuatro: bool, ingles: bool) -> (String, String, String) {
    let i = usize::from(ingles);
    let dia = DIAS[i][usize::from(m.dia_semana) % 7];
    let mes = MESES[i][usize::from(m.mes.saturating_sub(1)) % 12];
    let hora = if veinticuatro {
        format!("{:02}:{:02}", m.hora, m.minuto)
    } else {
        let h = match m.hora % 12 { 0 => 12, h => h };
        let parte = match (m.hora < 12, ingles) { (true, false) => "a. m.", (false, false) => "p. m.",
            (true, true) => "AM", (false, true) => "PM" };
        format!("{h}:{:02} {parte}", m.minuto)
    };
    (dia.to_string(), format!("{:02} {mes}, {}.", m.dia, m.anio), hora)
}

pub fn saludo(hora: u16, nombre: &str, ingles: bool) -> String {
    let base = match (hora, ingles) {
        (5..=11, false) => "Buenos días", (12..=18, false) => "Buenas tardes", (_, false) => "Buenas noches",
        (5..=11, true) => "Good morning", (12..=18, true) => "Good afternoon", (_, true) => "Good evening",
    };
    match nombre.trim() {
        "" => format!("{base}!"),
        n => format!("{base}, {n}!"),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::letras::{base, glifo};
    #[test]
    fn formatos() {
        let m = Momento { anio: 2026, mes: 12, dia_semana: 6, dia: 5, hora: 14, minuto: 7 };
        let (d, f, h) = reloj(m, true, false);
        assert_eq!((d.as_str(), f.as_str(), h.as_str()), ("SÁBADO", "05 DICIEMBRE, 2026.", "14:07"));
        assert_eq!(reloj(m, false, true), ("SATURDAY".into(), "05 DECEMBER, 2026.".into(), "2:07 PM".into()));
        assert_eq!(reloj(Momento { hora: 0, ..m }, false, false).2, "12:07 a. m.");
    }
    #[test]
    fn saludos() {
        assert_eq!(saludo(9, " Ana ", false), "Buenos días, Ana!");
        assert_eq!(saludo(14, "", true), "Good afternoon!");
        assert_eq!(saludo(2, "", false), "Buenas noches!");
    }
    #[test]
    fn todos_los_dias_se_pueden_dibujar() {
        for dia in DIAS.iter().flatten() {
            for c in dia.chars() { assert!(glifo(base(c).0).is_some(), "{c} de {dia}"); }
        }
    }
}
