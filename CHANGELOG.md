# Changelog

All notable changes to BetterFetch are documented here.  
Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [Semantic Versioning](https://semver.org/)

---

## [2.0.0] — 2026-05-02  ← **Full Rust rewrite**

### Changed — architecture
- **Complete rewrite in Rust** — replaces the Bash v1 script entirely.
- Single static binary, no runtime dependencies beyond the OS.
- Compilation with `cargo build --release` (LTO + stripped): ~2-3 MB.
- Startup time: **< 10 ms** (vs ~200 ms for the Bash version on cold cache).
- Memory safety guaranteed at compile time — no segfaults, no buffer overflows.

### Added — modules
| Module | Notes |
|--------|-------|
| `cpu_temp` | hwmon → coretemp → `sensors` fallback |
| `public_ip` | via ipify.org, cached |
| `weather` | wttr.in, set `weather_city` in config |
| `gtk` `icons` `font` `cursor` | from `gtk-3.0/settings.ini` and `gtk-4.0/settings.ini` |
| `display` | Wayland/X11 session type |
| `wm` | detected by scanning `/proc/<pid>/comm` |
| `disk_home` | separate home partition info |
| `locale` | `$LANG` / `$LC_ALL` |

### Added — themes
11 true 24-bit RGB themes: **default, dracula, solarized, nord, gruvbox, catppuccin, tokyo, tokyodark, rose-pine, everforest, neon**.

### Added — logos
14 distro logos with official brand colors, auto-detected from `/etc/os-release`:
arch, debian, ubuntu, fedora, manjaro, endeavour, gentoo, alpine, nixos, void, opensuse, kali, popos, tux.

### Added — config
- TOML config at `~/.config/betterfetch/config.toml` (auto-created on first run).
- Disk cache at `~/.cache/betterfetch/cache_<uid>.toml` (configurable TTL, default 300 s).
- All 25+ modules individually toggleable via `modules = [...]` in config.

### Added — CLI
- `--theme`, `--style`, `--mode`, `--compact`, `--detail` (balanced|full|ultra)
- `--logo`, `--logo-file`, `--logo-color`
- `--modules a,b,c`, `--enable <mod>`, `--disable <mod>`
- `--palette` (ansi8|ansi16|gradient|none), `--palette-size`
- `--no-icons`, `--ascii`, `--no-palette`
- `--refresh` (clear cache), `--show-config`, `--version`, `--help`

### Added — bars
Color-coded progress bars: green < 60%, yellow < 85%, red ≥ 85%.  
Unicode (`█░`) in normal mode, ASCII (`#-`) with `--ascii`.

---

## [1.0.0] — 2026-04-27  ← Bash version

- Single Bash script, 5 themes, 2 logos (tux, arch).
- `Makefile`, `install.sh`, `config.conf.example`, `README.md`.
- Basic cache system (CPU/GPU/packages, 300 s TTL).
