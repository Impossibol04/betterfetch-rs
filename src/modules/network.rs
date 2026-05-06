use super::InfoLine;
use crate::config::Config;
use sysinfo::System;

pub fn local(_sys: &System) -> Option<InfoLine> {
    let (iface, ip) = default_interface()
        .unwrap_or_else(|| ("lo".to_string(), "127.0.0.1".to_string()));
    Some(InfoLine::new("Local IP", format!("{ip} ({iface})"), "󰀂 "))
}

pub fn public_ip(_cfg: &Config) -> Option<InfoLine> {
    let out = std::process::Command::new("curl")
        .args(["-s", "--max-time", "4", "https://api.ipify.org"])
        .output().ok()?;
    let ip = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if ip.is_empty() { return None; }
    Some(InfoLine::new("Public IP", ip, "󰖟 "))
}

fn default_interface() -> Option<(String, String)> {
    let text = std::fs::read_to_string("/proc/net/route").ok()?;
    let mut iface = String::new();
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 { continue; }
        let dest  = u32::from_str_radix(cols[1], 16).unwrap_or(1);
        let flags = u32::from_str_radix(cols[3], 16).unwrap_or(0);
        if dest == 0 && flags & 0x2 != 0 {
            iface = cols[0].to_string();
            break;
        }
    }
    if iface.is_empty() { return None; }
    let ip = ip_for_iface(&iface)?;
    Some((iface, ip))
}

fn ip_for_iface(iface: &str) -> Option<String> {
    let out = std::process::Command::new("ip")
        .args(["-o", "-4", "addr", "show", iface])
        .output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        for word in line.split_whitespace() {
            if word.contains('/') {
                return Some(word.split('/').next().unwrap_or(word).to_string());
            }
        }
    }
    None
}
