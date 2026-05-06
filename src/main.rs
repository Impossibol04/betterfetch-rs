mod bar;
mod cache;
mod color;
mod config;
mod logo;
mod modules;
mod palette;
mod render;

use clap::Parser;
use config::Config;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

const VERSION: &str = env!("CARGO_PKG_VERSION");

// ── CLI ───────────────────────────────────────────────────────
#[derive(Parser, Debug)]
#[command(
    name    = "betterfetch",
    version = VERSION,
    about   = "A fast, beautiful system info display — written in Rust.",
    after_help = "\
Themes:  default dracula solarized nord gruvbox catppuccin tokyo tokyodark rose-pine everforest neon
Logos:   auto tux arch debian ubuntu fedora manjaro endeavour gentoo alpine nixos void opensuse kali popos none custom
Modules: os host kernel uptime packages shell terminal display desktop wm gtk icons font cursor
         cpu cpu_temp gpu memory swap disk disk_home network public_ip battery locale weather"
)]
struct Cli {
    /// Color theme
    #[arg(long, value_name = "THEME")]
    theme: Option<String>,

    /// Visual style: minimal|modern|retro|hybrid|neon
    #[arg(long, value_name = "STYLE")]
    style: Option<String>,

    /// Layout mode: normal|compact
    #[arg(long, value_name = "MODE")]
    mode: Option<String>,

    /// Compact layout (alias for --mode compact)
    #[arg(long)]
    compact: bool,

    /// Detail level: balanced|full|ultra
    #[arg(long, value_name = "LEVEL")]
    detail: Option<String>,

    /// Distro logo name
    #[arg(long, value_name = "NAME")]
    logo: Option<String>,

    /// Path to a custom ASCII art logo file
    #[arg(long, value_name = "FILE")]
    logo_file: Option<std::path::PathBuf>,

    /// Override logo color (#rrggbb or name)
    #[arg(long, value_name = "COLOR")]
    logo_color: Option<String>,

    /// Disable Nerd Font icons
    #[arg(long)]
    no_icons: bool,

    /// Force pure ASCII output
    #[arg(long)]
    ascii: bool,

    /// Color palette style: ansi8|ansi16|gradient|none
    #[arg(long, value_name = "STYLE")]
    palette: Option<String>,

    /// Palette block size: small|medium|large
    #[arg(long, value_name = "SIZE")]
    palette_size: Option<String>,

    /// Disable the color palette
    #[arg(long)]
    no_palette: bool,

    /// Explicit module list (comma-separated)
    #[arg(long, value_name = "a,b,...", value_delimiter = ',')]
    modules: Option<Vec<String>>,

    /// Add a module to the active list
    #[arg(long, value_name = "MODULE", action = clap::ArgAction::Append)]
    enable: Vec<String>,

    /// Remove a module from the active list
    #[arg(long, value_name = "MODULE", action = clap::ArgAction::Append)]
    disable: Vec<String>,

    /// Clear disk cache before running
    #[arg(long)]
    refresh: bool,

    /// Print config file path and exit
    #[arg(long)]
    show_config: bool,
}

// ── Entry point ───────────────────────────────────────────────
fn main() {
    let cli = Cli::parse();
    let mut cfg = Config::load();

    // ── Early exits ───────────────────────────────────────
    if cli.show_config {
        if let Some(p) = config::config_path() {
            println!("{}", p.display());
        }
        return;
    }

    // ── Apply CLI overrides ───────────────────────────────
    if let Some(v) = cli.theme        { cfg.theme        = v; }
    if let Some(v) = cli.style        { cfg.style        = v; }
    if let Some(v) = cli.mode         { cfg.mode         = v; }
    if cli.compact                     { cfg.mode         = "compact".into(); }
    if let Some(v) = cli.detail       { cfg.detail       = v; }
    if let Some(v) = cli.logo         { cfg.logo         = v; }
    if let Some(v) = cli.logo_file    { cfg.logo = "custom".into(); cfg.logo_file = Some(v); }
    if let Some(v) = cli.logo_color   { cfg.logo_color   = Some(v); }
    if cli.no_icons                    { cfg.icons        = false; }
    if cli.ascii                       { cfg.ascii = true; cfg.icons = false; }
    if let Some(v) = cli.palette      { cfg.palette      = v; }
    if let Some(v) = cli.palette_size { cfg.palette_size = v; }
    if cli.no_palette                  { cfg.palette      = "none".into(); }

    // ── Module list ───────────────────────────────────────
    let mut active: Vec<String> = cli.modules
        .unwrap_or_else(|| cfg.modules_for_detail());

    for m in &cli.enable  { if !active.contains(m) { active.push(m.clone()); } }
    active.retain(|m| !cli.disable.contains(m));

    if cfg.weather_city.is_some() && !active.contains(&"weather".into()) {
        active.push("weather".into());
    }

    // ── Cache ─────────────────────────────────────────────
    if cli.refresh { cache::Cache::clear(); }
    let _cache = cache::Cache::load(cfg.cache_ttl);

    // ── sysinfo — load only what we need ──────────────────
    let sys = System::new_with_specifics(
        RefreshKind::new()
            .with_memory(MemoryRefreshKind::new().with_ram().with_swap())
            .with_cpu(CpuRefreshKind::new().with_frequency()),
    );

    // ── Identity ──────────────────────────────────────────
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| {
            std::process::Command::new("whoami")
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_else(|| "user".to_string())
        });
    let host = System::host_name().unwrap_or_else(|| "localhost".to_string());

    // ── Logo ──────────────────────────────────────────────
    let color_ref = cfg.logo_color.as_deref();
    let logo = match cfg.logo.as_str() {
        "auto"   => logo::Logo::detect(color_ref, cfg.ascii),
        "custom" => {
            let path = cfg.logo_file.clone().unwrap_or_default();
            logo::Logo::from_file(&path, color_ref)
        }
        "none"   => logo::Logo::none(),
        name     => logo::Logo::load(name, color_ref, cfg.ascii),
    };

    // ── Collect modules ───────────────────────────────────
    let info_lines: Vec<modules::InfoLine> = active
        .iter()
        .filter_map(|name| modules::collect(name, &cfg, &sys))
        .collect();

    // ── Render ───────────────────────────────────────────
    let theme = color::Theme::load(&cfg.theme, cfg.ascii);
    let style = render::Style::from_cfg(&cfg);
    render::render(&user, &host, &logo, &info_lines, &theme, &style, &cfg);
}
