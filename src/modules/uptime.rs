use super::InfoLine;

pub fn collect(_sys: &sysinfo::System) -> Option<InfoLine> {
    let secs = read_proc_uptime().unwrap_or_else(sysinfo::System::uptime);

    let days  = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let mins  = (secs % 3600) / 60;

    let mut parts = Vec::new();
    if days  > 0 { parts.push(format!("{days}d")); }
    if hours > 0 || days > 0 { parts.push(format!("{hours}h")); }
    parts.push(format!("{mins}m"));

    Some(InfoLine::new("Uptime", parts.join(" "), " "))
}

fn read_proc_uptime() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/uptime").ok()?;
    text.split_whitespace().next()?.parse::<f64>().ok().map(|f| f as u64)
}
