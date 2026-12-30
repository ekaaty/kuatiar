# Kuatiar

**Semantic UI protocol and streaming rendering engine for CLI, TUI, and GUI applications.**

Kuatiar decouples presentation intent from rendering backends. Applications, build systems, and shell scripts emit semantic widgets or versioned JSONL events (`kuatiar.outputs.v1`), while `kuatiar` renders them consistently across TrueColor ANSI terminals, CI/plain logs, external pagers, or desktop frontends.

---

## Architecture (`v0.10.0`)

Kuatiar is organized as a three-crate Rust workspace backed by hardened multi-language wrappers:

- **`kuatiar-protocols`** (`crates/kuatiar-protocols`): Pure bidirectional JSONL wire contracts (`kuatiar.outputs.v1` and `kuatiar.actions.v1`) with a closed `SemanticType` vocabulary (`default`, `notice`, `info`, `hint`, `success`, `warning`, `error`, `critical`, `debug`) and zero ANSI or backend rendering dependencies.
- **`kuatiar-cli`** (`crates/kuatiar-cli`): Terminal rendering engine (`ReportEngine`, `ReportOptions`, `ReportProtocol`), 12 DTO-aligned widgets, external pager integration (`PagerWriter`), and XDG/KDE theme management.
- **`kuatiar`** (`crates/kuatiar`): Native CLI binary and continuous `--pipe` JSONL renderer installed to `$PREFIX/bin/kuatiar`.
- **Multi-Language Wrappers** (`helpers/`): Drop-in `kuatiar.sh` (POSIX `sh` & Bash with persistent FIFO `--pipe` sessions), `kuatiar.mk` (GNU Make), and `Kuatiar.cmake` (CMake).

---

## Key Features

- **12 DTO-Aligned Semantic Widgets:**
  - `Text` (`title`, `subtitle`, `rule`, `body`, `caption`, `boxed`)
  - `Quote` (vertical left accent bar with optional citation)
  - `Code` (tinted container with language header tag and optional line numbers)
  - `Badge` (icon-prefixed `badge` and text `label` pills with WCAG contrast)
  - `Status` (severity routing: `error` and `critical` route automatically to `stderr`)
  - `Alert` (semantic and GitHub-Flavored Markdown callouts: `note`, `tip`, `important`, `warning`, `caution`)
  - `Progress` (linear progress bars with `before`/`after`/`hidden` placement and `ProgressRole::Capacity` gauges with `66%`/`90%` threshold bands)
  - `PropertyList` (aligned key-value telemetry pairs)
  - `List` (ordered and unordered hierarchical lists with configurable glyph levels)
  - `Table` (ANSI-aware dynamic column width calculation, alignment, and border styles)
  - `Flow` (horizontal workflow diagrams with directional arrows)
  - `RawData` (pretty-printed JSON with semantic syntax highlighting)
- **Unified `.theme` & KDE Plasma Support:**
  - Resolves native `.theme` files (`[General]`, `[Colors]`, `[Styles]`, `[Symbols]`) and imports KDE Plasma `color-schemes/*.colors` schemes into `~/.local/share/kuatiar/themes/`, storing the active theme in `~/.config/kuatiar/kuatiar.ini`.
- **Adaptive Contrast & Graceful Degradation:**
  - Computes WCAG 2.1 foreground contrast automatically, detects light/dark terminal polarity non-blockingly via `COLORFGBG`, honors `NO_COLOR`, and degrades cleanly to plain text in non-TTY/CI environments.

---

## Installation

### From Source (Cargo + GNU Make)

```bash
export REPOSITORY="ekaaty/kuatiar"
git clone "https://github.com/${REPOSITORY}.git"
cd kuatiar
make build
sudo make install PREFIX=/usr/local
```

### Installed FHS Layout

| Component | Default Path |
| :--- | :--- |
| CLI Binary | `$PREFIX/bin/kuatiar` |
| Shell Wrapper | `$PREFIX/share/kuatiar/shell/kuatiar.sh` |
| GNU Make Helper | `$PREFIX/include/kuatiar/make/kuatiar.mk` |
| CMake Module | `$PREFIX/share/cmake/Kuatiar/Kuatiar.cmake` |
| Manual Page | `$PREFIX/share/man/man1/kuatiar.1` |

---

## Quick Start

### 1. CLI Commands

```bash
# Section hierarchy & secondary microcopy
kuatiar title -l 0 "Release Pipeline"
kuatiar caption -l 1 "Target cluster: production-eu1"

# Operational status (errors & critical route to stderr automatically)
kuatiar status -t info "Running pre-flight checks..."
kuatiar status -t success "Cluster health verified"

# Capacity gauges (with configurable --soft/--hard thresholds) & progress bars
kuatiar gauge -m 100 -L "Root Volume" --soft 66 --hard 90 72
kuatiar progress -m 100 -L "Artifact Sync" 85

# Multi-column tables, callouts, code blocks & quotes
kuatiar table -L "Services" -H "Unit,State,Memory" \
  -r "api.service|active|128 MiB" \
  -r "worker.service|active|256 MiB"

kuatiar alert -t tip -L "Deployment Ready" -C "All smoke checks passed."
kuatiar code --lang bash -N "kuatiar --pager auto table -H 'Key,Val' -r 'env=prod'"
kuatiar quote -q "Edsger W. Dijkstra" "Simplicity is prerequisite for reliability."
```

