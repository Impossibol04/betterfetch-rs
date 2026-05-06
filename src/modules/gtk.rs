use super::InfoLine;

struct GtkSettings {
    theme:  Option<String>,
    icons:  Option<String>,
    font:   Option<String>,
    cursor: Option<String>,
}

fn parse_gtk() -> GtkSettings {
    let home = std::env::var("HOME").unwrap_or_default();
    let paths = [
        format!("{home}/.config/gtk-3.0/settings.ini"),
        format!("{home}/.config/gtk-4.0/settings.ini"),
    ];

    let mut s = GtkSettings { theme: None, icons: None, font: None, cursor: None };

    for path in &paths {
        let Ok(text) = std::fs::read_to_string(path) else { continue };
        for line in text.lines() {
            let line = line.trim();
            if let Some(v) = line.strip_prefix("gtk-theme-name=")        { s.theme  = Some(v.trim_matches('"').to_string()); }
            if let Some(v) = line.strip_prefix("gtk-icon-theme-name=")   { s.icons  = Some(v.trim_matches('"').to_string()); }
            if let Some(v) = line.strip_prefix("gtk-font-name=")         { s.font   = Some(v.trim_matches('"').to_string()); }
            if let Some(v) = line.strip_prefix("gtk-cursor-theme-name=") { s.cursor = Some(v.trim_matches('"').to_string()); }
        }
        if s.theme.is_some() { break; }
    }

    if s.font.is_none() {
        if let Ok(out) = std::process::Command::new("fc-match").output() {
            s.font = String::from_utf8_lossy(&out.stdout)
                .split(':')
                .next()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        }
    }
    s
}

pub fn collect() -> Option<InfoLine> {
    parse_gtk().theme.map(|t| InfoLine::new("GTK Theme", t, "󰉼 "))
}
pub fn icons() -> Option<InfoLine> {
    parse_gtk().icons.map(|i| InfoLine::new("Icons", i, "󰀻 "))
}
pub fn font() -> Option<InfoLine> {
    parse_gtk().font.map(|f| InfoLine::new("Font", f, " "))
}
pub fn cursor() -> Option<InfoLine> {
    parse_gtk().cursor.map(|c| InfoLine::new("Cursor", c, "󰇀 "))
}
