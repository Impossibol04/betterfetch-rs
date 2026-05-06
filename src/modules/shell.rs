use super::InfoLine;
use std::process::Command;

pub fn collect() -> Option<InfoLine> {
    let shell_path = std::env::var("SHELL").unwrap_or_default();
    let name = std::path::Path::new(&shell_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let version = get_version(&name).unwrap_or_default();
    let val = if version.is_empty() {
        name
    } else {
        format!("{name} {version}")
    };
    Some(InfoLine::new("Shell", val, " "))
}

fn get_version(name: &str) -> Option<String> {
    let out = Command::new(name).arg("--version").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next().unwrap_or("");
    for word in line.split_whitespace() {
        let clean = word.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.');
        if clean.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            return Some(clean.to_string());
        }
    }
    None
}
