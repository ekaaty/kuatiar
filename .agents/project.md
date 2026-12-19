<!--
SPDX-FileCopyrightText: 2026 Christian Tosta
SPDX-License-Identifier: CC-BY-4.0
-->

# `.agents/project.md` — Project-Specific Governance & Architecture

> Keep this file concise and focused on repository-specific details not covered in [`AGENTS.md`](../AGENTS.md) or [`.agents/index.md`](index.md).

---

## 1. Project Identity
- **Project Name:** `kuatiar`
- **Workspace Crates:** `kuatiar` (`crates/kuatiar`) and `kuatiar-bin` (`crates/kuatiar-bin`)
- **Primary Language(s) & Toolchain:** Rust Edition 2021 (`Cargo.toml`, `rustfmt`, `clippy`), POSIX `sh`/`bash`, GNU Make, CMake
- **Copyright Holder:** `2026 Christian Tosta`
- **SPDX License Identifiers:** `Apache-2.0` (Rust code, scripts, build files) & `CC-BY-4.0` (documentation)
- **Target Platforms:** Cross-platform (Linux / macOS / Headless CI / Early-boot & Container environments)

---

## 2. Domain Architecture & Directory Layout
- **Core Purpose:** Native semantic CLI rendering engine, CLI executable (`$PREFIX/bin/kuatiar`), and multi-language terminal interface abstractor for Ekaaty applications, providing structured hierarchy formatting, `stdout`/`stderr` status routing, KDE/Konsole `.colors`/`.colorscheme` theme compilation (`~/.config/kuatiar/themerc`), and versioned JSONL streaming (`kuatiar.v1`).
- **Key Modules & Files:**
  - `crates/kuatiar/build.rs` — Propagates build-time `PREFIX` and `SYSCONFDIR` via `rustc-env` (`KUATIAR_PREFIX`, `KUATIAR_SYSCONFDIR`)
  - `crates/kuatiar/src/reporter.rs` — Core `ConsoleReporter` engine, 6-level title hierarchy, status routing (`info`, `notice`, `hint`, `success`, `warning`, `error`, `critical`, `debug`), and TTY/headless detection
  - `crates/kuatiar/src/options.rs` — Builder configuration methods (`with_theme`, `with_writers`, `with_rich`, `with_width`, `with_json`) and `TitleOptions`
  - `crates/kuatiar/src/specs.rs` — Semantic status routing specifications (`StatusSpec`) and line glyph mappings
  - `crates/kuatiar/src/defaults.rs` — Built-in Breeze fallback palette (`DEFAULT_PALETTE`) and default typographic modifiers (`STYLE_DEFAULTS`)
  - `crates/kuatiar/src/style.rs` — Terminal color (`#RRGGBB`, `#RGB`, ANSI), typographic modifier parser (`parse_style_expr`), and WCAG luminance contrast helper (`contrast_foreground`)
  - `crates/kuatiar/src/theme.rs` — Semantic `Theme` representation, `.colors`/`.colorscheme` parser (`[Colors:*]` + `[Kuatiar:Styles]`), and `~/.config/kuatiar/themerc` cache writer
  - `crates/kuatiar/src/colorscheme.rs` — Dynamic theme discovery across user XDG paths, `KUATIAR_SYSCONFDIR`, `KUATIAR_PREFIX`, and `XDG_DATA_DIRS`
  - `crates/kuatiar/src/table.rs` — Dynamic N-column table renderer (`TableData`, `TableRow`, `TableStyleConfig`)
  - `crates/kuatiar/src/widgets.rs` — Two-line `flux_diagram` with automatic WCAG luminance contrast and syntax-highlighted `json_dump`
  - `crates/kuatiar/src/symbols.rs` — Isolated Unicode glyphs, line styles, and status markers
  - `crates/kuatiar/src/protocol.rs` — `OutputMode` resolution (`auto`, `rich`, `plain`, `json`) and `kuatiar.v1` JSONL envelope
  - `crates/kuatiar-bin/build.rs` — Embeds Git tag version (`KUATIAR_VERSION`) into the CLI binary at compile time
  - `crates/kuatiar-bin/src/` — Modular CLI binary (`main.rs`, `cli.rs`, `commands.rs`, `pipe.rs`) installed to `$PREFIX/bin/kuatiar`
  - `share/` — Multi-language wrappers (`shell/kuatiar.sh`, `make/kuatiar.mk`, `cmake/Kuatiar.cmake`) with standalone fallbacks
- **State & Configuration Paths:**
  - **System-wide themes (resolved dynamically):** `$SYSCONFDIR/kuatiar/themes/`, `$PREFIX/share/{kuatiar/themes,color-schemes,konsole}/`, and `$XDG_DATA_DIRS/{kuatiar/themes,color-schemes,konsole}/`
  - **User themes & compiled cache:** `~/.config/kuatiar/themes/`, `~/.local/share/{color-schemes,konsole}/`, and `~/.config/kuatiar/themerc`

---

## 3. Threat Model & Directory Permissions
- **Privilege Boundary:** Executes strictly as an unprivileged library or user-space CLI binary (`$PREFIX/bin/kuatiar`); performs no privilege escalation, network I/O, or arbitrary command execution.
- **Critical Security Invariants:**
  - Never pass user-supplied strings or theme tokens to a shell interpreter (`sh -c`) (CWE-78).
  - Block path traversal (`..`, `/`, `\`) when resolving theme names (`resolve_scheme`) and cap theme file reads at `MAX_THEME_BYTES` (64 KiB) using a fail-closed posture (CWE-22, CWE-400).
  - Ensure zero telemetry and preserve strict `stdout` vs. `stderr` stream separation without leaking sensitive caller payloads.
- **Path Modification Rules:**
  - **Safe to edit on request:** `crates/`, `share/`, `docs/`
  - **Restricted (requires explicit maintainer approval):** `.github/workflows/`, `Cargo.toml`, `Cargo.lock`, `Makefile`, `REUSE.toml`, `LICENSES/`

---

## 4. Active Roadmap & Known Constraints
- **Current Focus / Milestones:** `v0.9.88 release parity with kuatiar-py and kuatiar-go`
- **Architectural Constraints / Non-Goals:**
  - **Module Size Discipline:** Keep individual source files cohesive and concise (ideally under ~300 lines), splitting CLI subcommands, defaults, parsers, and stream handlers into focused submodules.
  - **Dynamic Path Resolution:** Never hardcode `/usr` or `/usr/local` in Rust source code or CMake modules; derive paths from `PREFIX` / `SYSCONFDIR`, `XDG_DATA_DIRS`, and `GNUInstallDirs`.
  - **Graceful Degradation:** Must function cleanly in non-TTY headless environments (`KUATIAR_OUTPUT=plain` or `NO_COLOR=1`) and fall back seamlessly in `kuatiar.sh`, `kuatiar.mk`, and `Kuatiar.cmake` if the `kuatiar` binary is absent or removed mid-recipe.
  - **Pure Presentation Layer:** Keep business logic out of `kuatiar` and `kuatiar-bin`.
- **Current Focus / Milestones:** `release parity with kuatiar-go and kuatiar-py`

---

## 5. Project-Specific Verification Commands
Run these commands to validate changes before opening a PR to `devel`:
- **Format Check:** `cargo fmt --all -- --check`
- **Static Analysis:** `cargo clippy --workspace --all-targets -- -D warnings`
- **Test Suite:** `cargo test --workspace` (or `make check`)
- **Release Binary Build:** `make build`
- **License Audit:** `reuse lint`
- **Visual / Headless Smoke Check:** `cargo run --quiet -p kuatiar --example showcase -- --plain`
