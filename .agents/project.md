# Project Context — Kuatiar

## Identity & Scope

- **Project Name:** `kuatiar`
- **Workspace Crates:**
  - `kuatiar-protocols` (`crates/kuatiar-protocols`) — Pure bidirectional JSONL wire contracts (`kuatiar.outputs.v1` and `kuatiar.actions.v1`)
  - `kuatiar-cli` (`crates/kuatiar-cli`) — Semantic CLI rendering engine, ANSI widgets, and KDE/Konsole theme loader
  - `kuatiar` (`crates/kuatiar`) — Native CLI rendering helper and bidirectional JSONL pipe executable (`$PREFIX/bin/kuatiar`)
- **Primary Language & Toolchain:** Rust 1.75+ (Edition 2021), Cargo, GNU Make, and REUSE 3.3+
- **License Model:** Dual `Apache-2.0 OR MIT` for source code, build scripts, wrappers, and theme files; `CC-BY-4.0` for documentation, manual pages, and agent governance files.

## Architecture & Module Map

- **Core Purpose:** Native semantic CLI rendering engine, CLI executable (`$PREFIX/bin/kuatiar`), bidirectional JSONL protocol library (`kuatiar.outputs.v1` / `kuatiar.actions.v1`), and multi-language terminal interface abstractor for Ekaaty applications.
- **Directory Layout:**
  - `crates/kuatiar-protocols/src/common.rs` — Schema constants (`OUTPUT_SCHEMA = "kuatiar.outputs.v1"`, `ACTION_SCHEMA = "kuatiar.actions.v1"`, `PROTOCOL_VERSION`) and serde default helpers
  - `crates/kuatiar-protocols/src/tokens.rs` — Closed `SemanticToken` vocabulary (`default`, `muted`, `gray`, `border`, `highlight`, `link`, `info`, `success`, `warning`, `error`, `critical`, `debug`, `title0`–`title5`) without ANSI or hex leakage
  - `crates/kuatiar-protocols/src/outputs/v1/` — `OutputEnvelope`, `OutputDTO` (13 tagged variants with `#[serde(alias = "json")]` on `RawData`), and self-contained output DTOs (`TextDTO`, `QuoteDTO`, `CodeDTO`, `BadgeDTO`, `StatusDTO`, `AlertDTO`, `ProgressDTO`, `PropertyListDTO`, `ListDTO`, `TableDTO`, `FlowDTO`, `RawDataDTO`, `StateDTO`)
  - `crates/kuatiar-protocols/src/actions/v1/` — `ActionEnvelope` (isolating `id` from `target_id` and `correlation_id`), `ActionDTO`, and self-contained action DTOs (`CommandDTO`, `FieldInputDTO`, `FlagToggleDTO`, `SelectionDTO`, `CancelDTO`)
  - `crates/kuatiar-cli/src/build.rs` — Propagates build-time `PREFIX` and `SYSCONFDIR` via `rustc-env` (`KUATIAR_PREFIX`, `KUATIAR_SYSCONFDIR`)
  - `crates/kuatiar-cli/src/primitives/` — Reporter-agnostic terminal grid model (`Cell`, `Span`, `Line`, `Surface`) with decoupled style descriptors
  - `crates/kuatiar-cli/src/widgets/` — Composed widgets implementing `Widget` (`Title`, `Rule`, `List`, `ListItem`, `Pill`, `Flux`, `Bar`, `Progress`, `TextBox`, `Blockquote`, `CodeBox`, `Alert`, `Table`, `JsonDump`)
  - `crates/kuatiar-cli/src/reporter.rs` — Generic `Reporter` and `Widget` traits plus `ConsoleReporter` terminal implementation
  - `crates/kuatiar-cli/src/options.rs` — Builder configuration methods (`with_theme`, `with_writers`, `with_rich`, `with_width`, `with_json`)
  - `crates/kuatiar-cli/src/defaults.rs` — Built-in Breeze fallback palette (`DEFAULT_PALETTE`) and default typographic modifiers (`STYLE_DEFAULTS`)
  - `crates/kuatiar-cli/src/style.rs` — Color parsing (`#RRGGBB`, `#RGB`, ANSI), WCAG 2.1 relative luminance contrast (`contrast_foreground`), `strip_ansi`, `visible_width`, and `wrap_visible`
  - `crates/kuatiar-cli/src/theme.rs` — Semantic `Theme` representation, `.colors`/`.colorscheme` parser (`[Colors:*]` + `[Kuatiar:Styles]`), color tinting (`tint_color`, `tint_background`), and `~/.config/kuatiar/themerc` cache writer
  - `crates/kuatiar-cli/src/colorscheme.rs` — Dynamic theme discovery across user XDG paths, `KUATIAR_SYSCONFDIR`, `KUATIAR_PREFIX`, and `XDG_DATA_DIRS`
  - `crates/kuatiar-cli/src/symbols.rs` — Isolated Unicode glyphs, line styles, title indicators, and status markers
  - `crates/kuatiar-cli/src/protocol.rs` — `OutputMode` resolution (`auto`, `rich`, `plain`, `json`) and legacy/bridged JSONL envelope
  - `crates/kuatiar/src/build.rs` — Embeds Git tag version (`KUATIAR_VERSION`) into the CLI binary at compile time
  - `crates/kuatiar/src/` — Modular CLI binary (`main.rs`, `cli.rs`, `commands.rs`, `pipe.rs`) with 16 subcommands installed to `$PREFIX/bin/kuatiar`
  - `helpers/` — Multi-language wrappers (`shell/kuatiar.sh`, `make/kuatiar.mk`, `make/fallback.mk`, `cmake/Kuatiar.cmake`) with standalone fallbacks
  - `man/` — Manual pages (`kuatiar.1`) and architectural documentation
