//! @file cli.rs
//! @brief Command-line interface definitions and engine initialization for `kuatiar-bin`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use clap::{Parser, Subcommand};
use kuatiar_cli::theme::store;
use kuatiar_cli::{OutputMode, PagerMode, ReportEngine, ReportOptions};

const KUATIAR_VERSION: &str = match option_env!("KUATIAR_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};

#[derive(Parser)]
#[command(
name = "kuatiar",
version = KUATIAR_VERSION,
about = "Semantic UI protocol and terminal rendering engine for Shell, Make, and CMake"
)]
pub struct Cli {
    /// Temporary theme override (name or path to .theme/.colors)
    #[arg(short = 'T', long, env = "KUATIAR_THEME")]
    pub theme: Option<String>,

    /// Output mode: auto, rich, plain, json
    #[arg(short = 'o', long, env = "KUATIAR_OUTPUT", default_value = "auto")]
    pub output: String,

    /// Pager mode: never, auto, always
    #[arg(long, env = "KUATIAR_PAGER", default_value = "never")]
    pub pager: String,

    /// Override terminal column width
    #[arg(short = 'w', long)]
    pub width: Option<usize>,

    /// Read kuatiar.outputs.v1 JSONL events continuously from stdin
    #[arg(long)]
    pub pipe: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Manage active and available color/symbol themes
    Theme {
        #[command(subcommand)]
        action: ThemeAction,
    },

    /// Render text styled with a semantic type or theme/ANSI color
    Color {
        #[arg(short = 't', long = "type")]
        kind: Option<String>,
        #[arg(short = 'c', long = "color")]
        color: Option<String>,
        #[arg(short = 'b', long)]
        bold: bool,
        #[arg(short = 'n', long)]
        no_newline: bool,
        text: Vec<String>,
    },

    /// Render a semantic section title or subtitle
    Title {
        #[arg(short = 'l', long, default_value_t = 0)]
        level: isize,
        #[arg(short = 'c', long = "color")]
        color: Option<String>,
        #[arg(long)]
        no_rule_after: bool,
        text: Vec<String>,
    },

    /// Render muted secondary microcopy (captions, hints, metadata)
    Caption {
        #[arg(short = 'l', long, default_value_t = 1)]
        level: usize,
        #[arg(short = 't', long = "type")]
        kind: Option<String>,
        #[arg(short = 'c', long = "color")]
        color: Option<String>,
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
        #[arg(short = 'e', long = "embedded")]
        embedded: bool,
        #[arg(short = 'i', long = "icon")]
        icon: Option<String>,
        message: Vec<String>,
    },

    /// Render a horizontal separator rule
    Line {
        #[arg(short = 'l', long, default_value_t = 1)]
        level: isize,
        #[arg(short = 's', long = "style")]
        style: Option<String>,
        #[arg(short = 'W', long = "weight")]
        weight: Option<String>,
        #[arg(short = 'c', long = "color")]
        color: Option<String>,
    },

    /// Render a multi-column table (headers comma-separated, rows separated by '|', ',', or '=')
    Table {
        #[arg(short = 'L', long = "label", default_value = "")]
        label: String,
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
        #[arg(short = 'N', long = "line-numbers")]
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
        #[arg(short = 'q', long = "quote")]
        quote: Option<String>,
        text: Vec<String>,
    },

    /// Render a semantic callout alert
    Alert {
        #[arg(short = 't', long = "type", default_value = "note")]
        kind: String,
        #[arg(short = 'L', long = "label")]
        label: Option<String>,
        #[arg(short = 'C', long = "compact")]
        compact: bool,
        #[arg(short = 'l', long, default_value_t = 1)]
        level: usize,
        text: Vec<String>,
    },

    /// Render a contrasting pill label
    Label {
        #[arg(short = 't', long = "type", default_value = "info")]
        kind: String,
        #[arg(short = 'c', long = "color")]
        color: Option<String>,
        text: Vec<String>,
    },

    /// Render an icon-prefixed contrasting badge pill
    Badge {
        #[arg(short = 'i', long = "icon", default_value = "✔")]
        icon: String,
        #[arg(short = 't', long = "type", default_value = "success")]
        kind: String,
        #[arg(short = 'c', long = "color")]
        color: Option<String>,
        text: Vec<String>,
    },

    /// Render a resource capacity meter gauge (`ProgressRole::Capacity`)
    Gauge {
        value: f64,
        #[arg(short = 'm', long, default_value_t = 100.0)]
        max: f64,
        #[arg(short = 'L', long)]
        label: Option<String>,
        #[arg(short = 'w', long, default_value_t = 24)]
        width: usize,
        #[arg(short = 't', long = "type", default_value = "success")]
        kind: String,
        #[arg(short = 'c', long = "color")]
        color: Option<String>,
        #[arg(long, default_value_t = 66.0)]
        soft: f64,
        #[arg(long, default_value_t = 90.0)]
        hard: f64,
    },

    /// Render a percentage progress bar
    Progress {
        value: f64,
        #[arg(short = 'm', long, default_value_t = 100.0)]
        max: f64,
        #[arg(short = 'L', long)]
        label: Option<String>,
        #[arg(short = 'p', long, default_value = "after")]
        placement: String,
        #[arg(short = 'e', long)]
        embedded: bool,
        #[arg(short = 'w', long, default_value_t = 24)]
        width: usize,
        #[arg(short = 't', long = "type")]
        kind: Option<String>,
        #[arg(short = 'c', long = "color")]
        color: Option<String>,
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
    /// List available native Kuatiar and importable KDE Plasma themes
    List,
    /// Load/import a theme into ~/.local/share/kuatiar/themes/ and activate in kuatiar.ini
    Load { name: String },
}

#[must_use]
pub fn build_engine(cli: &Cli) -> ReportEngine {
    let mut opts = ReportOptions::new();

    let base_theme = kuatiar_cli::Theme::default_theme();
    let mut pending_warn: Option<String> = None;
    let theme = match &cli.theme {
        Some(spec) if !spec.trim().is_empty() => {
            match store::resolve_theme(spec, &base_theme.symbols) {
                Ok(t) => t,
                Err(err) => {
                    pending_warn = Some(format!(
                        "Theme '{spec}' could not be loaded ({err}); falling back to '{}'",
                        base_theme.name
                    ));
                    base_theme
                }
            }
        }
        _ => base_theme,
    };
    opts = opts.with_theme(theme);

    let mode = match OutputMode::parse(&cli.output) {
        OutputMode::Auto => OutputMode::from_env(),
        explicit => explicit,
    };
    opts = opts.with_mode(mode);

    if !cli.pipe && mode != OutputMode::Json {
        let pager = PagerMode::parse(&cli.pager);
        if pager != PagerMode::Never {
            opts = opts.with_pager(pager);
        }
    }

    if let Some(w) = cli.width {
        opts = opts.with_width(w);
    }

    let mut engine = ReportEngine::new(opts);
    if let Some(msg) = pending_warn {
        engine.render(&kuatiar_cli::Status::new(
            kuatiar_protocols::outputs::v1::StatusType::Warning,
            &msg,
            1,
        ));
    }
    engine
}
