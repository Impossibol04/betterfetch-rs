use super::InfoLine;

pub fn collect() -> Option<InfoLine> {
    let term = std::env::var("TERM_PROGRAM")
        .or_else(|_| std::env::var("TERMINAL"))
        .or_else(|_| std::env::var("TERM"))
        .unwrap_or_else(|_| "unknown".to_string());

    let version = std::env::var("TERM_PROGRAM_VERSION").ok();
    let val = match version {
        Some(v) if !v.is_empty() => format!("{term} {v}"),
        _ => term,
    };
    Some(InfoLine::new("Terminal", val, " "))
}
