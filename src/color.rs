pub const RESET: &str = "\x1b[0m";
pub const BOLD:  &str = "\x1b[1m";
pub const DIM:   &str = "\x1b[2m";

pub fn fg(hex: &str) -> String {
    let (r, g, b) = parse_hex(hex);
    format!("\x1b[38;2;{r};{g};{b}m")
}

pub fn fg_rgb(r: u8, g: u8, b: u8) -> String {
    format!("\x1b[38;2;{r};{g};{b}m")
}

pub fn green()  -> &'static str { "\x1b[38;5;82m"  }
pub fn yellow() -> &'static str { "\x1b[38;5;220m" }
pub fn red()    -> &'static str { "\x1b[38;5;196m" }

fn parse_hex(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).unwrap_or(0x888888);
    (((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8)
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub logo:  String,
    pub title: String,
    pub label: String,
    pub value: String,
    pub sep:   String,
}

impl Theme {
    pub fn load(name: &str, ascii: bool) -> Self {
        if ascii {
            return Self {
                logo:  String::new(),
                title: BOLD.to_string(),
                label: BOLD.to_string(),
                value: String::new(),
                sep:   DIM.to_string(),
            };
        }
        match name {
            "dracula" => Self {
                logo:  fg("#bd93f9"), title: fg("#ff79c6"),
                label: fg("#8be9fd"), value: fg("#f8f8f2"), sep: fg("#6272a4"),
            },
            "solarized" => Self {
                logo:  fg("#268bd2"), title: fg("#cb4b16"),
                label: fg("#2aa198"), value: fg("#839496"), sep: fg("#586e75"),
            },
            "nord" => Self {
                logo:  fg("#88c0d0"), title: fg("#81a1c1"),
                label: fg("#5e81ac"), value: fg("#eceff4"), sep: fg("#4c566a"),
            },
            "gruvbox" => Self {
                logo:  fg("#d65d0e"), title: fg("#fabd2f"),
                label: fg("#fe8019"), value: fg("#ebdbb2"), sep: fg("#928374"),
            },
            "catppuccin" => Self {
                logo:  fg("#cba6f7"), title: fg("#f38ba8"),
                label: fg("#89dceb"), value: fg("#cdd6f4"), sep: fg("#585b70"),
            },
            "tokyo" => Self {
                logo:  fg("#7aa2f7"), title: fg("#bb9af7"),
                label: fg("#7dcfff"), value: fg("#c0caf5"), sep: fg("#414868"),
            },
            "tokyodark" => Self {
                logo:  fg("#7090d0"), title: fg("#a48cf4"),
                label: fg("#0db9d7"), value: fg("#a9b1d6"), sep: fg("#32344a"),
            },
            "rose-pine" => Self {
                logo:  fg("#c4a7e7"), title: fg("#eb6f92"),
                label: fg("#9ccfd8"), value: fg("#e0def4"), sep: fg("#403d52"),
            },
            "everforest" => Self {
                logo:  fg("#a7c080"), title: fg("#e69875"),
                label: fg("#7fbbb3"), value: fg("#d3c6aa"), sep: fg("#4f5b58"),
            },
            "neon" => Self {
                logo:  fg_rgb(0, 255, 65),   title: fg_rgb(255, 0, 255),
                label: fg_rgb(0, 255, 255),  value: fg_rgb(255, 255, 255),
                sep:   fg_rgb(0, 80, 0),
            },
            _ => Self {
                logo:  "\x1b[36m".to_string(),   title: "\x1b[1;36m".to_string(),
                label: "\x1b[1;36m".to_string(), value: "\x1b[97m".to_string(),
                sep:   "\x1b[38;5;240m".to_string(),
            },
        }
    }
}
