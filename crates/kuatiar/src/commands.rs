//! @file commands.rs
//! @brief Subcommand handlers for `kuatiar`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::process;

use kuatiar_cli::{
    Alert, AlertKind, Bar, BarDirection, BarOptions, BarStyle, Blockquote, CodeBox, CodeBoxOptions,
    ConsoleReporter, PercentPlacement, Pill, Progress, ProgressOptions, TableData, TableRow,
    TableStyleConfig, Theme, TitleOptions,
};

use crate::cli::{Commands, ThemeAction};

pub fn dispatch(reporter: &mut ConsoleReporter, cmd: Commands) {
    match cmd {
        Commands::Theme { action } => handle_theme(reporter, action),
        Commands::Title {
            level,
            color,
            no_rule_after,
            text,
        } => {
            reporter.title_with_options(
                &text.join(" "),
                level,
                TitleOptions {
                    color_token: color.as_deref(),
                    no_rule_after,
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
        Commands::Color {
            token,
            bold,
            no_newline,
            text,
        } => {
            let joined = text.join(" ");
            let painted = if bold {
                reporter.bold(&joined, &token)
            } else {
                reporter.color(&joined, &token)
            };
            if no_newline {
                print!("{painted}");
            } else {
                reporter.write_stdout(&painted);
            }
        }
        Commands::Code {
            lang,
            line_numbers,
            level,
            width,
            code,
        } => {
            reporter.render(&CodeBox::new(
                &code.join(" "),
                CodeBoxOptions {
                    language: lang.as_deref(),
                    line_numbers,
                    level,
                    width,
                },
            ));
        }
        Commands::Quote { level, text } => {
            reporter.render(&Blockquote::new(&text.join(" "), level));
        }
        Commands::Alert {
            kind,
            compact,
            text,
        } => {
            let alert_kind = AlertKind::from_name(&kind);
            reporter.render(&Alert::new(alert_kind, &text.join(" "), compact));
        }
        Commands::Label { token, text } => {
            reporter.render(&Pill::new(&text.join(" "), None, &token));
        }
        Commands::Badge { icon, token, text } => {
            reporter.render(&Pill::new(&text.join(" "), Some(&icon), &token));
        }
        Commands::Bar {
            direction,
            style,
            length,
            ratio,
            token,
            level,
        } => {
            let dir = match direction.trim().to_ascii_lowercase().as_str() {
                "vertical" | "vert" | "v" => BarDirection::Vertical,
                _ => BarDirection::Horizontal,
            };
            let bar_style = match style.trim().to_ascii_lowercase().as_str() {
                "thin" => BarStyle::Thin,
                "fractional" | "frac" => BarStyle::Fractional,
                _ => BarStyle::Strong,
            };
            reporter.render(&Bar::new(BarOptions {
                direction: dir,
                style: bar_style,
                length,
                fill_ratio: ratio,
                color_token: &token,
                level,
                ..Default::default()
            }));
        }
        Commands::Progress {
            value,
            max,
            label,
            placement,
            embedded,
            width,
            token,
            soft,
            hard,
        } => {
            let pct_placement = match placement.trim().to_ascii_lowercase().as_str() {
                "inside" => PercentPlacement::Inside,
                "hidden" | "none" => PercentPlacement::Hidden,
                _ => PercentPlacement::Side,
            };
            reporter.render(&Progress::new(
                value,
                ProgressOptions {
                    max,
                    label: label.as_deref(),
                    percent_placement: pct_placement,
                    embedded,
                    width,
                    color_token: &token,
                    soft_threshold: soft,
                    hard_threshold: hard,
                    thresholds: &[],
                },
            ));
        }
        Commands::Table {
            title,
            headers,
            no_borders,
            key_color,
            rows,
        } => handle_table(
            reporter,
            title,
            &headers,
            no_borders,
            key_color.as_deref(),
            &rows,
        ),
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
            for (name, _src) in kuatiar_cli::colorscheme::list_schemes() {
                if name.eq_ignore_ascii_case(&active) {
                    reporter.item(&format!("{name} (active)"), 1, false, Some("✔"));
                } else {
                    reporter.item(&name, 1, false, None);
                }
            }
        }
        ThemeAction::Load { name } => match kuatiar_cli::colorscheme::resolve_scheme(&name) {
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

fn split_table_row(entry: &str, multi_col_hint: bool) -> Vec<String> {
    let sentinel = "\x00";
    let escaped = entry.replace("\\|", sentinel);
    if escaped.contains('|') {
        return escaped
            .split('|')
            .map(|s| s.replace(sentinel, "|").trim().to_string())
            .collect();
    }
    if multi_col_hint && entry.contains(',') {
        return entry.split(',').map(|s| s.trim().to_string()).collect();
    }
    if let Some((k, v)) = entry.split_once('=') {
        return vec![k.trim().to_string(), v.trim().to_string()];
    }
    if let Some((k, v)) = entry.split_once(':') {
        return vec![k.trim().to_string(), v.trim().to_string()];
    }
    vec![entry.replace(sentinel, "|").trim().to_string()]
}

fn handle_table(
    reporter: &mut ConsoleReporter,
    title: String,
    headers: &str,
    no_borders: bool,
    key_color: Option<&str>,
    rows: &[String],
) {
    let parsed_headers: Vec<String> = if headers.trim().is_empty() {
        Vec::new()
    } else {
        headers.split(',').map(|s| s.trim().to_string()).collect()
    };

    let multi_col_hint = parsed_headers.len() > 2;
    let parsed_rows: Vec<TableRow> = rows
        .iter()
        .map(|entry| {
            let mut cols = split_table_row(entry, multi_col_hint);
            if let (Some(tok), Some(first)) = (key_color, cols.first_mut()) {
                if !tok.trim().is_empty() {
                    *first = reporter.bold(first, tok);
                }
            }
            TableRow(cols)
        })
        .collect();

    let mut cfg = TableStyleConfig::default();
    if no_borders {
        cfg.top_border = "none".to_string();
        cfg.header_line = "none".to_string();
        cfg.bottom_border = "none".to_string();
    }

    reporter.table_with_style(
        &TableData {
            title,
            headers: parsed_headers,
            rows: parsed_rows,
        },
        &cfg,
    );
}
