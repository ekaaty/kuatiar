//! @file cli.rs
//! @brief Command-line interface definitions and reporter initialization for `kuatiar-bin`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use clap::{Parser, Subcommand};
use kuatiar_cli::{ConsoleReporter, OutputMode, Theme};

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

    /// Render text styled with a semantic theme token
    Color {
        #[arg(short = 't', long = "token", default_value = "default")]
        token: String,
        #[arg(short = 'b', long)]
        bold: bool,
        #[arg(short = 'n', long)]
        no_newline: bool,
        text: Vec<String>,
    },

    /// Render a semantic section title
    Title {
        #[arg(short = 'l', long, default_value_t = 0)]
        level: isize,
        #[arg(short = 'c', long)]
        color: Option<String>,
        #[arg(long)]
        no_rule_after: bool,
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
        #[arg(long)]
        no_borders: bool,
        #[arg(long)]
        key_color: Option<String>,
        #[arg(short = 'r', long = "row")]
        rows: Vec<String>,
    },

    /// Render a fenced code block container
    Code {
        #[arg(long)]
        lang: Option<String>,
        #[arg(short = 'n', long)]
        line_numbers: bool,
        #[arg(short = 'l', long, default_value_t = 1)]
        level: usize,
        #[arg(short = 'w', long)]
        width: Option<usize>,
        code: Vec<String>,
    },

    /// Render a vertical-accent blockquote
    Quote {
        #[arg(short = 'l', long, default_value_t = 1)]
        level: usize,
        text: Vec<String>,
    },

    /// Render a GitHub-Flavored Markdown semantic callout alert
    Alert {
        #[arg(short = 't', long = "type", default_value = "note")]
        kind: String,
        #[arg(short = 'c', long)]
        compact: bool,
        text: Vec<String>,
    },

    /// Render a contrasting pill label
    Label {
        #[arg(short = 't', long = "token", default_value = "info")]
        token: String,
        text: Vec<String>,
    },

    /// Render an icon-prefixed contrasting badge pill
    Badge {
        #[arg(short = 'i', long, default_value = "✔")]
        icon: String,
        #[arg(short = 't', long = "token", default_value = "success")]
        token: String,
        text: Vec<String>,
    },

    /// Render a horizontal or vertical bar primitive
    Bar {
        #[arg(short = 'd', long, default_value = "horizontal")]
        direction: String,
        #[arg(short = 's', long, default_value = "strong")]
        style: String,
        #[arg(short = 'n', long, default_value_t = 24)]
        length: usize,
        #[arg(short = 'r', long, default_value_t = 1.0)]
        ratio: f64,
        #[arg(short = 't', long = "token", default_value = "highlight")]
        token: String,
        #[arg(short = 'l', long, default_value_t = 1)]
        level: usize,
    },

    /// Render a percentage progress gauge with optional threshold bands
    Progress {
        value: f64,
        #[arg(short = 'm', long, default_value_t = 100.0)]
        max: f64,
        #[arg(short = 'L', long)]
        label: Option<String>,
        #[arg(short = 'p', long, default_value = "side")]
        placement: String,
        #[arg(short = 'e', long)]
        embedded: bool,
        #[arg(short = 'w', long, default_value_t = 24)]
        width: usize,
        #[arg(short = 't', long = "token", default_value = "highlight")]
        token: String,
        #[arg(long)]
        soft: Option<f64>,
        #[arg(long)]
        hard: Option<f64>,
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
            kuatiar_cli::colorscheme::resolve_scheme(spec).unwrap_or_else(|_| Theme::default_theme())
        }
        _ => Theme::default_theme(),
    };

    let mut reporter = ConsoleReporter::new().with_theme(theme);

    let mode = match OutputMode::parse(&cli.output) {
        OutputMode::Auto => OutputMode::from_env(),
        explicit => explicit,
    };
    match mode {
        OutputMode::Rich => reporter = reporter.with_rich(true).with_json(false),
        OutputMode::Plain => reporter = reporter.with_rich(false).with_json(false),
        OutputMode::Json => reporter = reporter.with_json(true),
        OutputMode::Auto => {}
    }

    if let Some(w) = cli.width {
        reporter = reporter.with_width(w);
    }
    reporter
}
