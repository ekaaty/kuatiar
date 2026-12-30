# Project Context — Kuatiar

## Identity & Scope

- **Project Name:** `kuatiar` (v0.10.0)
- **Workspace Crates:**
  - `kuatiar-protocols` (`crates/kuatiar-protocols`) — Pure bidirectional JSONL wire contracts (`kuatiar.outputs.v1` and `kuatiar.actions.v1`)
  - `kuatiar-cli` (`crates/kuatiar-cli`) — Semantic terminal rendering engine (`ReportEngine`), DTO-aligned widgets, pager, and XDG/KDE theme store
  - `kuatiar` (`crates/kuatiar`) — Native CLI rendering helper and bidirectional JSONL pipe executable (`$PREFIX/bin/kuatiar`)
- **Primary Language & Toolchain:** Rust 1.75+ (Edition 2021), Cargo, GNU Make, POSIX sh / Bash, CMake, and REUSE 3.3+
- **License Model:** `Apache-2.0` for source code, build scripts, and wrappers; `CC-BY-4.0` for documentation, manual pages, and agent governance files.

## Architecture & Module Map

- **Core Purpose:** Native semantic CLI/TUI rendering engine, CLI executable (`$PREFIX/bin/kuatiar`), bidirectional JSONL protocol library (`kuatiar.outputs.v1` / `kuatiar.actions.v1`), and multi-language terminal interface abstractor for Ekaaty applications.
- **Directory Layout:**
  - `crates/kuatiar-protocols/src/common.rs` — Schema constants (`OUTPUT_SCHEMA = "kuatiar.outputs.v1"`, `ACTION_SCHEMA = "kuatiar.actions.v1"`, `PROTOCOL_VERSION`) and serde default helpers
  - `crates/kuatiar-protocols/src/semantics.rs` — Closed `SemanticType` (`default`, `notice`, `info`, `hint`, `success`, `warning`, `error`, `critical`, `debug`), `SemanticKind`, `StatusType`, and `AlertType` (`note`, `tip`, `important`, `caution` aliases) decoupled from theme/ANSI colors
  - `crates/kuatiar-protocols/src/outputs/v1/` — `OutputEnvelope`, `OutputDTO` (13 tagged variants), and self-contained output DTOs (`TextDTO`, `QuoteDTO`, `CodeDTO`, `BadgeDTO`, `StatusDTO`, `AlertDTO`, `ProgressDTO`, `PropertyListDTO`, `ListDTO`, `TableDTO`, `FlowDTO`, `RawDataDTO`, `StateDTO`)
  - `crates/kuatiar-protocols/src/actions/v1/` — `ActionEnvelope` (isolating `id` from `target_id` and `correlation_id`), `ActionDTO`, and self-contained action DTOs (`CommandDTO`, `FieldInputDTO`, `FlagToggleDTO`, `SelectionDTO`, `CancelDTO`)
  - `crates/kuatiar-cli/src/build.rs` — Propagates build-time `PREFIX` and `SYSCONFDIR` via `rustc-env` (`KUATIAR_PREFIX`, `KUATIAR_SYSCONFDIR`)
  - `crates/kuatiar-cli/src/config.rs` — Bounded user configuration reader/writer (`~/.config/kuatiar/kuatiar.ini` storing `[Theme] Active=...`, capped at 16 KiB)
  - `crates/kuatiar-cli/src/engine/` — Decoupled rendering core (`Reporter`, `Widget`, `ReportEngine`, `ReportOptions`, `OutputMode`, and `ReportProtocol` for `kuatiar.outputs.v1` ingestion and emission)
  - `crates/kuatiar-cli/src/primitives/` — Reporter-agnostic terminal layout grid (`Cell`, `CellStyle`, `Span`, `SpanRole`, `Row`, `RowSource`, `RowStyle`, `Box`, `BoxSource`, `BoxStyle`)
  - `crates/kuatiar-cli/src/terminal/` — Terminal ANSI definitions (`ansi.rs`: `AnsiColor`, `TerminalBackground` via `COLORFGBG`), WCAG 2.1 contrast and color parsing (`colorutils.rs`), external pager (`pager.rs`: `PagerMode`, `PagerWriter` with 256 KiB pending cap), and ANSI/cell geometry helpers (`termutils.rs`: `sanitize_sgr_only`, `strip_ansi`, `visible_width`, `wrap_visible`)
  - `crates/kuatiar-cli/src/theme/` — Semantic `Theme`, `SymbolSet`, built-in Breeze defaults (`DEFAULT_PALETTE`, `STYLE_DEFAULTS`), unified `.theme` parser (`[General]`, `[Colors]`, `[Styles]`, `[Symbols]`, capped at 64 KiB), KDE Plasma `color-schemes/*.colors` importer (`PlasmaThemeImporter`), and XDG theme discovery/persistence (`store.rs`)
  - `crates/kuatiar-cli/src/widgets/` — 12 DTO-aligned widgets implementing `Widget`:
    - `text/` (`Text` covering `title`, `subtitle`, `rule`, `body`, `caption`, and `boxed`)
    - `quote.rs` (`Quote`)
    - `code.rs` (`Code`)
    - `badge.rs` (`Badge` covering icon badges and text labels)
    - `status.rs` (`Status`, `StatusType`)
    - `alert.rs` (`Alert`, `AlertType`)
    - `progress/` (`Progress` covering linear progress bars and `ProgressRole::Capacity` gauges with `66%`/`90%` threshold bands)
    - `property_list.rs` (`PropertyList`)
    - `list.rs` (`List`)
    - `table.rs` (`Table`)
    - `flow.rs` (`Flow`)
    - `raw_data.rs` (`RawData`)
  - `crates/kuatiar/src/` — Modular CLI binary (`main.rs`, `cli.rs`, `commands.rs`, `pipe.rs`) with global `--pager` and 17 subcommands (`theme`, `color`, `title`, `caption`, `status`, `item`, `line`, `table`, `code`, `quote`, `alert`, `label`, `badge`, `gauge`, `progress`, `flux`, `json`) installed to `$PREFIX/bin/kuatiar`
  - `helpers/` — Multi-language wrappers with `helpers/shell/kuatiar.sh` as the single source of truth (pure POSIX FIFO `kuatiar_begin`/`kuatiar_end` `--pipe` session with deterministic `wait` + pure POSIX ANSI/plain fallback), delegated by `helpers/make/kuatiar.mk` and `helpers/cmake/Kuatiar.cmake`
  - `make/` — Modular GNU Make helper definitions (`make/test_functions.mk`)
  - `tests/` — Cross-language integration suites for Shell (`tests/test_shell.sh`), GNU Make (`tests/Makefile`), and CMake (`tests/CMakeLists.txt`, `tests/cmake_case.cmake`)
  - `man/` — Manual pages (`kuatiar.1`)
