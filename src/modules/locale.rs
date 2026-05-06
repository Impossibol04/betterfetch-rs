use super::InfoLine;

pub fn collect() -> Option<InfoLine> {
    let locale = std::env::var("LANG")
        .or_else(|_| std::env::var("LC_ALL"))
        .or_else(|_| std::env::var("LC_CTYPE"))
        .unwrap_or_else(|_| "unknown".to_string());
    Some(InfoLine::new("Locale", locale, "󰗊 "))
}
