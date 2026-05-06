use crate::color;

pub struct Logo {
    pub lines: Vec<String>,
    pub width: usize,
    pub color: String,
}

impl Logo {
    pub fn none() -> Self {
        Self { lines: vec![], width: 0, color: String::new() }
    }

    pub fn load(name: &str, color_override: Option<&str>, ascii: bool) -> Self {
        let (raw, default_color) = logo_data(name);
        let color = if ascii {
            String::new()
        } else if let Some(c) = color_override {
            color::fg(c)
        } else {
            default_color
        };
        Self::build(raw, color)
    }

    pub fn from_file(path: &std::path::Path, color_override: Option<&str>) -> Self {
        let raw = std::fs::read_to_string(path).unwrap_or_default();
        let color = color_override.map(color::fg).unwrap_or_default();
        Self::build(&raw, color)
    }

    pub fn detect(color_override: Option<&str>, ascii: bool) -> Self {
        let id = std::fs::read_to_string("/etc/os-release")
            .unwrap_or_default()
            .lines()
            .find_map(|l| l.strip_prefix("ID=").map(|v| v.trim_matches('"').to_lowercase()))
            .unwrap_or_else(|| "tux".to_string());
        Self::load(&id, color_override, ascii)
    }

    fn build(raw: &str, color: String) -> Self {
        let lines: Vec<String> = raw.lines().map(str::to_owned).collect();
        let width = lines.iter().map(|l| visible_len(l)).max().unwrap_or(0);
        let lines = lines.into_iter().map(|l| {
            let pad = width.saturating_sub(visible_len(&l));
            format!("{l}{}", " ".repeat(pad))
        }).collect();
        Self { lines, width, color }
    }
}

fn visible_len(s: &str) -> usize {
    let mut n = 0usize;
    let mut esc = false;
    for c in s.chars() {
        if c == '\x1b' { esc = true; continue; }
        if esc { if c == 'm' { esc = false; } continue; }
        n += 1;
    }
    n
}

fn logo_data(name: &str) -> (&'static str, String) {
    match name {
        "arch" => (
r#"        /\
       /  \
      / /\ \
     / /  \ \
    /_/ __ \_\
   (_)/(__\(_)"#, color::fg("#1793d1")),

        "debian" => (
r#"    ,--------,
   / ,------. \
  | |        | |
  | | Debian | |
  | |        | |
   \ '------' /
    '--------'"#, color::fg("#d70751")),

        "ubuntu" => (
r#"       .---.
      /  o  \
     |  \_/  |
  .-' \     / '-.
 /     '---'     \
 '-._________.-'"#, color::fg("#e95420")),

        "fedora" => (
r#"      _____
     / __  \
    / /  \  \
   / /    \  \
   \ \  f /  /
    \ \__/  /
     \______/"#, color::fg("#3c6eb4")),

        "manjaro" => (
r#"  |||  |||  |||
  |||  |||  |||
  |||  |||  |||
  |||        |
  |||  |||  |||
  |||  |||  |||"#, color::fg("#35bf5c")),

        "endeavouros" | "endeavour" => (
r#"      /\
     /  \
    / /\ \
   /  __  \
  / /    \ \
 /_/      \_\"#, color::fg("#7b3fa0")),

        "gentoo" => (
r#"    .-----.
  .'       '.
 /   ( O )   \
|    '---'    |
 \           /
  '._______.' "#, color::fg("#54487a")),

        "alpine" => (
r#"       /\
      /  \
     / /\ \
    / /  \ \
   /_/    \_\
  (_)      (_)"#, color::fg("#0d597f")),

        "nixos" => (
r#"   \  \ /  /
    \  X  /
   / / \ \
  / /   \ \
  \ \   / /
   \ \ / /
    \   /
    / X \"#, color::fg("#7ebae4")),

        "void" => (
r#"    _______
   /  ___  \
  /  / _ \  \
 /  / / \ \  \
 \  \_\_/ /  /
  \  '---'  /
   \_______/"#, color::fg("#478061")),

        "opensuse-leap" | "opensuse-tumbleweed" | "opensuse" => (
r#"    _________
   /         \
  | (o)   (o) |
  |    ___    |
   \_________/"#, color::fg("#73ba25")),

        "kali" => (
r#"    .-------.
   /  .----.  \
  |  / KALI \  |
  |  \      /  |
   \  '----'  /
    '---------'"#, color::fg("#367bf0")),

        "pop" | "pop!_os" | "popos" => (
r#"    _________
   /  _______  \
  |  / POP!\ |  |
  |  \_____/ |  |
   \_________/"#, color::fg("#48b9c7")),

        "none" => ("", String::new()),

        _ /* tux */ => (
r#"     .---.
    /o_o  \
    |:_/   |
   //  \ \ \
  (|    | )
 /'\_   _/`\
 \___)=(___/"#, "\x1b[33m".to_string()),
    }
}
