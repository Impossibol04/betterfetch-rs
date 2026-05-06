use super::InfoLine;

const KNOWN_WMS: &[&str] = &[
    "i3", "sway", "bspwm", "openbox", "xfwm4",
    "mutter", "kwin", "kwin_x11", "kwin_wayland",
    "fluxbox", "icewm", "herbstluftwm", "dwm",
    "awesome", "qtile", "xmonad", "river", "Hyprland", "wayfire",
];

pub fn collect() -> Option<InfoLine> {
    // Walk /proc/<pid>/comm looking for known WM names
    if let Ok(entries) = std::fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let fname = entry.file_name();
            let pid = fname.to_string_lossy();
            if !pid.chars().all(|c| c.is_ascii_digit()) { continue; }

            let comm_path = format!("/proc/{pid}/comm");
            if let Ok(comm) = std::fs::read_to_string(&comm_path) {
                let comm = comm.trim();
                if let Some(&wm) = KNOWN_WMS.iter().find(|&&w| w.eq_ignore_ascii_case(comm)) {
                    return Some(InfoLine::new("WM", wm, "󰖲 "));
                }
            }
        }
    }

    let de = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_else(|_| "Unknown".to_string());
    Some(InfoLine::new("WM", de, "󰖲 "))
}
