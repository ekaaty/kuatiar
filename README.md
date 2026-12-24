# Kuatiar

Semantic CLI rendering engine, native executable, and multi-language terminal interface abstractor, written in Rust.

## Features

- **Atomic Grid Primitives & Decoupled Styles:** Bottom-up terminal rendering model (`Cell`, `Span`, `Line`, `Surface`) paired with decoupled style descriptors (`CellStyle`, `SpanStyle`, `LineStyle`, `SurfaceStyle`) and backend-agnostic `Reporter` / `Widget` traits.
- **Rich Widget Library:** Includes hierarchical `Title`s (`❱❱❱` to `›`), horizontal `Rule`s, ordered/unordered `List`s, status routing, contrasting `Pill` badges, `Flux` workflow diagrams, threshold `Progress` bars, `TextBox`, `Blockquote`, syntax-labeled `CodeBox`, GitHub-Flavored Markdown `Alert`s, dynamic N-column `Table`s, and `JsonDump`.
- **Semantic Status Engine:** Standardized output markers (`info`, `notice`, `hint`, `success`, `warning`, `error`, `critical`, `debug`) with automatic `stdout`/`stderr` routing.
- **Unified KDE/Konsole `.colors` Theme System:** Native support for KDE/Qt `.colors` (with optional `[Kuatiar:Styles]` modifiers) and Konsole `.colorscheme` files, compiled into `~/.config/kuatiar/themerc` via `kuatiar theme load`.
- **Rich, Plain & JSONL Modes:** Renders TrueColor terminal layouts powered by `owo-colors`, degrades cleanly to plain text in non-TTY/CI environments, and emits versioned `kuatiar.v1` JSONL streams for GUI frontends.
- **Universal Shell & Build Integration:** Ships the native `kuatiar` binary alongside drop-in modules for POSIX `sh`/`bash` (`kuatiar.sh`), GNU Make (`kuatiar.mk`), and CMake (`Kuatiar.cmake`).

## Build & Installation

This project targets **Rust 1.75+ (Edition 2021)** and uses Cargo, GNU Make, and [**REUSE**](https://reuse.software) for license compliance.

### 1. Clone and Run Quality Gates

```bash
git clone https://github.com/ekaaty/kuatiar.git
cd kuatiar

# Run formatting, clippy (-D warnings), and headless test suite
make check

# Compile release binary (`target/release/kuatiar`)
make build

# Run interactive visual showcase (add --plain for headless preview)
make showcase

# Audit REUSE & SPDX license compliance
reuse lint
```

### 2. System-Wide FHS Installation

```bash
sudo make install PREFIX=/usr
```

Installed layout:
- Kuatiar executable: `/usr/bin/kuatiar`
- Shell & Bash module: `/usr/share/kuatiar/shell/kuatiar.sh`
- GNU & Make module: `/usr/include/kuatiar/make/kuatiar.mk`
- CMake package module: `/usr/share/cmake/Kuatiar/Kuatiar.cmake`

## Quick Start

### Rust Library

```rust
use kuatiar_cli::{
    Alert, AlertKind, ConsoleReporter, Progress, ProgressOptions, TableData, TableRow, Theme,
};

fn main() {
    let mut ui = ConsoleReporter::new().with_theme(Theme::default_theme());

    ui.title("System Check", 0);
    ui.status("info", "Loading configuration...", 1);
    ui.item("Theme engine initialized", 1, false, None);
    ui.flux_diagram(&["Discover", "Validate", "Build", "Deploy"], "Pipeline:");
    ui.render(&Progress::new(
        85.0,
        ProgressOptions {
            label: Some("Disk"),
            soft_threshold: Some(70.0),
            hard_threshold: Some(90.0),
            ..Default::default()
        },
    ));
    ui.render(&Alert::new(
        AlertKind::Tip,
        "Set KUATIAR_OUTPUT=json to emit structured JSONL events.",
        /* compact */ true,
    ));
    ui.table(&TableData {
        title: "Summary".to_string(),
        headers: vec!["Component".to_string(), "Status".to_string()],
        rows: vec![TableRow::new("Engine", "Ready")],
    });
    ui.status("success", "All checks passed.", 1);
}
```

### Theme Management CLI

```bash
# List available `.colors` and `.colorscheme` palettes
kuatiar theme list

# Compile and persist a theme into ~/.config/kuatiar/themerc
kuatiar theme load OneDark

# Temporary per-command theme or output mode override
KUATIAR_THEME=BreezeDark make showcase
KUATIAR_OUTPUT=json kuatiar status -t info "Structured event"
```

### Shell, GNU Make & CMake Integration

- **Shell (`sh` / `bash`):**
  ```sh
  . /usr/share/kuatiar/shell/kuatiar.sh

  title -l 0 "Deployment"
  info -l 1 "Deploying service 'foobar'"
  success -l 1 "Service ready."
  ```
- **GNU Make (`Makefile`):**
  ```makefile
  include kuatiar/kuatiar.mk

  all:
      @$(call __title,Building Project,0)
      @$(call __status,success,Done.,1)
  ```
- **CMake (`CMakeLists.txt`):**
  ```cmake
  find_package(Kuatiar REQUIRED)

  __title("Configuring Project" LEVEL 0)
  __status("info" "Build type: ${CMAKE_BUILD_TYPE}" LEVEL 1)
  ```

## Native Implementations in Other Languages

Looking for native libraries without spawning the CLI helper binary? Dedicated implementations sharing the same semantic hierarchy and theme model are also available:

- **Go:** [ekaaty/kuatiar-go](https://github.com/ekaaty/kuatiar-go "ekaaty kuatiar-go GitHub") — Native Go rendering engine powered by Lip Gloss.
- **Python:** [ekaaty/kuatiar-py](https://github.com/ekaaty/kuatiar-py "ekaaty kuatiar-py GitHub") — Native Python rendering engine with Rich and headless fallback support.


## License

- **Source Code, Scripts, Build Definitions & Themes:** Licensed under **Apache-2.0** or **MIT** (see `LICENSES/Apache-2.0.txt` and `LICENSES/MIT.txt`).
- **Documentation & Governance Guides:** Licensed under **CC-BY-4.0** (see `LICENSES/CC-BY-4.0.txt`).
