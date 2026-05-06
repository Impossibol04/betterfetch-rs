use super::InfoLine;

pub fn collect() -> Option<InfoLine> {
    let temp = hwmon_temp().or_else(sensors_temp)?;
    Some(InfoLine::new("CPU Temp", format!("{temp:.1}°C"), "󰔏 "))
}

fn hwmon_temp() -> Option<f64> {
    let base = std::path::Path::new("/sys/class/hwmon");
    let entries = std::fs::read_dir(base).ok()?;

    let mut best: Option<f64> = None;

    for entry in entries.flatten() {
        let dir = entry.path();
        let chip = std::fs::read_to_string(dir.join("name"))
            .ok()
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        // Prefer CPU-specific chips
        let is_cpu = matches!(
            chip.as_str(),
            "coretemp" | "k10temp" | "zenpower" | "acpitz"
        );

        let mut i = 1u32;
        loop {
            let path = dir.join(format!("temp{i}_input"));
            if !path.exists() { break; }
            if let Ok(raw) = std::fs::read_to_string(&path) {
                if let Ok(mc) = raw.trim().parse::<i64>() {
                    let c = mc as f64 / 1000.0;
                    if c > 0.0 && c < 120.0 {
                        if is_cpu { return Some(c); }
                        // Store as fallback
                        if best.is_none() { best = Some(c); }
                    }
                }
            }
            i += 1;
        }
    }
    best
}

fn sensors_temp() -> Option<f64> {
    let out = std::process::Command::new("sensors").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if line.starts_with("Core ")
            || line.starts_with("Package")
            || line.starts_with("Tdie")
            || line.starts_with("Tccd")
        {
            if let Some(pos) = line.find('+') {
                let num: String = line[pos + 1..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.')
                    .collect();
                if let Ok(v) = num.parse::<f64>() { return Some(v); }
            }
        }
    }
    None
}
