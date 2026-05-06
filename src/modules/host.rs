use super::InfoLine;

pub fn collect() -> Option<InfoLine> {
    let vendor  = read_dmi("sys_vendor");
    let product = read_dmi("product_name");
    let board   = read_dmi("board_name");

    let val = match (vendor, product) {
        (Some(v), Some(p)) => {
            let skip = ["To be filled", "OEM", "Default", "System Product Name"];
            if skip.iter().any(|s| p.contains(s)) {
                board.unwrap_or_else(|| "Unknown".to_string())
            } else {
                format!("{v} {p}")
            }
        }
        (_, Some(p)) => p,
        _ => board.unwrap_or_else(|| {
            sysinfo::System::host_name().unwrap_or_else(|| "Unknown".to_string())
        }),
    };
    Some(InfoLine::new("Host", val, "󰌢 "))
}

fn read_dmi(file: &str) -> Option<String> {
    std::fs::read_to_string(format!("/sys/devices/virtual/dmi/id/{file}"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}