- **Runtime Configuration & Theme Paths:**
  - **Active configuration:** `~/.config/kuatiar/kuatiar.ini`
  - **User unified themes:** `~/.local/share/kuatiar/themes/*.theme`
  - **System-wide themes & KDE Plasma schemes:** `$SYSCONFDIR/kuatiar/themes/`, `$PREFIX/share/{kuatiar/themes,color-schemes}/`, and `$XDG_DATA_DIRS/{kuatiar/themes,color-schemes}/`

## Security & Operational Boundaries

- **Privilege Boundary:** Executes strictly as an unprivileged library or user-space CLI binary (`$PREFIX/bin/kuatiar`); performs no privilege escalation, network I/O, or arbitrary command execution.
- **Zero `unsafe` Code:** All workspace crates (`kuatiar-protocols`, `kuatiar-cli`, `kuatiar`) contain zero `unsafe` blocks.
- **Untrusted Inputs:**
  - CLI text arguments, positional inputs, and JSONL stdin lines (`--pipe`, capped at 64 KiB per event) may contain arbitrary control characters or malformed payloads; malformed JSON objects route error diagnostics to `stderr`, non-JSON text lines fall back to informational status lines, and cell rendering sanitizes non-SGR escape sequences.
  - Theme names passed via `--theme` or `KUATIAR_THEME` must reject path traversal (`..`, `/`, `\`) outside configured XDG/FHS directories unless passed as an explicit existing file path.
  - External pager commands (`KUATIAR_PAGER_CMD` / `PAGER`) are validated against path traversal and shell metacharacters before spawning.
  - Shell wrappers (`kuatiar.sh`) validate `${ui}` as a POSIX identifier and `${KUATIAR_FD}` within `3..9` (CWE-78 fail-closed), sanitize tokens and RFC 8259 decimal numbers, escape JSON strings, and separate CLI flags from positional arguments with `--`.
- **Protected Paths:**
  - **Safe to edit on request:** `crates/`, `helpers/`, `make/`, `tests/`, `docs/`, `man/`, `README.md`, `.agents/`
  - **Do not modify without explicit approval:** `LICENSES/`, `REUSE.toml`, `.github/workflows/`

## Engineering Conventions & Quality Gates

- **Current Focus / Milestones:** `v0.10.x stabilization toward v1.0.0 API/ABI freeze (closed SemanticType/StatusType/AlertType contracts, DTO-aligned widgets, ReportEngine/ReportProtocol split, XDG .theme store, pager, and hardened shell/Make/CMake wrappers)`
- **Design Invariants:**
  - **Zero UI/I/O in `kuatiar-protocols`:** Keep `kuatiar-protocols` strictly limited to pure data structures (`serde`, `serde_json`) with closed `SemanticType` semantics and zero ANSI or backend rendering dependencies.
  - **Graceful Degradation:** Must function cleanly in non-TTY headless environments (`KUATIAR_OUTPUT=plain` or `NO_COLOR=1`) and fall back seamlessly in `kuatiar.sh`, `kuatiar.mk`, and `Kuatiar.cmake` if the `kuatiar` binary is absent.
  - **Pure Presentation Layer:** Keep business logic out of `kuatiar-protocols`, `kuatiar-cli`, and `kuatiar`.
  - **Deterministic Testing:** Headless unit and integration tests must run without a live TTY and restore any modified environment variables.
  - **Strict REUSE Compliance:** Every newly created file must include valid `SPDX-FileCopyrightText` and `SPDX-License-Identifier` headers (or be explicitly covered in `REUSE.toml`).

## Verification & Quality Gates

- **Unified Lint Gate:** `make lint` (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `shellcheck -s sh` / `-s bash`, and `reuse lint`)
- **Full Quality Gate:** `make check` (`make lint` + `cargo test --workspace` + Shell/Make/CMake helper integration suites)
- **Visual / Headless Smoke Check:** `cargo run --quiet -p kuatiar-cli --example showcase -- --plain`
