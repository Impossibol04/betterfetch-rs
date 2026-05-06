use super::InfoLine;

pub fn collect() -> Option<InfoLine> {
    let de = std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("DESKTOP_SESSION"))
        .unwrap_or_else(|_| "Unknown".to_string());
    Some(InfoLine::new("DE", de, " "))
}
