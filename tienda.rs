//! Catalogo en linea (Wikimedia Commons, sin cuenta ni clave). Las descargas usan curl.exe de Windows.
use crate::{carpeta_datos, json};
use std::{fs, path::{Path, PathBuf}, process::Command, time::Duration};

// Wikimedia pide que cada programa se identifique.
const AGENTE: &str = "LiveEngine/0.3 (https://github.com/tz-kevvz/LiveEngine)";

/// Comando que no abre una ventana de consola en Windows.
fn comando(programa: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(programa);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    c
}

#[derive(Clone)]
pub struct Resultado { pub id: u64, pub titulo: String, pub video: String, pub miniatura: String, pub ext: &'static str }

pub fn carpeta(nombre: &str) -> PathBuf {
    let d = carpeta_datos().join(nombre);
    let _ = fs::create_dir_all(&d);
    d
}

/// Descarga a un archivo temporal y lo renombra solo si termino bien.
pub fn descargar(url: &str, destino: &Path) -> Result<(), String> {
    if destino.is_file() { return Ok(()); }
    if !url.starts_with("https://") { return Err("Direccion no valida.".into()); }
    let parte = destino.with_extension("part");
    let estado = comando("curl.exe")
        .args(["-f", "-s", "-L", "-A", AGENTE, "--proto", "=https", "--connect-timeout", "15", "--max-time", "600", "-o"])
        .arg(&parte).arg(url).status()
        .map_err(|e| format!("No pude usar curl: {e}"))?;
    if !estado.success() {
        let _ = fs::remove_file(&parte);
        return Err("Fallo la descarga. Revisa tu internet o intenta en unos minutos.".into());
    }
    fs::rename(&parte, destino).map_err(|e| e.to_string())
}

fn codificar(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn buscar(texto: &str) -> Result<Vec<Resultado>, String> {
    let texto: String = texto.trim().chars().take(60).collect();
    let q = codificar(if texto.is_empty() { "timelapse" } else { &texto });
    let archivo = carpeta("cache").join(format!("commons-{}.json", q.chars().take(150).collect::<String>()));
    // La respuesta se reutiliza durante 24 horas.
    let vieja = fs::metadata(&archivo).and_then(|m| m.modified()).ok()
        .and_then(|t| t.elapsed().ok()).is_some_and(|e| e > Duration::from_secs(86_400));
    if vieja { let _ = fs::remove_file(&archivo); }
    // Solo videos de al menos 1280 px de ancho.
    let url = format!("https://commons.wikimedia.org/w/api.php?action=query&format=json&formatversion=2\
        &generator=search&gsrnamespace=6&gsrlimit=50&gsrsearch=filetype%3Avideo%20filew%3A%3E1279%20{q}\
        &prop=imageinfo&iiprop=url%7Csize%7Cextmetadata&iiurlwidth=480&iiextmetadatafilter=LicenseShortName");
    descargar(&url, &archivo)?;
    let cuerpo = fs::read_to_string(&archivo).map_err(|e| e.to_string())?;
    let raiz = json::leer(&cuerpo).filter(|r| r.get("error").is_none());
    let Some(raiz) = raiz else {
        let _ = fs::remove_file(&archivo);
        return Err("El catalogo respondio algo inesperado.".into());
    };
    Ok(interpretar(&raiz))
}

fn interpretar(raiz: &json::Json) -> Vec<Resultado> {
    let mut paginas: Vec<_> = raiz.get("query").and_then(|q| q.get("pages"))
        .map(|p| p.lista()).unwrap_or(&[]).iter().collect();
    // "index" conserva el orden de relevancia.
    paginas.sort_by_key(|p| p.get("index").and_then(|i| i.num()).unwrap_or(0.0) as i64);
    paginas.into_iter().filter_map(|p| {
        let id = p.get("pageid")?.num()? as u64;
        let info = p.get("imageinfo")?.lista().first()?;
        // Se descartan archivos de mas de 200 MB.
        if info.get("size")?.num()? > 200e6 { return None; }
        let video = info.get("url")?.texto()?;
        let ruta = video.split('?').next()?.to_ascii_lowercase();
        let ext = ["webm", "ogv", "mp4", "mpg"].into_iter().find(|e| ruta.ends_with(&format!(".{e}")))?;
        let nombre = p.get("title")?.texto()?.trim_start_matches("File:");
        let nombre = nombre.rsplit_once('.').map_or(nombre, |(n, _)| n);
        let licencia = info.get("extmetadata").and_then(|m| m.get("LicenseShortName"))
            .and_then(|l| l.get("value")).and_then(|v| v.texto()).unwrap_or("ver licencia");
        Some(Resultado {
            id,
            titulo: format!("{nombre} - {licencia}").replace(['\t', '\n', '\r'], " "),
            video: video.to_string(),
            miniatura: info.get("thumburl").and_then(|t| t.texto()).unwrap_or("").to_string(),
            ext,
        })
    }).collect()
}
