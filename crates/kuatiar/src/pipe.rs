//! @file pipe.rs
//! @brief Continuous JSONL stdin stream processor (`--pipe` mode).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io::{self, BufRead, Read};

use kuatiar_cli::{ConsoleReporter, TableData, TableRow, TableStyleConfig, TitleOptions};
use serde::Deserialize;

const MAX_PIPE_EVENT_BYTES: u64 = 65_536;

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
    no_rule_after: bool,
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
    let mut locked = stdin.lock();
    let mut buf = Vec::new();

    loop {
        buf.clear();
        let Ok(n) = (&mut locked)
            .take(MAX_PIPE_EVENT_BYTES + 1)
            .read_until(b'\n', &mut buf)
        else {
            break;
        };
        if n == 0 {
            break;
        }
        if buf.len() as u64 > MAX_PIPE_EVENT_BYTES {
            reporter.status("error", "Pipe event exceeded 64 KiB limit", 1);
            // Discard remaining bytes until newline
            let mut discard = Vec::new();
            while let Ok(read) = locked.read_until(b'\n', &mut discard) {
                if read == 0 || discard.ends_with(b"\n") {
                    break;
                }
                discard.clear();
            }
            continue;
        }

        let line = String::from_utf8_lossy(&buf);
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
                    no_rule_after: ev.no_rule_after,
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
                let headers = ev.headers.iter().map(|h| kuatiar_cli::strip_ansi(h)).collect();
                let rows = ev
                    .rows
                    .into_iter()
                    .map(|r| TableRow::from_cols(r.iter().map(|c| kuatiar_cli::strip_ansi(c))))
                    .collect();
                reporter.table_with_style(
                    &TableData {
                        title: ev.title,
                        headers,
                        rows,
                    },
                    &TableStyleConfig::default(),
                );
            }
            _ => reporter.status("info", &ev.message, 1),
        }
    }
}
