# BetterFetch

> **Fastfetch — but better.** System info display written in **Rust**.  
> Single binary · Zero runtime deps · Sub-10ms startup.

**Repo:** [github.com/Impossibol04/betterfetch](https://github.com/Impossibol04/betterfetch)

## With the help of Claude AI !

```
     .---.        impossibol@archlinux
    /o_o  \       ────────────────────────────────────
    |:_/   |       OS        Arch Linux
   //  \ \ \       Kernel    6.8.9-arch1-1 (x86_64)
  (|    | )        Uptime    2d 4h 31m
 /'\_   _/`\       Packages  1842 (pacman)
 \___)=(___/       Shell     zsh 5.9
                   Terminal  kitty
                   DE        Hyprland
                   CPU       AMD Ryzen 7 5800X (8C/16T @ 3.80 GHz)
                   CPU Temp  52.0°C
                   GPU       NVIDIA GeForce RTX 3080
                   Memory    6.2 GiB / 32.0 GiB (19%) [████░░░░░░░░░░]
                   Disk (/)  38 GiB / 512 GiB (7%)  [█░░░░░░░░░░░░░]
                   Battery   87% (Discharging)       [████████████░░]
                   Network   192.168.1.42 (enp4s0)
```

---

## Why Rust and not C like fastfetch?

| | C (fastfetch) | **Rust (BetterFetch)** |
|---|---|---|
| Speed | ⚡ max | ⚡ identical |
| Memory safety | ❌ manual / segfaults possible | ✅ guaranteed at compile time |
| Build system | CMake + ninja (complex) | `cargo build --release` (one command) |
| Adding a module | edit multiple C files | create one `.rs` file + 1 line in `mod.rs` |
| Cross-platform | Linux only | Linux · macOS · Windows |

---

## Features

- **14 distro logos** auto-detected from `/etc/os-release` with brand colors
- **11 themes** — 24-bit RGB: default, dracula, nord, gruvbox, catppuccin, tokyo, tokyodark, rose-pine, everforest, solarized, neon
- **5 visual styles** — minimal, modern, retro, hybrid, neon
- **Color bars** — green / yellow / red thresholds for RAM, swap, disk, battery
- **25+ modules** — every piece of info you'd want
- **CPU temperature** — hwmon → coretemp → `sensors`
- **WM detection** — scans `/proc/<pid>/comm` for known window managers
- **TOML config** — auto-created at `~/.config/betterfetch/config.toml`
- **Disk cache** — `~/.cache/betterfetch/cache_<uid>.toml`, configurable TTL
- **Shell completions** — built into `clap`

---

## Requirements

| Requirement | Notes |
|-------------|-------|
| **Rust 1.75+** | `rustup` recommended |
| `lspci` | GPU detection (optional, `pciutils` package) |
| `curl` | Public IP + weather modules (optional) |
| **Nerd Font** | For icons — use `--no-icons` without one |

---

## Quick start

### 1. Install Rust (if needed)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 2. Build

```bash
git clone https://github.com/Impossibol04/betterfetch.git
cd betterfetch
cargo build --release
```

The binary is at `target/release/betterfetch`.

### 3. Install

```bash
# Option A — installer script (user install, no sudo)
./install.sh

# Option B — Make (user install)
make install-user          # → ~/.local/bin/betterfetch

# Option C — Make (system install)
sudo make install          # → /usr/local/bin/betterfetch

# Option D — manual
cp target/release/betterfetch ~/.local/bin/
```

Add to PATH if needed:
```bash
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
```

---

## Usage

```bash
betterfetch                              # auto everything
betterfetch --theme dracula
betterfetch --logo arch --theme nord
betterfetch --detail full
betterfetch --detail ultra               # every module including weather
betterfetch --palette gradient
betterfetch --disable gpu --disable swap
betterfetch --enable public_ip
betterfetch --modules os,cpu,memory,disk # explicit list
betterfetch --compact                    # tight layout
betterfetch --no-icons                   # no Nerd Font needed
betterfetch --ascii                      # pure ASCII
betterfetch --refresh                    # clear cache + run
betterfetch --show-config               # print config path
betterfetch --version
betterfetch --help
```

Run on every terminal open — add to `~/.bashrc` / `~/.zshrc`:
```bash
[[ $- == *i* ]] && betterfetch
```

---

## Configuration

Auto-created at **`~/.config/betterfetch/config.toml`** on first run.

```toml
# Themes: default dracula solarized nord gruvbox catppuccin
#         tokyo tokyodark rose-pine everforest neon
theme = "default"

# Styles: minimal modern retro hybrid neon
style = "modern"

# Mode: normal | compact
mode = "normal"

# Detail: balanced | full | ultra
detail = "balanced"

# Logo: auto tux arch debian ubuntu fedora manjaro endeavour
#       gentoo alpine nixos void opensuse kali popos none custom
logo = "auto"
# logo_color = "#bd93f9"    # hex color override

icons        = true
ascii        = false
palette      = "ansi16"     # ansi8 | ansi16 | gradient | none
palette_size = "medium"     # small | medium | large
bar_length   = 14
wrap         = true
cache_ttl    = 300

# weather_city = "Paris"    # uncomment to enable weather module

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
```

---

## All modules

| Name | Label | Description |
|------|-------|-------------|
| `os` | OS | OS pretty name from `/etc/os-release` |
| `host` | Host | Machine vendor + model from DMI |
| `kernel` | Kernel | Kernel version + architecture |
| `uptime` | Uptime | `2d 4h 31m` format |
| `packages` | Packages | All detected managers shown together |
| `shell` | Shell | Shell name + version |
| `terminal` | Terminal | `$TERM_PROGRAM` or `$TERM` |
| `display` | Display | `$DISPLAY` + Wayland/X11 type |
| `desktop` | DE | `$XDG_CURRENT_DESKTOP` |
| `wm` | WM | Detected from running processes |
| `gtk` | GTK Theme | From `gtk-3.0/settings.ini` |
| `icons` | Icons | Icon theme |
| `font` | Font | GTK font or `fc-match` |
| `cursor` | Cursor | Cursor theme |
| `cpu` | CPU | Model, cores, threads, frequency |
| `cpu_temp` | CPU Temp | hwmon → coretemp → sensors |
| `gpu` | GPU | lspci → DRM → vcgencmd (RPi) |
| `memory` | Memory | Used / Total + colored bar |
| `swap` | Swap | Used / Total + colored bar |
| `disk` | Disk (/) | Root partition + colored bar |
| `disk_home` | Disk (home) | Home partition + colored bar |
| `network` | Local IP | IP + interface from `/proc/net/route` |
| `public_ip` | Public IP | ipify.org (cached) |
| `battery` | Battery | %, status, dynamic icon + bar |
| `locale` | Locale | `$LANG` |
| `weather` | Weather | wttr.in (set `weather_city`) |

---

## Project structure

```
src/
├── main.rs          — CLI (clap), wiring, sysinfo init
├── color.rs         — 11 themes, 24-bit fg_rgb(), ANSI constants
├── bar.rs           — colored bars, human_bytes()
├── logo.rs          — 14 logos, auto-detect, custom file
├── config.rs        — TOML config (serde), default generation
├── cache.rs         — disk cache (TOML, TTL)
├── render.rs        — layout engine: logo ↔ info, word-wrap
├── palette.rs       — ANSI 8/16/gradient color swatch
└── modules/
    ├── mod.rs       — registry, InfoLine struct, dispatch
    ├── os.rs        ├── host.rs     ├── kernel.rs
    ├── uptime.rs    ├── packages.rs ├── shell.rs
    ├── terminal.rs  ├── display.rs  ├── desktop.rs
    ├── wm.rs        ├── gtk.rs      ├── cpu.rs
    ├── cpu_temp.rs  ├── gpu.rs      ├── memory.rs
    ├── swap.rs      ├── disk.rs     ├── network.rs
    ├── battery.rs   ├── locale.rs   └── weather.rs
```

---

## Development

```bash
cargo check            # fast type-check
cargo clippy           # lints
cargo build --release  # optimized binary
make check             # check + clippy
make clean             # remove target/
```

---

> Developed with ❤️ by [Impossibol](https://github.com/Impossibol04)
