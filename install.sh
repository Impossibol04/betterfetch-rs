#!/usr/bin/env bash
# BetterFetch — install script (builds from source with cargo)
set -euo pipefail

RED='\033[31m' GRN='\033[32m' YLW='\033[33m' CYN='\033[36m' RST='\033[0m' BLD='\033[1m'
die()  { printf '%b[error]%b %s\n' "$RED" "$RST" "$*" >&2; exit 1; }
info() { printf '%b::%b %s\n'   "$CYN" "$RST" "$*"; }
ok()   { printf '%b[ok]%b   %s\n'  "$GRN" "$RST" "$*"; }
warn() { printf '%b[warn]%b %s\n'  "$YLW" "$RST" "$*"; }

PREFIX="${HOME}/.local"
SYSTEM=0

usage() {
    printf '%bBetterFetch installer%b\n' "$BLD" "$RST"
    printf 'Usage: %s [--prefix DIR] [--system] [--help]\n\n' "${0##*/}"
    printf '  %s%-16s%s%s\n' "$CYN" "--prefix DIR" "$RST" "Install prefix (default: ~/.local)"
    printf '  %s%-16s%s%s\n' "$CYN" "--system"     "$RST" "Shorthand for --prefix /usr/local"
    printf '  %s%-16s%s%s\n' "$CYN" "--help, -h"   "$RST" "Show this help"
    exit 0
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --prefix) [[ -n "${2:-}" ]] || die "--prefix needs an argument"; PREFIX="$2"; shift 2 ;;
        --system) PREFIX="/usr/local"; SYSTEM=1; shift ;;
        -h|--help) usage ;;
        *) die "Unknown option: $1" ;;
    esac
done

BINDIR="${PREFIX}/bin"
TARGET="${BINDIR}/betterfetch"

# Check Rust
command -v cargo >/dev/null 2>&1 || die "Rust not found. Install it: https://rustup.rs"
command -v rustc >/dev/null 2>&1 || die "rustc not found."

info "Rust: $(rustc --version)"
info "Building release binary…"
cargo build --release 2>&1 || die "Build failed"

BINARY="$(pwd)/target/release/betterfetch"
[[ -f "$BINARY" ]] || die "Binary not found at $BINARY"

info "Installing to ${TARGET}…"
mkdir -p "$BINDIR"
if [[ "$SYSTEM" -eq 1 ]]; then
    sudo install -m 755 "$BINARY" "$TARGET"
else
    install -m 755 "$BINARY" "$TARGET"
fi

ok "BetterFetch $(${TARGET} --version 2>/dev/null | head -1) installed at ${TARGET}"
printf '\n'
warn "Make sure ${BINDIR} is in your PATH:"
printf '  export PATH="%s:$PATH"\n' "$BINDIR"
printf '\nRun: %bbetterfetch%b\n' "$GRN" "$RST"
