use super::InfoLine;
use crate::config::Config;
use sysinfo::System;

pub fn collect(sys: &System, _cfg: &Config) -> Option<InfoLine> {
    let cpus = sys.cpus();
    if cpus.is_empty() { return None; }

    let brand = cpus[0].brand().to_string();
    let model = clean_model(&brand);

    let cores   = sys.physical_core_count().unwrap_or(cpus.len());
    let threads = cpus.len();

    let freq_mhz = cpus[0].frequency();
    let freq = if freq_mhz > 0 {
        format!("{:.2} GHz", freq_mhz as f64 / 1000.0)
    } else {
        read_cpuinfo_freq().unwrap_or_else(|| "? GHz".to_string())
    };

    Some(InfoLine::new(
        "CPU",
        format!("{model} ({cores}C/{threads}T @ {freq})"),
        " ",
    ))
}

fn clean_model(s: &str) -> String {
    let mut out = s.to_string();
    for pat in &[" CPU", "(R)", "(TM)"] {
        out = out.replace(pat, "");
    }
    // Remove double spaces
    while out.contains("  ") { out = out.replace("  ", " "); }
    // Trim "@ x.xGHz" suffix (we add our own)
    if let Some(pos) = out.find(" @") { out.truncate(pos); }
    out.trim().to_string()
}

fn read_cpuinfo_freq() -> Option<String> {
    let text = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("cpu MHz") {
            if let Some(val) = line.split(':').nth(1) {
                if let Ok(mhz) = val.trim().parse::<f64>() {
                    return Some(format!("{:.2} GHz", mhz / 1000.0));
                }
            }
        }
    }
    None
}
