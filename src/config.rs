use dirs::config_dir;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

fn default_theme()        -> String { "default".into() }
fn default_style()        -> String { "modern".into() }
fn default_mode()         -> String { "normal".into() }
fn default_detail()       -> String { "balanced".into() }
fn default_logo()         -> String { "auto".into() }
fn default_palette()      -> String { "ansi16".into() }
fn default_palette_size() -> String { "medium".into() }
fn default_bar_len()      -> usize  { 14 }
fn default_true()         -> bool   { true }
fn default_false()        -> bool   { false }
fn default_cache_ttl()    -> u64    { 300 }
fn default_pkg_managers() -> Vec<String> {
    ["pacman","dpkg","rpm","flatpak","snap","nix","xbps","apk","brew","zypper","emerge","pkg"]
        .iter().map(|s| s.to_string()).collect()
}
fn default_modules() -> Vec<String> {
    ["os","kernel","uptime","shell","terminal","desktop","cpu","gpu","memory","disk","packages","battery","network"]
        .iter().map(|s| s.to_string()).collect()
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    #[serde(default = "default_theme")]     pub theme: String,
    #[serde(default = "default_style")]     pub style: String,
    #[serde(default = "default_mode")]      pub mode: String,
    #[serde(default = "default_detail")]    pub detail: String,
    #[serde(default = "default_logo")]      pub logo: String,
    #[serde(default)]                       pub logo_file: Option<PathBuf>,
    #[serde(default)]                       pub logo_color: Option<String>,
    #[serde(default = "default_true")]      pub icons: bool,
    #[serde(default = "default_false")]     pub ascii: bool,
    #[serde(default = "default_palette")]   pub palette: String,
    #[serde(default = "default_palette_size")] pub palette_size: String,
    #[serde(default = "default_bar_len")]   pub bar_length: usize,
    #[serde(default = "default_true")]      pub wrap: bool,
    #[serde(default)]                       pub weather_city: Option<String>,
    #[serde(default = "default_modules")]   pub modules: Vec<String>,
    #[serde(default = "default_pkg_managers")] pub pkg_managers: Vec<String>,
    #[serde(default = "default_cache_ttl")] pub cache_ttl: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: default_theme(), style: default_style(),
            mode: default_mode(), detail: default_detail(),
            logo: default_logo(), logo_file: None, logo_color: None,
            icons: true, ascii: false,
            palette: default_palette(), palette_size: default_palette_size(),
            bar_length: default_bar_len(), wrap: true,
            weather_city: None,
            modules: default_modules(), pkg_managers: default_pkg_managers(),
            cache_ttl: default_cache_ttl(),
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let Some(path) = config_path() else { return Self::default() };
        if path.exists() {
            if let Ok(text) = fs::read_to_string(&path) {
                if let Ok(cfg) = toml::from_str::<Config>(&text) {
                    return cfg;
                } else {
                    eprintln!("[betterfetch] Warning: config parse error, using defaults.");
                }
            }
        } else {
            if let Some(dir) = path.parent() { let _ = fs::create_dir_all(dir); }
            let _ = fs::write(&path, EXAMPLE_CONFIG);
        }
        Self::default()
    }

    pub fn modules_for_detail(&self) -> Vec<String> {
        match self.detail.as_str() {
            "full" => ["os","host","kernel","uptime","packages","shell","terminal",
                       "display","desktop","wm","gtk","icons","font","cursor",
                       "cpu","cpu_temp","gpu","memory","swap","disk","disk_home",
                       "network","battery","locale"]
                .iter().map(|s| s.to_string()).collect(),
            "ultra" => ["os","host","kernel","uptime","packages","shell","terminal",
                        "display","desktop","wm","gtk","icons","font","cursor",
                        "cpu","cpu_temp","gpu","memory","swap","disk","disk_home",
                        "network","public_ip","battery","locale","weather"]
                .iter().map(|s| s.to_string()).collect(),
            _ => ["os","kernel","uptime","shell","terminal",
                  "desktop","cpu","gpu","memory","disk","packages","battery","network"]
                .iter().map(|s| s.to_string()).collect(),
        }
    }
}

pub fn config_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("betterfetch").join("config.toml"))
}

pub fn cache_dir() -> Option<PathBuf> {
    dirs::cache_dir().map(|d| d.join("betterfetch"))
}

// Use TWO hashes (r##") so the hex code's "# doesn't break the string
const EXAMPLE_CONFIG: &str = r##"# BetterFetch configuration
# https://github.com/Impossibol04/betterfetch

# Themes: default dracula solarized nord gruvbox catppuccin
#         tokyo tokyodark rose-pine everforest neon
theme = "default"

# Styles: minimal modern retro hybrid neon
style = "modern"

# Mode: normal | compact
mode = "normal"

# Detail level: balanced | full | ultra
detail = "balanced"

# Logo: auto tux arch debian ubuntu fedora manjaro endeavour
#       gentoo alpine nixos void opensuse kali popos none custom
logo = "auto"

# logo_color = "#bd93f9"

icons = true
ascii = false

# Palette: ansi8 | ansi16 | gradient | none
palette = "ansi16"
palette_size = "medium"

bar_length = 14
wrap = true
cache_ttl = 300

# weather_city = "Paris"

modules = [
  "os", "host", "kernel", "uptime", "packages",
  "shell", "terminal", "desktop", "wm",
  "cpu", "cpu_temp", "gpu",
  "memory", "swap", "disk", "disk_home",
  "network", "battery", "locale",
]

pkg_managers = [
  "pacman", "dpkg", "rpm", "flatpak", "snap",
  "nix", "xbps", "apk", "brew", "zypper", "emerge", "pkg",
]
"##; // End with "##;
