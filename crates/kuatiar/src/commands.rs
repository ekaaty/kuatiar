//! @file commands.rs
//! @brief Subcommand handlers for `kuatiar`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::process;

use kuatiar_cli::theme::store;
use kuatiar_cli::{
    Alert, AlertKind, Badge, Code, Flow, KuatiarConfig, List, PercentPlacement, Progress, Quote,
    RawData, ReportEngine, Status, Table, TableStyleConfig, Text, Theme,
};
use kuatiar_protocols::outputs::v1::{ColumnSpec, FlowNode, ListEntry, StatusKind};
use kuatiar_protocols::SemanticToken;

use crate::cli::{Commands, ThemeAction};

pub fn dispatch(engine: &mut ReportEngine, cmd: Commands) {
    match cmd {
        Commands::Theme { action } => handle_theme(engine, action),
        Commands::Title {
            level,
            color,
            no_rule_after,
            text,
        } => {
            let joined = text.join(" ");
            let mut widget = if no_rule_after {
                Text::subtitle(&joined, level)
            } else {
                Text::title(&joined, level)
            };
            if let Some(tok) = color.as_deref().and_then(SemanticToken::from_name) {
                widget = widget.with_token(tok);
            }
            engine.render(&widget);
        }
        Commands::Caption { level, token, text } => {
            let joined = text.join(" ");
            let mut widget = Text::caption(&joined, level);
            if let Some(tok) = token.as_deref().and_then(SemanticToken::from_name) {
                widget = widget.with_token(tok);
            }
            engine.render(&widget);
        }
        Commands::Status {
            kind,
            level,
            message,
        } => {
            engine.render(&Status::new(
                Status::parse_kind(&kind),
                &message.join(" "),
                level,
            ));
        }
        Commands::Item {
            level,
            nested,
            symbol,
            message,
        } => {
            let entry = ListEntry {
                text: message.join(" "),
                nested,
                token: None,
            };
            engine.render(&List::unordered(&[entry], level).with_symbol(symbol.as_deref()));
        }
        Commands::Line {
            level,
            line_type,
            style,
            color,
        } => {
            let tok = color.as_deref().and_then(SemanticToken::from_name);
            engine.render(
                &Text::rule(level, tok).with_rule_styles(line_type.as_deref(), style.as_deref()),
            );
        }
        Commands::Color {
            token,
            bold,
            no_newline,
            text,
        } => {
            let joined = text.join(" ");
            let painted = if bold {
                engine.bold(&joined, &token)
            } else {
                engine.color(&joined, &token)
            };
            if no_newline {
                engine.write_stdout_raw(&painted);
            } else {
                engine.write_stdout(&painted);
            }
        }
        Commands::Code {
            lang,
            line_numbers,
            level,
            width,
            code,
        } => {
            engine.render(
                &Code::new(&code.join(" "))
                    .with_language(lang.as_deref())
                    .with_line_numbers(line_numbers)
                    .with_level(level)
                    .with_width(width),
            );
        }
        Commands::Quote {
            level,
            citation,
            text,
        } => {
            let joined = text.join(" ");
            let mut widget = Quote::new(&joined, level);
            if let Some(cit) = citation.as_deref() {
                widget = widget.with_citation(cit);
            }
            engine.render(&widget);
        }
        Commands::Alert {
            kind,
            title,
            compact,
            text,
        } => {
            let joined = text.join(" ");
            let mut widget = Alert::new(AlertKind::from_name(&kind), &joined, compact);
            if let Some(t) = title.as_deref() {
                widget = widget.with_title(t);
            }
            engine.render(&widget);
        }
        Commands::Label { token, text } => {
            let tok = Theme::parse_semantic_token(&token, SemanticToken::Info);
            engine.render(&Badge::label(&text.join(" "), tok));
        }
        Commands::Badge { icon, token, text } => {
            let tok = Theme::parse_semantic_token(&token, SemanticToken::Success);
            engine.render(&Badge::new(&icon, &text.join(" "), tok));
        }
        Commands::Gauge {
            value,
            max,
            label,
            width,
            token,
        } => {
            let tok = Theme::parse_semantic_token(&token, SemanticToken::Info);
            engine.render(
                &Progress::capacity(value, max, label.as_deref())
                    .with_width(width)
                    .with_token(tok),
            );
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
                "before" => PercentPlacement::Before,
                "hidden" | "none" => PercentPlacement::Hidden,
                _ => PercentPlacement::After,
            };
            let tok = Theme::parse_semantic_token(&token, SemanticToken::Highlight);
            engine.render(
                &Progress::new(value, max, label.as_deref())
                    .with_placement(pct_placement)
                    .with_embedded(embedded)
                    .with_width(width)
                    .with_token(tok)
                    .with_thresholds(soft, hard),
            );
        }
        Commands::Table {
            title,
            headers,
            no_borders,
            key_color,
            rows,
        } => handle_table(
            engine,
            &title,
            &headers,
            no_borders,
            key_color.as_deref(),
            &rows,
        ),
        Commands::Flux { label, steps } => {
            let nodes: Vec<FlowNode> = steps
                .iter()
                .enumerate()
                .map(|(i, s)| FlowNode {
                    id: format!("step_{i}"),
                    label: s.clone(),
                    token: SemanticToken::Title0,
                })
                .collect();
            engine.render(&Flow::new(Some(&label), &nodes));
        }
        Commands::Json { payload } => {
            let Ok(val) = serde_json::from_str::<serde_json::Value>(&payload) else {
                engine.render(&Status::new(
                    StatusKind::Error,
                    "Invalid JSON payload passed to kuatiar json",
                    1,
                ));
                process::exit(1);
            };
            if RawData::new(&val).try_render(engine).is_err() {
                process::exit(1);
            }
        }
    }
}

