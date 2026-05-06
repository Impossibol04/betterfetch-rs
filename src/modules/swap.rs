use super::InfoLine;
use crate::{bar, config::Config};
use sysinfo::System;

pub fn collect(sys: &System, cfg: &Config) -> Option<InfoLine> {
    let total = sys.total_swap();
    if total == 0 {
        return Some(InfoLine::new("Swap", "Disabled", "󰾴 "));
    }
    let used = sys.used_swap();
    let pct  = (used * 100 / total) as u64;
    let b    = bar::render(pct, cfg.bar_length, cfg.ascii);
    Some(InfoLine::new(
        "Swap",
        format!("{} / {} ({pct}%) {b}", bar::human_bytes(used), bar::human_bytes(total)),
        "󰾴 ",
    ))
}
