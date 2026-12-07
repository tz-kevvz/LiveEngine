//! Aviso de versiones nuevas publicadas en GitHub.
use std::{process::Command, sync::Mutex, thread};

const API: &str = "https://api.github.com/repos/tz-kevvz/LiveEngine/releases/latest";
pub const PAGINA: &str = "https://github.com/tz-kevvz/LiveEngine/releases/latest";

static NUEVA: Mutex<Option<String>> = Mutex::new(None);

pub fn disponible() -> bool { NUEVA.lock().is_ok_and(|n| n.is_some()) }

/// "v1.2.3" a numeros comparables.
fn numeros(v: &str) -> Option<(u32, u32, u32)> {
    let mut p = v.trim().trim_start_matches('v').split('.').map(|n| n.parse().ok());
    let r = (p.next()??, p.next()??, p.next()??);
    p.next().is_none().then_some(r)
}

fn etiqueta(json: &str) -> Option<&str> {
    let resto = &json[json.find("\"tag_name\"")? + 10..];
    resto.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?.split('"').next()
}

pub fn es_mas_nueva(json: &str, actual: &str) -> Option<String> {
    let e = etiqueta(json)?;
    (numeros(e)? > numeros(actual)?).then(|| e.to_string())
}

/// Pregunta a GitHub en otro hilo. Si falla (sin internet), no pasa nada.
pub fn comprobar() {
    thread::spawn(|| {
        let mut c = Command::new("curl.exe");
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // sin consola
        let Ok(salida) = c.args(["-f", "-s", "-L", "--max-time", "15", "-A", "LiveEngine", API]).output() else { return };
        if !salida.status.success() { return; }
        let nueva = es_mas_nueva(&String::from_utf8_lossy(&salida.stdout), env!("CARGO_PKG_VERSION"));
        if let Ok(mut n) = NUEVA.lock() { *n = nueva; }
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn compara() {
        let j = |t: &str| format!("{{\"url\":\"x\",\"tag_name\": \"{t}\",\"name\":\"y\"}}");
        assert_eq!(es_mas_nueva(&j("v1.2.0"), "1.1.0").as_deref(), Some("v1.2.0"));
        assert!(es_mas_nueva(&j("v1.10.0"), "1.9.9").is_some());
        assert!(es_mas_nueva(&j("v1.1.0"), "1.1.0").is_none());
        assert!(es_mas_nueva(&j("v1.0.0"), "1.1.0").is_none());
        assert!(es_mas_nueva("{\"message\":\"Not Found\"}", "1.1.0").is_none());
        assert!(es_mas_nueva(&j("beta"), "1.1.0").is_none());
    }
}
