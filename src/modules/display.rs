use super::InfoLine;

pub fn collect() -> Option<InfoLine> {
    let session = std::env::var("XDG_SESSION_TYPE")
        .unwrap_or_else(|_| "unknown".to_string());
    let display = std::env::var("DISPLAY")
        .or_else(|_| std::env::var("WAYLAND_DISPLAY"))
        .unwrap_or_else(|_| "N/A".to_string());
    Some(InfoLine::new("Display", format!("{display} ({session})"), "󰹑 "))
}
