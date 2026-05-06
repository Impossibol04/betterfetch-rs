use super::InfoLine;
use crate::{bar, config::Config};
use sysinfo::System;

pub fn collect(sys: &System, cfg: &Config) -> Option<InfoLine> {
    let total = sys.total_memory();
    let used  = sys.used_memory();
    if total == 0 { return None; }
    let pct = (used * 100 / total) as u64;
    let b   = bar::render(pct, cfg.bar_length, cfg.ascii);
    Some(InfoLine::new(
        "Memory",
        format!("{} / {} ({pct}%) {b}", bar::human_bytes(used), bar::human_bytes(total)),
        " ",
    ))
}
