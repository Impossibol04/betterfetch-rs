use super::InfoLine;

pub fn collect() -> Option<InfoLine> {
    let name = lspci_gpu()
        .or_else(drm_gpu)
        .or_else(vcgencmd_gpu)
        .unwrap_or_else(|| "Not detected".to_string());
    Some(InfoLine::new("GPU", name, "󰾲 "))
}

fn lspci_gpu() -> Option<String> {
    let out = std::process::Command::new("lspci").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if line.contains("VGA compatible")
            || line.contains("3D controller")
            || line.contains("Display controller")
        {
            // "xx:xx.x VGA compatible controller: Vendor Model (rev xx)"
            let desc = line.splitn(2, ':').nth(1)
                           .and_then(|s| s.splitn(2, ':').nth(1))
                           .unwrap_or(line)
                           .trim();
            // Strip " (rev xx)"
            let desc = desc.find(" (rev")
                           .map(|p| &desc[..p])
                           .unwrap_or(desc);
            // Strip " [codename]"
            let desc = desc.rfind(" [")
                           .map(|p| &desc[..p])
                           .unwrap_or(desc);
            return Some(desc.trim().to_string());
        }
    }
    None
}

fn drm_gpu() -> Option<String> {
    for entry in std::fs::read_dir("/sys/class/drm").ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || name.contains('-') { continue; }
        let label = entry.path().join("device").join("label");
        if let Ok(l) = std::fs::read_to_string(&label) {
            let l = l.trim();
            if !l.is_empty() { return Some(l.to_string()); }
        }
    }
    None
}

fn vcgencmd_gpu() -> Option<String> {
    let out = std::process::Command::new("vcgencmd")
        .arg("get_mem").arg("gpu").output().ok()?;
    if out.status.success() { Some("VideoCore (Raspberry Pi)".into()) } else { None }
}
