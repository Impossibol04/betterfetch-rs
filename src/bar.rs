use crate::color;

pub fn render(pct: u64, len: usize, ascii: bool) -> String {
    let pct     = pct.min(100);
    let filled  = (pct as usize * len / 100).min(len);
    let empty   = len - filled;
    let fill:  String = std::iter::repeat(if ascii { '#' } else { '█' }).take(filled).collect();
    let blank: String = std::iter::repeat(if ascii { '-' } else { '░' }).take(empty).collect();

    if ascii {
        format!("[{fill}{blank}]")
    } else {
        let bar_color = if pct >= 85 {
            color::red()
        } else if pct >= 60 {
            color::yellow()
        } else {
            color::green()
        };
        format!("[{bar_color}{fill}{dim}{blank}{reset}]",
            dim   = color::DIM,
            reset = color::RESET,
        )
    }
}

pub fn human_bytes(bytes: u64) -> String {
    const K: u64 = 1024;
    const M: u64 = K * 1024;
    const G: u64 = M * 1024;
    if bytes >= G      { format!("{:.1} GiB", bytes as f64 / G as f64) }
    else if bytes >= M { format!("{:.0} MiB", bytes as f64 / M as f64) }
    else if bytes >= K { format!("{:.0} KiB", bytes as f64 / K as f64) }
    else               { format!("{bytes} B") }
}
