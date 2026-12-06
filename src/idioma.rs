//! Textos en ingles. El espanol es el idioma original del codigo y sirve de clave.
use std::sync::atomic::{AtomicBool, Ordering};

static INGLES: AtomicBool = AtomicBool::new(false);

pub fn usar_ingles(si: bool) { INGLES.store(si, Ordering::Relaxed); }
pub fn ingles() -> bool { INGLES.load(Ordering::Relaxed) }

/// Traduce si el idioma activo es ingles; lo desconocido se deja igual.
pub fn t(es: &str) -> &str {
    if ingles() { en(es).unwrap_or(es) } else { es }
}

pub fn en(es: &str) -> Option<&'static str> {
    Some(match es {
        "Mis fondos" => "My wallpapers",
        "Explorar" => "Explore",
        "Configuracion" => "Settings",
        "Tu biblioteca de fondos animados" => "Your animated wallpaper library",
        "Busca en MoeWalls, descarga y arrastra el video a LiveEngine" => "Search MoeWalls, download and drag the video into LiveEngine",
        "Elige los apartados, el diseno y tu nombre para el saludo" => "Pick the sections, the design and your name for the greeting",
        "Rendimiento, inicio y apariencia" => "Performance, startup and appearance",
        "Detener fondo" => "Stop wallpaper",
        "Aplicar" => "Apply",
        "Quitar" => "Remove",
        "+ Agregar" => "+ Add",
        "Buscar en MoeWalls" => "Search MoeWalls",
        "Guardar nombre" => "Save name",
        "Hay nueva version" => "Update available",
        "Anime" => "Anime", "Juegos" => "Games", "Paisajes" => "Landscapes",
        "Espacio" => "Space", "Ciudad" => "City", "Lluvia" => "Rain",
        "Otros sitios" => "Other sites",
        "Descarga solo videos (.mp4 o .webm), para tu uso personal." => "Download videos only (.mp4 or .webm), for personal use.",
        "Arrastra un video aqui o pulsa + Agregar" => "Drag a video here or press + Add",
        "Rendimiento" => "Performance",
        "General" => "General",
        "Apariencia" => "Appearance",
        "Widgets" => "Widgets",
        "Estilo" => "Style",
        "Cuando otra app esta enfocada" => "When another app is focused",
        "App maximizada o pantalla completa" => "Maximized or fullscreen app",
        "En ahorro de energia" => "On energy saver",
        "Desconectado (usando bateria)" => "Unplugged (on battery)",
        "Iniciar con Windows" => "Start with Windows",
        "Recordar el ultimo fondo" => "Remember last wallpaper",
        "Poner tambien como fondo de Windows" => "Also set as Windows wallpaper",
        "Sonido del video" => "Video sound",
        "Tamano del video" => "Video sizing",
        "Avisar de versiones nuevas" => "Notify about new versions",
        "Widget" => "Widget",
        "Mostrar widget" => "Show widget",
        "Apartados" => "Sections",
        "Dia" => "Day", "Fecha" => "Date", "Hora" => "Time",
        "Diseno" => "Design",
        "Trazos" => "Strokes", "Clasico" => "Classic", "Reloj" => "Clock", "Lateral" => "Side", "Tarjeta" => "Card",
        "Videos y GIF" => "Videos and GIF", "Todos los archivos" => "All files",
        "Saludo" => "Greeting",
        "Modo edicion (arrastra el widget)" => "Edit mode (drag the widget)",
        "Formato de hora" => "Time format",
        "Seguir" => "Keep", "Pausar" => "Pause", "No" => "No", "Si" => "Yes",
        "Ajustar" => "Fit", "Rellenar" => "Fill",
        "Tema" => "Theme", "Tamano" => "Size", "Color" => "Color", "Posicion" => "Position", "Idioma" => "Language",
        "Aurora" => "Aurora", "Oceano" => "Ocean", "Ocaso" => "Sunset", "Grafito" => "Graphite",
        "Chico" => "Small", "Medio" => "Medium", "Grande" => "Large",
        "Blanco" => "White", "Cian" => "Cyan", "Rosa" => "Pink",
        "Restablecer" => "Reset",
        "Musica" => "Music",
        "Mostrar widget de musica" => "Show music widget",
        "Portada" => "Cover",
        "Nada en reproduccion" => "Nothing playing",
        "Musica no disponible" => "Music unavailable",
        "Pulsa Restablecer en Widgets para reintentar" => "Press Reset in Widgets to try again",
        "Automatico" => "Auto",
        "Abrir LiveEngine" => "Open LiveEngine",
        "Salir" => "Exit",
        "Fondo aplicado" => "Wallpaper applied",
        "Fondo detenido" => "Wallpaper stopped",
        "Preparando fondo de Windows..." => "Preparing Windows wallpaper...",
        "El fondo se cerro varias veces" => "The wallpaper closed several times",
        "No encuentro el archivo:" => "File not found:",
        "No pude encontrar la ventana del escritorio." => "Could not find the desktop window.",
        "No pude abrir mpv:" => "Could not start mpv:",
        "Windows no permitio el cambio (error" => "Windows did not allow the change (error",
        "Windows no acepto la imagen de fondo." => "Windows did not accept the wallpaper image.",
        "No pude sacar una imagen de este video." => "Could not take a picture from this video.",
        _ => return None,
    })
}
