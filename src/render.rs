use crate::{
    color::{Theme, BOLD, RESET},
    config::Config,
    logo::Logo,
    modules::InfoLine,
    palette,
};

pub struct Style {
    pub sep_char:    char,
    pub sep_width:   usize,
    pub label_width: usize,
    pub gap:         usize,
}

impl Style {
    pub fn from_cfg(cfg: &Config) -> Self {
        // Add : (char, usize, usize) to this line exactly:
        let (sc, sw, lw): (char, usize, usize) = match cfg.style.as_str() {
            "minimal" => ('-', 30, 11),
            "retro"   => ('=', 32, 11),
            "neon"    => ('═', 38, 12),
            _         => ('─', 36, 12),
        };
        
        let compact = cfg.mode == "compact";
        Self {
            sep_char:    sc,
            sep_width:   if compact { sw.saturating_sub(4) } else { sw },
            label_width: lw,
            gap:         if compact { 2 } else { 3 },
        }
    }
}

pub fn render(
    user:       &str,
    host:       &str,
    logo:       &Logo,
    info_lines: &[InfoLine],
    theme:      &Theme,
    style:      &Style,
    cfg:        &Config,
) {
    let gap = " ".repeat(style.gap);

    // ── Build rendered info strings ─────────────────────
    let mut rendered: Vec<String> = Vec::new();

    // identity
    rendered.push(format!(
        "{BOLD}{title}{user}@{host}{RESET}",
        title = theme.title,
    ));

    // separator
    let sep: String = std::iter::repeat(style.sep_char).take(style.sep_width).collect();
    rendered.push(format!("{}{sep}{RESET}", theme.sep));

    // module lines
    let term_w      = terminal_width().unwrap_or(120);
    let value_cols  = term_w
        .saturating_sub(logo.width + style.gap + style.label_width + 4)
        .max(20);

    for line in info_lines {
        let icon = if cfg.icons && !cfg.ascii { line.icon } else { "" };
        let lbl  = format!("{icon}{:<lw$}", line.label, lw = style.label_width);
        let val  = if cfg.ascii { ascii_clean(&line.value) } else { line.value.clone() };

        if cfg.wrap && visible_len(&val) > value_cols {
            let parts  = word_wrap(&val, value_cols);
            let indent = " ".repeat(style.label_width + 2);
            for (i, part) in parts.iter().enumerate() {
                if i == 0 {
                    rendered.push(format!(
                        "{lc}{lbl}{RESET} {vc}{part}{RESET}",
                        lc = theme.label, vc = theme.value,
                    ));
                } else {
                    rendered.push(format!(
                        "{lc}{indent}{RESET} {vc}{part}{RESET}",
                        lc = theme.label, vc = theme.value,
                    ));
                }
            }
        } else {
            rendered.push(format!(
                "{lc}{lbl}{RESET} {vc}{val}{RESET}",
                lc = theme.label, vc = theme.value,
            ));
        }
    }

    // ── Interleave logo + info ──────────────────────────
    let blank = " ".repeat(logo.width);
    let max   = logo.lines.len().max(rendered.len());

    for i in 0..max {
        let ll = logo.lines.get(i).map(String::as_str).unwrap_or(&blank);
        let ri = rendered.get(i).map(String::as_str).unwrap_or("");
        if logo.width > 0 {
            println!("{}{ll}{RESET}{gap}{ri}", logo.color);
        } else {
            println!("{ri}");
        }
    }

    // ── Palette ─────────────────────────────────────────
    let pad = if logo.width > 0 { logo.width + style.gap } else { 0 };
    palette::print(&cfg.palette, &cfg.palette_size, cfg.ascii, pad);
    println!();
}

// ── Helpers ───────────────────────────────────────────────────
fn terminal_width() -> Option<usize> {
    if let Ok(c) = std::env::var("COLUMNS") {
        if let Ok(n) = c.parse::<usize>() { return Some(n); }
    }
    std::process::Command::new("tput")
        .arg("cols")
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok())
}

/// Count printable characters (skip ANSI escapes)
fn visible_len(s: &str) -> usize {
    let mut n = 0usize;
    let mut esc = false;
    for c in s.chars() {
        if c == '\x1b'      { esc = true;  continue; }
        if esc              { if c == 'm' { esc = false; } continue; }
        n += 1;
    }
    n
}

fn word_wrap(s: &str, width: usize) -> Vec<String> {
    if visible_len(s) <= width { return vec![s.to_string()]; }
    let mut lines = Vec::new();
    let mut cur = String::new();
    let mut cur_len = 0usize;
    for word in s.split(' ') {
        let wl = visible_len(word);
        if cur_len + wl + 1 > width && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur_len = 0;
        }
        if !cur.is_empty() { cur.push(' '); cur_len += 1; }
        cur.push_str(word);
        cur_len += wl;
    }
    if !cur.is_empty() { lines.push(cur); }
    lines
}

fn ascii_clean(s: &str) -> String {
    s.replace('█', "#").replace('▓', "#").replace('▒', "=").replace('░', "-")
     .replace('─', "-").replace('═', "=")
}
