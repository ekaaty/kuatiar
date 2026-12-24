# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

define run_cargo_test
@$(call __info,Running workspace test suite (cargo test)...,2)
@_rc=0; \
_out=$$($(CARGO) test --workspace 2>&1) || _rc=$$?; \
printf '%s\n' "$$_out" | while IFS= read -r _line; do \
	case "$$_line" in \
		"test "*" ... ok") \
			_name=$${_line#test }; \
			$(call __status,success,$${_name% ... ok},3) ;; \
		"test "*" ... FAILED") \
			_name=$${_line#test }; \
			$(call __status,error,$${_name% ... FAILED},3) ;; \
		"test "*" ... ignored") \
			_name=$${_line#test }; \
			$(call __status,warning,$${_name% ... ignored},3) ;; \
	esac; \
done; \
if [ "$$_rc" -ne 0 ]; then \
	printf '%s\n' "$$_out" >&2; \
	exit "$$_rc"; \
fi
@echo
endef

PREFIX     ?= /usr/local
SYSCONFDIR ?= $(if $(filter /usr,$(PREFIX)),/etc,$(PREFIX)/etc)
DESTDIR    ?=

BINDIR     := $(PREFIX)/bin
DATADIR    := $(PREFIX)/share
INCLUDEDIR := $(PREFIX)/include
MANDIR     := $(DATADIR)/man/man1

CMAKEDIR   := $(DATADIR)/cmake/Kuatiar
GMAKEDIR   := $(INCLUDEDIR)/kuatiar/make
SHELLDIR   := $(DATADIR)/kuatiar/shell

CARGO      ?= cargo
INSTALL    ?= install
BIN_SRC    := target/release/kuatiar
comma      := ,

include helpers/make/kuatiar.mk

.DEFAULT_GOAL := help

export PREFIX
export SYSCONFDIR

.PHONY: help build debug check test showcase install uninstall clean

help:
	@$(call __info,Available Make Targets:,1)
	@$(call __help,\
		"" \
		"make build=Compile release binary ($(BIN_SRC))" \
		"make check=Run cargo fmt$(comma) clippy (-D warnings)$(comma) and workspace tests" \
		"make test=Run semantic unit and integration test suite" \
		"make showcase=Run interactive visual showcase example" \
		"make install=Install binary and shell/make/cmake modules" \
		"make uninstall=Remove installed files from PREFIX" \
		"make clean=Remove Cargo build artifacts")
	@echo

build:
	@$(call __title,Building Kuatiar Release,0)
	@$(call __info,Compiling kuatiar in release mode...,1)
	@$(CARGO) build --release --bin kuatiar
	@$(call __success,Binary ready at $(BIN_SRC),1)
	@echo

debug:
	@$(call __title,Building Kuatiar Debug,0)
	@$(call __info,Compiling workspace in debug mode...,1)
	@$(CARGO) build --workspace
	@$(call __success,Debug build completed.,1)
	@echo

test:
	@$(call __title,Test Execution,1)
	$(call run_cargo_test)

check:
	@$(call __title,Kuatiar Quality Gates,0)
	@$(call __title,Static Analysis & Formatting,1)
	@$(call __info,Checking Rust formatting (cargo fmt)...,2)
	@$(CARGO) fmt --all -- --check
	@$(call __info,Running Clippy lints (-D warnings)...,2)
	@$(CARGO) clippy --workspace --all-targets -- -D warnings
	@echo
	@$(call __title,Test Execution,1)
	$(call run_cargo_test)
	@$(call __success,All quality gates verified.,1)
	@echo

showcase:
	@$(call __title,KUATIAR VISUAL SHOWCASE,0)
	@$(call __line,0,solid,strong,)
	@$(CARGO) run --quiet -p kuatiar-cli --example showcase

install: build
	@$(call __title,Installing Kuatiar ($(PREFIX)),0)
	@$(call __title,Filesystem Layout Deployment,1)
	@$(call __info,Installing kuatiar binary to $(DESTDIR)$(BINDIR)/kuatiar...,2)
	@$(INSTALL) -Dm755 "$(BIN_SRC)" "$(DESTDIR)$(BINDIR)/kuatiar"
	@$(call __info,Installing shell/make/cmake modules to $(DESTDIR)$(PREFIX)...,2)
	@$(INSTALL) -Dm644 "helpers/shell/kuatiar.sh" "$(DESTDIR)$(SHELLDIR)/kuatiar.sh"
	@$(INSTALL) -Dm644 "helpers/make/kuatiar.mk" "$(DESTDIR)$(GMAKEDIR)/kuatiar.mk"
	@$(INSTALL) -Dm644 "helpers/make/fallback.mk" "$(DESTDIR)$(GMAKEDIR)/fallback.mk"
	@$(INSTALL) -Dm644 "helpers/cmake/Kuatiar.cmake" "$(DESTDIR)$(CMAKEDIR)/Kuatiar.cmake"
	@$(INSTALL) -Dm644 "man/kuatiar.1" "$(DESTDIR)$(MANDIR)/kuatiar.1"
	@$(call __title,Installation Summary,1)
	@$(call __item,CLI Binary   → $(DESTDIR)$(BINDIR)/kuatiar,2)
	@$(call __item,Shell Helper → $(DESTDIR)$(SHELLDIR)/kuatiar.sh,2)
	@$(call __item,Make Helper  → $(DESTDIR)$(GMAKEDIR)/kuatiar.mk,2)
	@$(call __item,Make Fallback→ $(DESTDIR)$(GMAKEDIR)/fallback.mk,2)
	@$(call __item,CMake Module → $(DESTDIR)$(CMAKEDIR)/Kuatiar.cmake,2)
	@$(call __item,Manual Page  → $(DESTDIR)$(MANDIR)/kuatiar.1,2)
	@$(call __success,Kuatiar installed successfully.,1)
	@echo

uninstall:
	@$(call __title,Uninstalling Kuatiar ($(PREFIX)),0)
	@$(RM) "$(DESTDIR)$(BINDIR)/kuatiar"
	@$(RM) "$(DESTDIR)$(SHELLDIR)/kuatiar.sh"
	@$(RM) "$(DESTDIR)$(GMAKEDIR)/kuatiar.mk"
	@$(RM) "$(DESTDIR)$(GMAKEDIR)/fallback.mk"
	@$(RM) "$(DESTDIR)$(CMAKEDIR)/Kuatiar.cmake"
	@$(RM) "$(DESTDIR)$(MANDIR)/kuatiar.1"
	-@rmdir -p "$(DESTDIR)$(SHELLDIR)" "$(DESTDIR)$(GMAKEDIR)" "$(DESTDIR)$(CMAKEDIR)" "$(DESTDIR)$(DATADIR)" "$(DESTDIR)$(INCLUDEDIR)" 2>/dev/null || true
	@$(call __success,Kuatiar uninstalled.,1)
	@echo

clean:
	@$(call __title,Cleaning Build Artifacts,0)
	@$(CARGO) clean
	@$(call __success,Workspace cleaned.,1)
	@echo
