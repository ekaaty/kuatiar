# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

PREFIX     ?= /usr/local
SYSCONFDIR ?= $(if $(filter /usr,$(PREFIX)),/etc,$(PREFIX)/etc)
DESTDIR    ?=

BINDIR     := $(PREFIX)/bin
DATADIR    := $(PREFIX)/share/kuatiar
THEMEDIR   := $(SYSCONFDIR)/kuatiar/themes

LIBDIR     ?= $(if $(filter /usr,$(PREFIX)),$(shell lib_path="$$(gcc -print-file-name=libc.so.6 2>/dev/null)"; [ -e "$$lib_path" ] && dirname "$$(realpath "$$lib_path")" || echo "/usr/lib"),$(PREFIX)/lib)
CMAKEDIR   := $(LIBDIR)/cmake/Kuatiar

CARGO      ?= cargo
INSTALL    ?= install
BIN_SRC    := target/release/kuatiar

include share/make/kuatiar.mk

.DEFAULT_GOAL := help

export PREFIX
export SYSCONFDIR

.PHONY: help build debug check fmt clippy test showcase install uninstall clean

help:
	$(call ui_title,Kuatiar Rust Build System,0)
	$(call ui_status,info,Workspace configured at PREFIX=$(PREFIX),1)
	$(call ui_table,Available Make Targets,Target,Description,\
		-r "make build=Compile release binary (target/release/kuatiar)" \
		-r "make check=Run cargo fmt / clippy (-D warnings) / workspace tests" \
		-r "make test=Run semantic unit and integration test suite" \
		-r "make showcase=Run interactive visual showcase example" \
		-r "make install=Install binary + shell/make/cmake modules + themes" \
		-r "make uninstall=Remove installed files from PREFIX" \
		-r "make clean=Remove Cargo build artifacts")

build:
	$(call ui_title,Building Kuatiar Release,0)
	$(call ui_flux,Build Pipeline:,Parse Compile Optimize Link)
	$(call __status,info,Compiling kuatiar in release mode...,1)
	@$(CARGO) build --release --bin kuatiar
	$(call __status,success,Binary ready at $(BIN_SRC),1)

debug:
	$(call ui_title,Building Kuatiar Debug,0)
	$(call __status,info,Compiling workspace in debug mode...,1)
	@$(CARGO) build --workspace
	$(call __status,success,Debug build completed.,1)

fmt:
	$(call __status,info,Checking Rust formatting (cargo fmt)...,2)
	@$(CARGO) fmt --all -- --check

clippy:
	$(call __status,info,Running Clippy lints (-D warnings)...,2)
	@$(CARGO) clippy --workspace --all-targets -- -D warnings

test:
	$(call __status,info,Running workspace test suite...,2)
	@$(CARGO) run --quiet -p kuatiar --bin kuatiar-test

check:
	$(call ui_title,Kuatiar Quality Gates,0)
	$(call ui_title,Static Analysis & Formatting,1)
	@$(MAKE) --no-print-directory fmt
	@$(MAKE) --no-print-directory clippy
	$(call ui_title,Test Execution,1)
	@$(MAKE) --no-print-directory test
	$(call __status,success,All quality gates verified.,1)

showcase:
	$(call ui_title,Kuatiar Visual Showcase,0)
	@$(CARGO) run --quiet -p kuatiar --example showcase

install: build
	$(call ui_title,Installing Kuatiar ($(PREFIX)),0)
	$(call ui_title,Filesystem Layout Deployment,1)
	$(call __status,info,Installing kuatiar binary to $(DESTDIR)$(BINDIR)/kuatiar...,2)
	@$(INSTALL) -Dm755 "$(BIN_SRC)" "$(DESTDIR)$(BINDIR)/kuatiar"
	$(call __status,info,Installing shell/make/cmake modules to $(DESTDIR)$(DATADIR)...,2)
	@$(INSTALL) -Dm644 "share/shell/kuatiar.sh" "$(DESTDIR)$(DATADIR)/kuatiar.sh"
	@$(INSTALL) -Dm644 "share/make/kuatiar.mk" "$(DESTDIR)$(DATADIR)/kuatiar.mk"
	@$(INSTALL) -Dm644 "share/cmake/Kuatiar.cmake" "$(DESTDIR)$(CMAKEDIR)/Kuatiar.cmake"
	$(call __status,info,Installing system themes to $(DESTDIR)$(THEMEDIR)...,2)
	$(call ui_table,Installation Summary,Component,Destination,\
		-r "CLI Binary=$(DESTDIR)$(BINDIR)/kuatiar" \
		-r "Shell & Make=$(DESTDIR)$(DATADIR)/" \
		-r "CMake Module=$(DESTDIR)$(CMAKEDIR)/Kuatiar.cmake" \
		-r "System Themes=$(DESTDIR)$(THEMEDIR)/")
	$(call __status,success,Kuatiar installed successfully.,1)

uninstall:
	$(call ui_title,Uninstalling Kuatiar ($(PREFIX)),0)
	@$(RM) "$(DESTDIR)$(BINDIR)/kuatiar"
	@$(RM) "$(DESTDIR)$(DATADIR)/kuatiar.sh"
	@$(RM) "$(DESTDIR)$(DATADIR)/kuatiar.mk"
	@$(RM) "$(DESTDIR)$(CMAKEDIR)/Kuatiar.cmake"
	-@rmdir -p "$(DESTDIR)$(DATADIR)" "$(DESTDIR)$(CMAKEDIR)" "$(DESTDIR)$(THEMEDIR)" 2>/dev/null || true
	$(call __status,success,Kuatiar uninstalled.,1)

clean:
	$(call ui_title,Cleaning Build Artifacts,0)
	@$(CARGO) clean
	$(call __status,success,Workspace cleaned.,1)
