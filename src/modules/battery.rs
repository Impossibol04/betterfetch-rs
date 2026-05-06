use super::InfoLine;
use crate::{bar, config::Config};
use std::{fs, path::Path};

pub fn collect(cfg: &Config) -> Option<InfoLine> {
    let bat = fs::read_dir("/sys/class/power_supply").ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().starts_with("BAT"))
        .map(|e| e.path())?;

    let capacity = read_u64(&bat, "capacity").unwrap_or(0);
    let status   = fs::read_to_string(bat.join("status"))
        .ok()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "Unknown".to_string());

    let energy_full = read_u64(&bat, "energy_full")
        .or_else(|| read_u64(&bat, "charge_full"))
        .unwrap_or(0);
    let energy_now = read_u64(&bat, "energy_now")
        .or_else(|| read_u64(&bat, "charge_now"))
        .unwrap_or(0);

    let pct = if energy_full > 0 {
        (energy_now * 100 / energy_full).min(100)
    } else {
        capacity
    };

    let icon: &'static str = match status.as_str() {
        "Charging"     => "󰂄 ",
        "Full"         => "󰁹 ",
        "Not charging" => "󰂃 ",
        _ => match pct {
            90..=100 => "󰁹 ",
            70..=89  => "󰂁 ",
            50..=69  => "󰁾 ",
            30..=49  => "󰁻 ",
            10..=29  => "󰁺 ",
            _        => "󰂎 ",
        },
    };

    let b   = bar::render(pct, cfg.bar_length, cfg.ascii);
    let val = format!("{pct}% ({status}) {b}");
    Some(InfoLine::new("Battery", val, icon))
}

fn read_u64(base: &Path, file: &str) -> Option<u64> {
    fs::read_to_string(base.join(file)).ok()?.trim().parse().ok()
}
