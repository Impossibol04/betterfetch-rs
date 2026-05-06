use super::InfoLine;
use sysinfo::System;

pub fn collect(_sys: &System) -> Option<InfoLine> {
    let pretty = read_os_release("PRETTY_NAME")
        .or_else(|| read_os_release("NAME"))
        .unwrap_or_else(|| {
            format!(
                "{} {}",
                System::name().unwrap_or_default(),
                System::os_version().unwrap_or_default()
            )
        });
    Some(InfoLine::new("OS", pretty, " "))
}

pub fn read_os_release(key: &str) -> Option<String> {
    let text = std::fs::read_to_string("/etc/os-release").ok()?;
    for line in text.lines() {
        if let Some(val) = line.strip_prefix(&format!("{key}=")) {
            return Some(val.trim_matches('"').to_string());
        }
    }
    None
}
