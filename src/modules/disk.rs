use super::InfoLine;
use crate::{bar, config::Config};
use sysinfo::{Disk, Disks};

pub fn collect(mount: &str, cfg: &Config) -> Option<InfoLine> {
    let disks = Disks::new_with_refreshed_list();
    let disk  = disks.iter().find(|d| d.mount_point().to_str() == Some(mount))?;
    Some(InfoLine::new("Disk (/)", format_disk(disk, cfg), " "))
}

pub fn collect_home(home: &str, cfg: &Config) -> Option<InfoLine> {
    let disks = Disks::new_with_refreshed_list();
    // Find the disk whose mount point is the longest prefix of $HOME
    let disk = disks.iter()
        .filter(|d| {
            let mp = d.mount_point().to_str().unwrap_or("");
            home.starts_with(mp)
        })
        .max_by_key(|d| d.mount_point().to_str().unwrap_or("").len())?;
    Some(InfoLine::new("Disk (home)", format_disk(disk, cfg), " "))
}

fn format_disk(disk: &Disk, cfg: &Config) -> String {
    let total = disk.total_space();
    let avail = disk.available_space();
    let used  = total.saturating_sub(avail);
    let pct   = if total > 0 { (used * 100 / total) as u64 } else { 0 };
    let b     = bar::render(pct, cfg.bar_length, cfg.ascii);
    let fs    = disk.file_system().to_str().unwrap_or("?");

    format!(
        "{} / {} ({pct}%) {b} [{fs}]",
        bar::human_bytes(used),
        bar::human_bytes(total),
    )
}
