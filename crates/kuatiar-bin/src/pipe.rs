//! @file pipe.rs
//! @brief Continuous JSONL stdin stream processor (`--pipe` mode).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io::{self, BufRead};

use kuatiar::{ConsoleReporter, TableData, TableRow, TableStyleConfig, TitleOptions};
use serde::Deserialize;

#[derive(Deserialize)]
struct PipeEvent {
    event: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    message: String,
    #[serde(default = "default_info")]
    kind: String,
    #[serde(default)]
    level: isize,
    #[serde(default)]
    nested: bool,
    #[serde(default)]
    symbol: Option<String>,
    #[serde(default)]
    color: Option<String>,
    #[serde(default)]
    line_type: Option<String>,
    #[serde(default)]
    style: Option<String>,
    #[serde(default)]
    no_sub_line: bool,
    #[serde(default)]
    label: String,
    #[serde(default)]
    steps: Vec<String>,
    #[serde(default)]
    title: String,
    #[serde(default)]
    headers: Vec<String>,
    #[serde(default)]
    rows: Vec<Vec<String>>,
}

fn default_info() -> String {
    "info".to_string()
}

pub fn run_pipe(reporter: &mut ConsoleReporter) {
    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(ev) = serde_json::from_str::<PipeEvent>(trimmed) else {
            reporter.status("info", trimmed, 1);
            continue;
        };

        match ev.event.as_str() {
            "title" => reporter.title_with_options(
                &ev.text,
                ev.level,
                TitleOptions {
                    no_sub_line: ev.no_sub_line,
                    color_token: ev.color.as_deref(),
                    ..Default::default()
                },
            ),
            "status" => reporter.status(&ev.kind, &ev.message, ev.level.max(0) as usize),
            "item" => reporter.item(
                &ev.message,
                ev.level.max(0) as usize,
                ev.nested,
                ev.symbol.as_deref(),
            ),
            "line" => reporter.line(
                ev.level,
                ev.color.as_deref(),
                ev.line_type.as_deref(),
                ev.style.as_deref(),
            ),
            "flux" => reporter.flux_diagram(&ev.steps, &ev.label),
            "table" => {
                let rows = ev.rows.into_iter().map(TableRow::from_cols).collect();
                reporter.table_with_style(
                    &TableData {
                        title: ev.title,
                        headers: ev.headers,
                        rows,
                    },
                    &TableStyleConfig::default(),
                );
            }
            _ => reporter.status("info", &ev.message, 1),
        }
    }
}