- **Runtime Configuration & Theme Paths:**
  - **System-wide themes (resolved dynamically):** `$SYSCONFDIR/kuatiar/themes/`, `$PREFIX/share/{kuatiar/themes,color-schemes,konsole}/`, and `$XDG_DATA_DIRS/{kuatiar/themes,color-schemes,konsole}/`
  - **User themes & compiled cache:** `~/.config/kuatiar/themes/`, `~/.local/share/{color-schemes,konsole}/`, and `~/.config/kuatiar/themerc`

## Security & Operational Boundaries

- **Privilege Boundary:** Executes strictly as an unprivileged library or user-space CLI binary (`$PREFIX/bin/kuatiar`); performs no privilege escalation, network I/O, or arbitrary command execution.
- **Untrusted Inputs:**
  - CLI text arguments, positional inputs, and JSONL stdin lines (`--pipe`) may contain arbitrary control characters or malformed payloads; strip or reject invalid escape sequences and malformed JSON cleanly.
  - Theme names passed via `--theme` or `KUATIAR_THEME` must not allow path traversal outside configured XDG/FHS directories unless passed as an explicit existing file path.
  - Never resolve binaries from relative `./target/` paths in installed wrappers (`kuatiar.sh`, `Kuatiar.cmake`, `fallback.mk`) and always separate CLI flags from positional arguments with `--` (CWE-426, CWE-88).
- **Protected Paths:**
  - **Safe to edit on request:** `crates/`, `helpers/`, `docs/`, `man/`, `README.md`, `.agents/`
  - **Do not modify without explicit approval:** `LICENSES/`, `REUSE.toml`, `.github/workflows/`

## Engineering Conventions & Quality Gates

- **Current Focus / Milestones:** `v0.9.89 workspace modularization (kuatiar-protocols, kuatiar-cli, kuatiar) and bidirectional JSONL v1 wire contracts`
- **Design Invariants:**
  - **Zero UI/I/O in `kuatiar-protocols`:** Keep `kuatiar-protocols` strictly limited to pure data structures (`serde`, `serde_json`) with closed `SemanticToken` semantics and zero ANSI or backend rendering dependencies.
  - **Graceful Degradation:** Must function cleanly in non-TTY headless environments (`KUATIAR_OUTPUT=plain` or `NO_COLOR=1`) and fall back seamlessly in `kuatiar.sh`, `kuatiar.mk` (`fallback.mk`), and `Kuatiar.cmake` if the `kuatiar` binary is absent or removed mid-recipe.
  - **Pure Presentation Layer:** Keep business logic out of `kuatiar-protocols`, `kuatiar-cli`, and `kuatiar`.
  - **Deterministic Testing:** Headless unit and integration tests must run without a live TTY and restore any modified environment variables.
  - **Strict REUSE Compliance:** Every newly created file must include valid `SPDX-FileCopyrightText` and `SPDX-License-Identifier` headers (or be explicitly covered in `REUSE.toml`).

## Verification & Quality Gates

- **Format Check:** `cargo fmt --all -- --check`
- **Lint Check:** `cargo clippy --workspace --all-targets -- -D warnings`
- **Test Suite:** `cargo test --workspace`
- **Visual / Headless Smoke Check:** `cargo run --quiet -p kuatiar-cli --example showcase -- --plain`
- **License Audit:** `reuse lint`
