use super::InfoLine;

pub fn collect() -> Option<InfoLine> {
    let release = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| sysinfo::System::kernel_version().unwrap_or_default());

    let arch = std::process::Command::new("uname")
        .arg("-m")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    let val = if arch.is_empty() {
        release
    } else {
        format!("{release} ({arch})")
    };
    Some(InfoLine::new("Kernel", val, " "))
}
