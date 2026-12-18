//! @file commands.rs
//! @brief Subcommand handlers for `kuatiar`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::process;

use kuatiar::{ConsoleReporter, TableData, TableRow, Theme, TitleOptions};

use crate::cli::{Commands, ThemeAction};

pub fn dispatch(reporter: &mut ConsoleReporter, cmd: Commands) {
    match cmd {
        Commands::Theme { action } => handle_theme(reporter, action),
        Commands::Title {
            level,
            color,
            no_sub_line,
            text,
        } => {
            reporter.title_with_options(
                &text.join(" "),
                level,
                TitleOptions {
                    no_sub_line,
                    color_token: color.as_deref(),
                    ..Default::default()
                },
            );
        }
        Commands::Status {
            kind,
            level,
            message,
        } => reporter.status(&kind, &message.join(" "), level),
        Commands::Item {
            level,
            nested,
            symbol,
            message,
        } => reporter.item(&message.join(" "), level, nested, symbol.as_deref()),
        Commands::Line {
            level,
            line_type,
            style,
            color,
        } => reporter.line(
            level,
            color.as_deref(),
            line_type.as_deref(),
            style.as_deref(),
        ),
        Commands::Table {
            title,
            headers,
            rows,
        } => handle_table(reporter, title, &headers, &rows),
        Commands::Flux { label, steps } => reporter.flux_diagram(&steps, &label),
        Commands::Json { payload } => {
            let Ok(val) = serde_json::from_str::<serde_json::Value>(&payload) else {
                reporter.status("error", "Invalid JSON payload passed to kuatiar json", 1);
                process::exit(1);
            };
            if reporter.json_dump(&val).is_err() {
                process::exit(1);
            }
        }
    }
}

fn handle_theme(reporter: &mut ConsoleReporter, action: ThemeAction) {
    match action {
        ThemeAction::List => {
            let active = Theme::default_theme().name;
            reporter.title("Available Color Themes", 0);
            for (name, _src) in kuatiar::colorscheme::list_schemes() {
                if name.eq_ignore_ascii_case(&active) {
                    reporter.item(&format!("{name} (active)"), 1, false, Some("✔"));
                } else {
                    reporter.item(&name, 1, false, None);
                }
            }
        }
        ThemeAction::Load { name } => match kuatiar::colorscheme::resolve_scheme(&name) {
            Ok(loaded) => match loaded.save_to_themerc() {
                Ok(dest) => {
                    *reporter = std::mem::take(reporter).with_theme(loaded.clone());
                    reporter.status(
                        "success",
                        &format!("Loaded theme '{}' -> {}", loaded.name, dest.display()),
                        1,
                    );
                }
                Err(err) => {
                    reporter.status("error", &format!("Failed to write themerc: {err}"), 1);
                    process::exit(1);
                }
            },
            Err(err) => {
                reporter.status("error", &format!("Could not load theme '{name}': {err}"), 1);
                process::exit(1);
            }
        },
    }
}

fn handle_table(reporter: &mut ConsoleReporter, title: String, headers: &str, rows: &[String]) {
    let parsed_headers: Vec<String> = if headers.trim().is_empty() {
        Vec::new()
    } else {
        headers.split(',').map(|s| s.trim().to_string()).collect()
    };

    let parsed_rows: Vec<TableRow> = rows
        .iter()
        .map(|entry| {
            if entry.contains('|') {
                TableRow::from_cols(entry.split('|').map(str::trim))
            } else if parsed_headers.len() > 2 && entry.contains(',') {
                TableRow::from_cols(entry.split(',').map(str::trim))
            } else if let Some((k, v)) = entry.split_once('=') {
                TableRow::new(k.trim(), v.trim())
            } else if let Some((k, v)) = entry.split_once(':') {
                TableRow::new(k.trim(), v.trim())
            } else {
                TableRow::from_cols([entry.trim()])
            }
        })
        .collect();

    reporter.table(&TableData {
        title,
        headers: parsed_headers,
        rows: parsed_rows,
    });
}
