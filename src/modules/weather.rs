use super::InfoLine;
use crate::config::Config;

pub fn collect(cfg: &Config) -> Option<InfoLine> {
    let city = cfg.weather_city.as_deref().filter(|s| !s.is_empty())?;
    let url  = format!("https://wttr.in/{city}?format=%C+%t+%h");

    let out = std::process::Command::new("curl")
        .args(["-s", "--max-time", "4", &url])
        .output().ok()?;

    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() { return None; }
    Some(InfoLine::new("Weather", text, "󰖕 "))
}
