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
- **Core Purpose:** Native semantic CLI rendering engine, CLI executable (`$PREFIX/bin/kuatiar`), and multi-language terminal interface abstractor for Ekaaty applications, providing bottom-up grid primitives, reporter-agnostic widgets, `stdout`/`stderr` status routing, KDE/Konsole `.colors`/`.colorscheme` theme compilation (`~/.config/kuatiar/themerc`), and versioned JSONL streaming (`kuatiar.v1`).
- **Key Modules & Files:**
  - `crates/kuatiar/src/build.rs` — Propagates build-time `PREFIX` and `SYSCONFDIR` via `rustc-env` (`KUATIAR_PREFIX`, `KUATIAR_SYSCONFDIR`)
  - `crates/kuatiar/src/primitives/` — Reporter-agnostic terminal grid model with decoupled style descriptors:
    - `cell.rs` (`Cell`, `CellStyle`) — Atomic terminal cell and SGR/OSC8/contrast style descriptor
    - `span.rs` (`Span`, `SpanStyle`, `SpanRole`) — Inline styled text molecule (`Plain`, `Bold`, `Italic`, `Code`, `Kbd`, `Mark`, `Link`, `Token`)
    - `line.rs` (`Line`, `LineStyle`, `LineSource`, `TextAlign`) — Horizontal cell sequence with alignment, indentation, and ANSI-safe rendering
    - `surface.rs` (`Surface`, `SurfaceStyle`, `SurfaceSource`) — Two-dimensional padded container with background tinting and left accent bar
  - `crates/kuatiar/src/widgets/` — Composed widgets implementing `Widget`:
    - `rule.rs` (`Rule`), `title.rs` (`Title`, `TitleOptions`), `listitem.rs` (`ListItem`, `ListMarker`), `list.rs` (`List`, `ListKind`)
    - `pill.rs` (`Pill`), `flux.rs` (`Flux`), `bar.rs` (`Bar`, `BarOptions`, `BarDirection`, `BarStyle`), `progress.rs` (`Progress`, `ProgressOptions`, `PercentPlacement`)
    - `textbox.rs` (`TextBox`, `TextBoxOptions`), `blockquote.rs` (`Blockquote`), `codebox.rs` (`CodeBox`, `CodeBoxOptions`), `alert.rs` (`Alert`, `AlertKind`)
    - `table.rs` (`Table`, `TableData`, `TableRow`, `TableStyleConfig`), `json_dump.rs` (`JsonDump`)
  - `crates/kuatiar/src/reporter.rs` — Generic `Reporter` and `Widget` traits plus `ConsoleReporter` terminal implementation
  - `crates/kuatiar/src/options.rs` — Builder configuration methods (`with_theme`, `with_writers`, `with_rich`, `with_width`, `with_json`)
  - `crates/kuatiar/src/defaults.rs` — Built-in Breeze fallback palette (`DEFAULT_PALETTE`) and default typographic modifiers (`STYLE_DEFAULTS`)
  - `crates/kuatiar/src/style.rs` — Color parsing (`#RRGGBB`, `#RGB`, ANSI), WCAG 2.1 relative luminance contrast (`contrast_foreground`), `strip_ansi`, `visible_width`, and `wrap_visible`
  - `crates/kuatiar/src/theme.rs` — Semantic `Theme` representation, `.colors`/`.colorscheme` parser (`[Colors:*]` + `[Kuatiar:Styles]`), color tinting (`tint_color`, `tint_background`), and `~/.config/kuatiar/themerc` cache writer
  - `crates/kuatiar/src/colorscheme.rs` — Dynamic theme discovery across user XDG paths, `KUATIAR_SYSCONFDIR`, `KUATIAR_PREFIX`, and `XDG_DATA_DIRS`
  - `crates/kuatiar/src/symbols.rs` — Isolated Unicode glyphs, line styles, title indicators, and status markers
  - `crates/kuatiar/src/protocol.rs` — `OutputMode` resolution (`auto`, `rich`, `plain`, `json`) and `kuatiar.v1` JSONL envelope
  - `crates/kuatiar-bin/src/build.rs` — Embeds Git tag version (`KUATIAR_VERSION`) into the CLI binary at compile time
  - `crates/kuatiar-bin/src/` — Modular CLI binary (`main.rs`, `cli.rs`, `commands.rs`, `pipe.rs`) with 16 subcommands installed to `$PREFIX/bin/kuatiar`
  - `helpers/` — Multi-language wrappers (`shell/kuatiar.sh`, `make/kuatiar.mk`, `make/fallback.mk`, `cmake/Kuatiar.cmake`) with standalone fallbacks
  - `man/` — Manual pages (`kuatiar.1`) and architectural documentation