fn handle_theme(engine: &mut ReportEngine, action: ThemeAction) {
    match action {
        ThemeAction::List => {
            let active = engine.theme.name.clone();
            engine.render(&Text::title("Available Color Themes", 0));
            let entries: Vec<ListEntry> = store::list_themes()
                .into_iter()
                .map(|(name, _src)| {
                    if name.eq_ignore_ascii_case(&active) {
                        ListEntry {
                            text: format!("{name} (active)"),
                            nested: false,
                            token: Some(SemanticToken::Success),
                        }
                    } else {
                        ListEntry {
                            text: name,
                            nested: false,
                            token: None,
                        }
                    }
                })
                .collect();
            engine.render(&List::unordered(&entries, 1));
        }
        ThemeAction::Load { name } => match store::resolve_theme(&name, &engine.theme.symbols) {
            Ok(loaded) => {
                let cfg = KuatiarConfig {
                    active_theme: loaded.name.clone(),
                };
                match cfg.save() {
                    Ok(dest) => {
                        engine.set_theme(loaded.clone());
                        engine.render(&Status::new(
                            StatusKind::Success,
                            &format!("Loaded theme '{}' -> {}", loaded.name, dest.display()),
                            1,
                        ));
                    }
                    Err(err) => {
                        engine.render(&Status::new(
                            StatusKind::Error,
                            &format!("Failed to write kuatiar.ini: {err}"),
                            1,
                        ));
                        process::exit(1);
                    }
                }
            }
            Err(err) => {
                engine.render(&Status::new(
                    StatusKind::Error,
                    &format!("Could not load theme '{name}': {err}"),
                    1,
                ));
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
    engine: &mut ReportEngine,
    title: &str,
    headers: &str,
    no_borders: bool,
    key_color: Option<&str>,
    rows: &[String],
) {
    let parsed_headers: Vec<ColumnSpec> = if headers.trim().is_empty() {
        Vec::new()
    } else {
        headers
            .split(',')
            .map(|s| ColumnSpec {
                label: s.trim().to_string(),
                align: Default::default(),
            })
            .collect()
    };

    let multi_col_hint = parsed_headers.len() > 2;
    let parsed_rows: Vec<Vec<String>> = rows
        .iter()
        .map(|entry| {
            let mut cols = split_table_row(entry, multi_col_hint);
            if let (Some(tok), Some(first)) = (key_color, cols.first_mut()) {
                if !tok.trim().is_empty() {
                    *first = engine.bold(first, tok);
                }
            }
            cols
        })
        .collect();

    let mut cfg = TableStyleConfig::default();
    if no_borders {
        cfg.top_border = "none".to_string();
        cfg.header_line = "none".to_string();
        cfg.bottom_border = "none".to_string();
    }

    engine.render(&Table::new(title, &parsed_headers, &parsed_rows).with_style(cfg));
}
