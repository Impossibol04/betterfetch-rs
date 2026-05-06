use super::InfoLine;
use crate::config::Config;
use std::process::Command;

pub fn collect(cfg: &Config) -> Option<InfoLine> {
    let mut parts: Vec<String> = Vec::new();
    for mgr in &cfg.pkg_managers {
        if let Some(s) = count(mgr) {
            parts.push(s);
        }
    }
    if parts.is_empty() { return None; }
    Some(InfoLine::new("Packages", parts.join(", "), " "))
}

fn count(mgr: &str) -> Option<String> {
    // Check binary exists
    let bin = match mgr {
        "pacman"  => "pacman",
        "dpkg"    => "dpkg-query",
        "rpm"     => "rpm",
        "flatpak" => "flatpak",
        "snap"    => "snap",
        "nix"     => "nix-store",
        "xbps"    => "xbps-query",
        "apk"     => "apk",
        "brew"    => "brew",
        "zypper"  => "zypper",
        "emerge"  => "qlist",
        "pkg"     => "pkg",
        _         => return None,
    };
    if !has_cmd(bin) { return None; }

    let (args, label, header_lines): (&[&str], &str, usize) = match mgr {
        "pacman"  => (&["-Q"],                              "pacman",  0),
        "dpkg"    => (&["-f", ".", "-W"],                   "dpkg",    0),
        "rpm"     => (&["-qa"],                             "rpm",     0),
        "flatpak" => (&["list"],                            "flatpak", 0),
        "snap"    => (&["list"],                            "snap",    1),
        "nix"     => (&["-q", "--requisites", "/run/current-system"], "nix", 0),
        "xbps"    => (&["-l"],                              "xbps",    0),
        "apk"     => (&["info"],                            "apk",     0),
        "brew"    => (&["list"],                            "brew",    0),
        "zypper"  => (&["packages", "--installed-only"],    "zypper",  4),
        "emerge"  => (&["-I"],                              "portage", 0),
        "pkg"     => (&["info"],                            "pkg",     0),
        _         => return None,
    };

    let out = Command::new(bin).args(args).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let n = text.lines().count().saturating_sub(header_lines);
    if n == 0 { return None; }
    Some(format!("{n} ({label})"))
}

fn has_cmd(bin: &str) -> bool {
    Command::new("which").arg(bin).output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