### 2. Theme Management

```bash
# List native Kuatiar and importable KDE Plasma themes
kuatiar theme list

# Import/activate a theme in ~/.local/share/kuatiar/themes/ and ~/.config/kuatiar/kuatiar.ini
kuatiar theme load BreezeDark

# Temporary single-command override
kuatiar -T BreezeLight title -l 0 "Light Preview"
```

### 3. Bidirectional JSONL Streaming (`--pipe`)

```bash
# Emit structured kuatiar.outputs.v1 events and render them in real time
KUATIAR_OUTPUT=json kuatiar badge -t success "READY" | kuatiar --pipe
```

### 4. Shell & Bash Integration (`kuatiar.sh`)

```bash
. /usr/local/share/kuatiar/shell/kuatiar.sh

# Open a persistent anonymous FD connected to a single `kuatiar --pipe` process
kuatiar_begin
kuatiar_title -l 0 -- "Deployment"
kuatiar_caption -l 1 -- "Streaming via FD ${KUATIAR_FD}"
kuatiar_info -- "Uploading release bundle..."
kuatiar_gauge -m 100 -L "Storage" 64
kuatiar_success -- "Deployment finished"
kuatiar_end
```

### 5. GNU Make Integration (`kuatiar.mk`)

```makefile
include /usr/local/include/kuatiar/make/kuatiar.mk

deploy:
	@$(call __title,Project Build,0)
	@$(call __caption,Compiling release targets,1)
	@$(call __info,Running quality gates...,1)
	@$(call __progress,100,Build,success)
	@$(call __success,Build complete,1)
```

### 6. CMake Integration (`Kuatiar.cmake`)

```cmake
list(APPEND CMAKE_MODULE_PATH "/usr/local/share/cmake/Kuatiar")
include(Kuatiar)

__title("Configure Project" LEVEL 0 WITH_RULE)
__caption("Resolving system dependencies" LEVEL 1)
__info("Checking toolchain..." LEVEL 1)
__gauge(50 MAX 100 LABEL "Cache")
__success("Configuration complete" LEVEL 1)
```

### 7. Rust Library (`kuatiar-cli`)

```rust
use kuatiar_cli::{Alert, AlertType, ReportEngine, ReportOptions, Status, StatusType, Text, Widget};

fn main() {
    let mut ui = ReportEngine::new(ReportOptions::new());
    Text::title("Service Report", 0).render(&mut ui);
    Text::caption("Generated by kuatiar-cli", 1).render(&mut ui);
    Status::new(StatusType::Success, "All subsystems operational", 1).render(&mut ui);
    Alert::new(AlertType::Note, "Zero warnings detected.", true).render(&mut ui);
}
```

---

## Environment Variables

| Variable | Description | Default |
| :--- | :--- | :--- |
| `KUATIAR_THEME` | Default theme name or `.theme`/`.colors` path | Active theme in `~/.config/kuatiar/kuatiar.ini` |
| `KUATIAR_OUTPUT` | Output mode (`auto`, `rich`, `plain`, `json`) | `auto` |
| `KUATIAR_PAGER` | External pager mode (`never`, `auto`, `always`) | `never` |
| `KUATIAR_PAGER_CMD` | Custom pager executable and flags | `$PAGER` or `less -FRX` |
| `NO_COLOR` | Disables ANSI sequences in `auto` mode | Unset |
| `COLORFGBG` | Terminal background polarity hint (`dark` vs `light`) | Detected from environment |

---

## Development & Quality Gates

```bash
# Format Rust sources across the workspace
make fmt

# Run formatting check, Clippy (-D warnings), ShellCheck, and REUSE license audit
make lint

# Run all linters, Rust workspace tests, and Shell/Make/CMake integration suites
make check

# Run the interactive visual dashboard showcase
make showcase
```

---

## Documentation & Policies

- **Manual Page:** `man 1 kuatiar` ([`man/kuatiar.1`](man/kuatiar.1))
- **Security Policy & CWE Metrics:** [`SECURITY.md`](SECURITY.md)
- **Repository:** `https://github.com/ekaaty/kuatiar`

---

## License

- **Source code, build scripts, and wrappers:** `Apache-2.0` (`LICENSES/Apache-2.0.txt`)
- **Documentation and manual pages:** `CC-BY-4.0` (`LICENSES/CC-BY-4.0.txt`)