- **State & Configuration Paths:**
  - **System-wide themes (resolved dynamically):** `$SYSCONFDIR/kuatiar/themes/`, `$PREFIX/share/{kuatiar/themes,color-schemes,konsole}/`, and `$XDG_DATA_DIRS/{kuatiar/themes,color-schemes,konsole}/`
  - **User themes & compiled cache:** `~/.config/kuatiar/themes/`, `~/.local/share/{color-schemes,konsole}/`, and `~/.config/kuatiar/themerc`

---

## 3. Threat Model & Directory Permissions
- **Privilege Boundary:** Executes strictly as an unprivileged library or user-space CLI binary (`$PREFIX/bin/kuatiar`); performs no privilege escalation, network I/O, or arbitrary command execution.
- **Critical Security Invariants:**
  - Never pass user-supplied strings or theme tokens to a shell interpreter (`sh -c`) (CWE-78).
  - Block path traversal (`..`, `/`, `\`) when resolving theme names (`resolve_scheme`) and cap theme file reads at `MAX_THEME_BYTES` (64 KiB) using a fail-closed posture (CWE-22, CWE-400).
  - Cap incoming JSONL stream events in `--pipe` mode at `MAX_PIPE_EVENT_BYTES` (64 KiB) and strip raw ANSI escapes from untrusted table cells (CWE-400, CWE-150).
  - Never resolve binaries from relative `./target/` paths in installed wrappers (`kuatiar.sh`, `Kuatiar.cmake`, `fallback.mk`) and always separate CLI flags from positional arguments with `--` (CWE-426, CWE-88).
  - Ensure zero telemetry and preserve strict `stdout` vs. `stderr` stream separation without leaking sensitive caller payloads.
- **Path Modification Rules:**
  - **Safe to edit on request:** `crates/`, `helpers/`, `docs/`, `man/`
  - **Restricted (requires explicit maintainer approval):** `.github/workflows/`, `Cargo.toml`, `Cargo.lock`, `Makefile`, `REUSE.toml`, `LICENSES/`

---

## 4. Active Roadmap & Known Constraints
- **Current Focus / Milestones:** `v0.9.89 atomic primitives, CLI parity & widget parity across kuatiar-go and kuatiar-py`
- **Architectural Constraints / Non-Goals:**
  - **Constructor & Composition Discipline:** Adhere to [`.agents/best-practices.md`](best-practices.md) — use single parameterized `new(source, style)` constructors, `change(...)` mutators, and keep `primitives/` independent of `Reporter`.
  - **Module Size Discipline:** Keep individual source files cohesive and concise (ideally under ~300 lines), splitting CLI subcommands, defaults, parsers, and stream handlers into focused submodules.
  - **Dynamic Path Resolution:** Never hardcode `/usr` or `/usr/local` in Rust source code or CMake modules; derive paths from `PREFIX` / `SYSCONFDIR`, `XDG_DATA_DIRS`, and `GNUInstallDirs`.
  - **Graceful Degradation:** Must function cleanly in non-TTY headless environments (`KUATIAR_OUTPUT=plain` or `NO_COLOR=1`) and fall back seamlessly in `kuatiar.sh`, `kuatiar.mk` (`fallback.mk`), and `Kuatiar.cmake` if the `kuatiar` binary is absent or removed mid-recipe.
  - **Pure Presentation Layer:** Keep business logic out of `kuatiar` and `kuatiar-bin`.

---

## 5. Project-Specific Verification Commands
Run these commands to validate changes before opening a PR to `devel`:
- **Format Check:** `cargo fmt --all -- --check`
- **Static Analysis:** `cargo clippy --workspace --all-targets -- -D warnings`
- **Test Suite:** `make check` (runs formatting, clippy, and formatted `cargo test --workspace`)
- **Release Binary Build:** `make build`
- **License Audit:** `reuse lint`
- **Visual / Headless Smoke Check:** `cargo run --quiet -p kuatiar --example showcase -- --plain`
