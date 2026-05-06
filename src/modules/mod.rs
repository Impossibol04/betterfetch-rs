pub mod battery;
pub mod cpu;
pub mod cpu_temp;
pub mod desktop;
pub mod disk;
pub mod display;
pub mod gpu;
pub mod gtk;
pub mod host;
pub mod kernel;
pub mod locale;
pub mod memory;
pub mod network;
pub mod os;
pub mod packages;
pub mod shell;
pub mod swap;
pub mod terminal;
pub mod uptime;
pub mod weather;
pub mod wm;

use crate::config::Config;
use sysinfo::System;

/// A single info row: label + value + Nerd Font icon
pub struct InfoLine {
    pub label: String,
    pub value: String,
    pub icon:  &'static str,
}

impl InfoLine {
    pub fn new(label: &str, value: impl Into<String>, icon: &'static str) -> Self {
        Self { label: label.to_string(), value: value.into(), icon }
    }
}

/// Dispatch a module by name.  Returns None if data is unavailable.
pub fn collect(name: &str, cfg: &Config, sys: &System) -> Option<InfoLine> {
    match name {
        "os"        => os::collect(sys),
        "host"      => host::collect(),
        "kernel"    => kernel::collect(),
        "uptime"    => uptime::collect(sys),
        "packages"  => packages::collect(cfg),
        "shell"     => shell::collect(),
        "terminal"  => terminal::collect(),
        "display"   => display::collect(),
        "desktop"   => desktop::collect(),
        "wm"        => wm::collect(),
        "gtk"       => gtk::collect(),
        "icons"     => gtk::icons(),
        "font"      => gtk::font(),
        "cursor"    => gtk::cursor(),
        "cpu"       => cpu::collect(sys, cfg),
        "cpu_temp"  => cpu_temp::collect(),
        "gpu"       => gpu::collect(),
        "memory"    => memory::collect(sys, cfg),
        "swap"      => swap::collect(sys, cfg),
        "disk"      => disk::collect("/", cfg),
        "disk_home" => {
            let home = std::env::var("HOME").unwrap_or_default();
            if home.is_empty() || home == "/" { return None; }
            disk::collect_home(&home, cfg)
        }
        "network"   => network::local(sys),
        "public_ip" => network::public_ip(cfg),
        "battery"   => battery::collect(cfg),
        "locale"    => locale::collect(),
        "weather"   => weather::collect(cfg),
        _           => None,
    }
}
