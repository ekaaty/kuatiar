//! @file commands.rs
//! @brief Subcommand handlers for `kuatiar`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::process;

use kuatiar_cli::theme::store;
use kuatiar_cli::{
    is_valid_color_spec, Alert, AlertType, Badge, Code, Flow, KuatiarConfig, List,
    PercentPlacement, Progress, Quote, RawData, ReportEngine, Status, StatusType, Table,
    TableStyleConfig, Text,
};
use kuatiar_protocols::outputs::v1::{ColumnSpec, FlowNode, ListEntry};
use kuatiar_protocols::SemanticType;

use crate::cli::{Commands, ThemeAction};

fn fail_cli(engine: &mut ReportEngine, msg: &str) -> ! {
    engine.render(&Status::new(StatusType::Error, msg, 1));
    process::exit(2);
}

fn parse_state_type_or_exit(engine: &mut ReportEngine, raw: &str) -> SemanticType {
    SemanticType::from_state_name(raw).unwrap_or_else(|| {
        fail_cli(
            engine,
            &format!(
                "Invalid semantic type '{raw}' (expected: notice, info, hint, success, warning, error, critical, debug)"
            ),
        )
    })
}

fn parse_color_or_exit(engine: &mut ReportEngine, raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    if !is_valid_color_spec(&trimmed) && !engine.theme.colors.contains_key(&trimmed) {
        fail_cli(
            engine,
            &format!(
                "Invalid color '{raw}' (expected semantic type, theme palette key, ANSI color, or #rrggbb)"
            ),
        );
    }
    trimmed
}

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
            let clean_color = color.as_deref().map(|c| parse_color_or_exit(engine, c));
            if let Some(ref c) = clean_color {
                widget = widget.with_color(c);
            }
            engine.render(&widget);
        }
        Commands::Caption {
            level,
            kind,
            color,
            text,
        } => {
            let joined = text.join(" ");
            let mut widget = Text::caption(&joined, level);
            if let Some(k) = kind.as_deref() {
                widget = widget.with_type(parse_state_type_or_exit(engine, k));
            }
            let clean_color = color.as_deref().map(|c| parse_color_or_exit(engine, c));
            if let Some(ref c) = clean_color {
                widget = widget.with_color(c);
            }
            engine.render(&widget);
        }
        Commands::Status {
            kind,
            level,
            message,
        } => {
            let parsed = StatusType::parse_strict(&kind).unwrap_or_else(|| {
                fail_cli(
                    engine,
                    &format!(
                        "Invalid status type '{kind}' (expected: notice, info, hint, success, warning, error, critical, debug)"
                    ),
                )
            });
            engine.render(&Status::new(parsed, &message.join(" "), level));
        }
        Commands::Item {
            level,
            embedded,
            icon,
            message,
        } => {
            let entry = ListEntry {
                text: message.join(" "),
                nested: embedded,
                semantic_type: None,
            };
            engine.render(&List::unordered(&[entry], level).with_symbol(icon.as_deref()));
        }
        Commands::Line {
            level,
            style,
            weight,
            color,
        } => {
            let clean_color = color.as_deref().map(|c| parse_color_or_exit(engine, c));
            let mut widget =
                Text::rule(level, None).with_rule_styles(style.as_deref(), weight.as_deref());
            if let Some(ref c) = clean_color {
                widget = widget.with_color(c);
            }
            engine.render(&widget);
        }
        Commands::Color {
            kind,
            color,
            bold,
            no_newline,
            text,
        } => {
            let resolved = if let Some(c) = color.as_deref() {
                parse_color_or_exit(engine, c)
            } else if let Some(k) = kind.as_deref() {
                parse_state_type_or_exit(engine, k).as_str().to_string()
            } else {
                "default".to_string()
            };
            let joined = text.join(" ");
            let painted = if bold {
                engine.bold(&joined, &resolved)
            } else {
                engine.color(&joined, &resolved)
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
        Commands::Quote { level, quote, text } => {
            let joined = text.join(" ");
            let mut widget = Quote::new(&joined, level);
            if let Some(q) = quote.as_deref() {
                widget = widget.with_citation(q);
            }
            engine.render(&widget);
        }
        Commands::Alert {
            kind,
            label,
            compact,
            level,
            text,
        } => {
            let parsed = AlertType::parse_strict(&kind).unwrap_or_else(|| {
                fail_cli(
                    engine,
                    &format!(
                        "Invalid alert type '{kind}' (expected: notice, info, hint, success, warning, error, critical, debug, note, tip, important, caution)"
                    ),
                )
            });
            let joined = text.join(" ");
            let mut widget = Alert::new(parsed, &joined, compact).with_level(level);
            if let Some(lbl) = label.as_deref() {
                widget = widget.with_title(lbl);
            }
            engine.render(&widget);
        }
        Commands::Label { kind, color, text } => {
            let sem = parse_state_type_or_exit(engine, &kind);
            let clean_color = color.as_deref().map(|c| parse_color_or_exit(engine, c));
            let joined = text.join(" ");
            let mut widget = Badge::label(&joined, sem);
            if let Some(ref c) = clean_color {
                widget = widget.with_color(c);
            }
            engine.render(&widget);
        }
        Commands::Badge {
            icon,
            kind,
            color,
            text,
        } => {
            let sem = parse_state_type_or_exit(engine, &kind);
            let clean_color = color.as_deref().map(|c| parse_color_or_exit(engine, c));
            let joined = text.join(" ");
            let mut widget = Badge::new(&icon, &joined, sem);
            if let Some(ref c) = clean_color {
                widget = widget.with_color(c);
            }
            engine.render(&widget);
        }
        Commands::Gauge {
            value,
            max,
            label,
            width,
            kind,
            color,
            soft,
            hard,
        } => {
            let sem = parse_state_type_or_exit(engine, &kind);
            let clean_color = color.as_deref().map(|c| parse_color_or_exit(engine, c));
            let mut widget = Progress::capacity(value, max, label.as_deref())
                .with_width(width)
                .with_type(sem)
                .with_thresholds(Some(soft), Some(hard));
            if let Some(ref c) = clean_color {
                widget = widget.with_color(c);
            }
            engine.render(&widget);
        }
        Commands::Progress {
            value,
            max,
            label,
            placement,
            embedded,
            width,
            kind,
            color,
        } => {
            let pct_placement = match placement.trim().to_ascii_lowercase().as_str() {
                "before" => PercentPlacement::Before,
                "hidden" | "none" => PercentPlacement::Hidden,
                _ => PercentPlacement::After,
            };
            let clean_color = color.as_deref().map(|c| parse_color_or_exit(engine, c));
            let mut widget = Progress::new(value, max, label.as_deref())
                .with_placement(pct_placement)
                .with_embedded(embedded)
                .with_width(width);
            if let Some(k) = kind.as_deref() {
                widget = widget.with_type(parse_state_type_or_exit(engine, k));
            }
            if let Some(ref c) = clean_color {
                widget = widget.with_color(c);
            }
            engine.render(&widget);
        }
        Commands::Table {
            label,
            headers,
            no_borders,
            key_color,
            rows,
        } => handle_table(
            engine,
            &label,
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
                    semantic_type: SemanticType::Default,
                })
                .collect();
            engine.render(&Flow::new(Some(&label), &nodes));
        }
        Commands::Json { payload } => {
            let Ok(val) = serde_json::from_str::<serde_json::Value>(&payload) else {
                engine.render(&Status::new(
                    StatusType::Error,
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
                            semantic_type: Some(SemanticType::Success),
                        }
                    } else {
                        ListEntry {
                            text: name,
                            nested: false,
                            semantic_type: None,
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
                            StatusType::Success,
                            &format!("Loaded theme '{}' -> {}", loaded.name, dest.display()),
                            1,
                        ));
                    }
                    Err(err) => {
                        engine.render(&Status::new(
                            StatusType::Error,
                            &format!("Failed to write kuatiar.ini: {err}"),
                            1,
                        ));
                        process::exit(1);
                    }
                }
            }
            Err(err) => {
                engine.render(&Status::new(
                    StatusType::Error,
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

    let clean_key_color = key_color
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| parse_color_or_exit(engine, s));

    let multi_col_hint = parsed_headers.len() > 2;
    let parsed_rows: Vec<Vec<String>> = rows
        .iter()
        .map(|entry| {
            let mut cols = split_table_row(entry, multi_col_hint);
            if let (Some(ref tok), Some(first)) = (&clean_key_color, cols.first_mut()) {
                *first = engine.bold(first, tok);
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
