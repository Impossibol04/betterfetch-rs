PREFIX    ?= /usr/local
DESTDIR   ?=
BINDIR    := $(DESTDIR)$(PREFIX)/bin
TARGET    := $(BINDIR)/betterfetch
BINARY    := target/release/betterfetch
BASH_COMP := $(DESTDIR)$(PREFIX)/share/bash-completion/completions/betterfetch
ZSH_COMP  := $(DESTDIR)$(PREFIX)/share/zsh/site-functions/_betterfetch

.PHONY: all build release install install-user uninstall check clean help

all: release

build:
	cargo build

release:
	cargo build --release
	@printf '[ok]   Binary: %s  (%s)\n' "$(BINARY)" "$$(du -sh $(BINARY) 2>/dev/null | cut -f1)"

install: release
	install -d "$(BINDIR)"
	install -m 755 "$(BINARY)" "$(TARGET)"
	@printf '[ok]   Installed: %s\n' "$(TARGET)"

install-user:
	$(MAKE) PREFIX="$(HOME)/.local" install

uninstall:
	rm -f "$(TARGET)" "$(BASH_COMP)" "$(ZSH_COMP)"
	@echo "[ok]   Uninstalled betterfetch"

check:
	cargo check
	cargo clippy -- -D warnings

clean:
	cargo clean

help:
	@printf 'Targets:\n'
	@printf '  %-24s %s\n' release         'cargo build --release  (default)'
	@printf '  %-24s %s\n' install         'Install to PREFIX/bin  (default: /usr/local)'
	@printf '  %-24s %s\n' install-user    'Install to ~/.local/bin'
	@printf '  %-24s %s\n' uninstall       'Remove binary and completions'
	@printf '  %-24s %s\n' check           'cargo check + clippy'
	@printf '  %-24s %s\n' clean           'cargo clean'
	@printf '\nVariables:\n'
	@printf '  %-24s %s\n' 'PREFIX  (default /usr/local)' 'Install prefix'
	@printf '  %-24s %s\n' 'DESTDIR (default empty)'       'Staging dir for packaging'
