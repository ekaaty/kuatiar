//! @file cli.rs
//! @brief Command-line interface definitions and reporter initialization for `kuatiar-bin`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use clap::{Parser, Subcommand};
use kuatiar::{ConsoleReporter, OutputMode, Theme};

const KUATIAR_VERSION: &str = match option_env!("KUATIAR_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

#[derive(Parser)]
#[command(
    name = "kuatiar",
    version = KUATIAR_VERSION,
    about = "Semantic CLI rendering helper for Shell, GNU Make, and CMake"
)]
pub struct Cli {
    /// Temporary theme override (name or path to .colors/.colorscheme)
    #[arg(short = 'T', long, env = "KUATIAR_THEME")]
    pub theme: Option<String>,

    /// Output mode: auto, rich, plain, json
    #[arg(short = 'o', long, env = "KUATIAR_OUTPUT", default_value = "auto")]
    pub output: String,

    /// Override terminal column width
    #[arg(short = 'w', long)]
    pub width: Option<usize>,

    /// Read JSONL events continuously from stdin
    #[arg(long)]
    pub pipe: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Manage active and available color themes
    Theme {
        #[command(subcommand)]
        action: ThemeAction,
    },

    /// Render a semantic section title
    Title {
        #[arg(short = 'l', long, default_value_t = 0)]
        level: isize,
        #[arg(short = 'c', long)]
        color: Option<String>,
        #[arg(long)]
        no_sub_line: bool,
        text: Vec<String>,
    },

    /// Render a semantic status line (routed to stdout or stderr)
    Status {
        #[arg(short = 't', long = "type", default_value = "info")]
        kind: String,
        #[arg(short = 'l', long, default_value_t = 1)]
        level: usize,
        message: Vec<String>,
    },

    /// Render a bulleted progression item
    Item {
        #[arg(short = 'l', long, default_value_t = 1)]
        level: usize,
        #[arg(short = 'n', long)]
        nested: bool,
        #[arg(short = 's', long)]
        symbol: Option<String>,
        message: Vec<String>,
    },

    /// Render a horizontal separator line
    Line {
        #[arg(short = 'l', long, default_value_t = 1)]
        level: isize,
        #[arg(short = 't', long = "type")]
        line_type: Option<String>,
        #[arg(short = 's', long)]
        style: Option<String>,
        #[arg(short = 'c', long)]
        color: Option<String>,
    },

    /// Render a multi-column table (headers comma-separated, rows separated by '|', ',', or '=')
    Table {
        #[arg(long, default_value = "")]
        title: String,
        #[arg(short = 'H', long, default_value = "")]
        headers: String,
        #[arg(short = 'r', long = "row")]
        rows: Vec<String>,
    },

    /// Render a horizontal workflow diagram
    Flux {
        #[arg(short = 'L', long, default_value = "Flux Diagram:")]
        label: String,
        steps: Vec<String>,
    },

    /// Render syntax-highlighted JSON from a string argument
    Json { payload: String },
}

#[derive(Subcommand)]
pub enum ThemeAction {
    /// List available .colors and .colorscheme themes
    List,
    /// Compile and persist a theme into ~/.config/kuatiar/themerc
    Load { name: String },
}

#[must_use]
pub fn build_reporter(cli: &Cli) -> ConsoleReporter {
    let theme = match &cli.theme {
        Some(spec) if !spec.trim().is_empty() => {
            kuatiar::colorscheme::resolve_scheme(spec).unwrap_or_else(|_| Theme::default_theme())
        }
        _ => Theme::default_theme(),
    };

    let mut reporter = ConsoleReporter::new().with_theme(theme);

    match cli.output.trim().to_ascii_lowercase().as_str() {
        "rich" | "ansi" => reporter = reporter.with_rich(true).with_json(false),
        "plain" | "text" => reporter = reporter.with_rich(false).with_json(false),
        "json" | "jsonl" | "gui" => reporter = reporter.with_json(true),
        _ => {
            if OutputMode::from_env() == OutputMode::Json {
                reporter = reporter.with_json(true);
            }
        }
    }

    if let Some(w) = cli.width {
        reporter = reporter.with_width(w);
    }
    reporter
}
