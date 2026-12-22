//! @file table.rs
//! @brief Multi-column dynamic table styling and rendering helpers.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use owo_colors::OwoColorize;

use crate::options::TitleOptions;
use crate::reporter::ConsoleReporter;
use crate::style::visible_width;

#[derive(Debug, Clone)]
pub struct TableRow(pub Vec<String>);

impl TableRow {
    #[must_use]
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self(vec![key.into(), value.into()])
    }

    #[must_use]
    pub fn from_cols<I, S>(cols: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self(cols.into_iter().map(Into::into).collect())
    }
}

#[derive(Debug, Clone, Default)]
pub struct TableData {
    pub title: String,
    pub headers: Vec<String>,
    pub rows: Vec<TableRow>,
}

#[derive(Debug, Clone)]
pub struct TableStyleConfig {
    pub title_level: isize,
    pub title_color: String,
    pub header_color: String,
    pub header_line: String,
    pub border_color: String,
    pub top_border: String,
    pub bottom_border: String,
}

impl Default for TableStyleConfig {
    fn default() -> Self {
        Self {
            title_level: 2,
            title_color: "title_1".to_string(),
            header_color: "title_0".to_string(),
            header_line: "thin".to_string(),
            border_color: "border".to_string(),
            top_border: "strong".to_string(),
            bottom_border: "strong".to_string(),
        }
    }
}

impl ConsoleReporter {
    pub fn table(&mut self, data: &TableData) {
        self.table_with_style(data, &TableStyleConfig::default());
    }

    pub fn table_with_style(&mut self, data: &TableData, cfg: &TableStyleConfig) {
        if self.is_json() {
            let rows: Vec<&[String]> = data.rows.iter().map(|r| r.0.as_slice()).collect();
            self.emit_event(
                "table",
                serde_json::json!({
                    "title": data.title,
                    "headers": data.headers,
                    "rows": rows,
                }),
            );
            return;
        }

        if data.rows.is_empty() && data.title.is_empty() {
            return;
        }

        if !data.title.is_empty() {
            let lvl = if cfg.title_level <= 0 {
                1
            } else {
                cfg.title_level
            };
            self.title_with_options(
                &data.title,
                -lvl,
                TitleOptions {
                    color_token: Some(&cfg.title_color),
                    ..Default::default()
                },
            );
        }

        let widths = compute_column_widths(data, self.terminal_width(1));
        if widths.is_empty() {
            return;
        }

        if !self.is_rich() {
            self.render_plain_table(data, &widths);
            return;
        }
        self.render_rich_table(data, cfg, &widths);
    }

    fn render_rich_table(&mut self, data: &TableData, cfg: &TableStyleConfig, widths: &[usize]) {
        if !cfg.top_border.is_empty() && cfg.top_border != "none" {
            self.line(
                1,
                Some(&cfg.border_color),
                Some("solid"),
                Some(&cfg.top_border),
            );
        }

        if data.headers.iter().any(|h| !h.is_empty()) {
            let hdr_style = self.theme.resolve_style(&cfg.header_color).bold();
            let line = format_cells(&data.headers, widths, |cell| {
                cell.style(hdr_style).to_string()
            });
            self.write_stdout(&format!("    {line}"));

            if !cfg.header_line.is_empty() && cfg.header_line != "none" {
                self.line(
                    1,
                    Some(&cfg.border_color),
                    Some("solid"),
                    Some(&cfg.header_line),
                );
            }
        }

        let body_style = self.theme.resolve_style("default");
        for row in &data.rows {
            let line = format_cells(&row.0, widths, |cell| cell.style(body_style).to_string());
            self.write_stdout(&format!("    {line}"));
        }

        if !cfg.bottom_border.is_empty() && cfg.bottom_border != "none" {
            self.line(
                1,
                Some(&cfg.border_color),
                Some("solid"),
                Some(&cfg.bottom_border),
            );
        }
        self.write_stdout("");
    }

    fn render_plain_table(&mut self, data: &TableData, widths: &[usize]) {
        self.write_stdout("");
        if data.headers.iter().any(|h| !h.is_empty()) {
            let upper: Vec<String> = data.headers.iter().map(|h| h.to_uppercase()).collect();
            let line = format_cells(&upper, widths, |cell| cell.to_string());
            self.write_stdout(&self.format_message(&line, 1, ""));
            self.line(1, None, None, Some("thin"));
        }

        for row in &data.rows {
            let line = format_cells(&row.0, widths, |cell| cell.to_string());
            self.write_stdout(&self.format_message(&line, 1, ""));
        }
        self.line(1, None, None, Some("strong"));
    }
}

fn compute_column_widths(data: &TableData, term_width: usize) -> Vec<usize> {
    let cols = data
        .rows
        .iter()
        .map(|r| r.0.len())
        .fold(data.headers.len(), usize::max);
    if cols == 0 {
        return Vec::new();
    }

    let mut max_w = vec![4usize; cols];
    for (i, h) in data.headers.iter().enumerate() {
        max_w[i] = max_w[i].max(visible_width(h));
    }
    for row in &data.rows {
        for (i, cell) in row.0.iter().enumerate() {
            max_w[i] = max_w[i].max(visible_width(cell));
        }
    }

    let avail = term_width
        .saturating_sub(6 + (cols.saturating_sub(1) * 3))
        .max(cols * 6);
    let total: usize = max_w.iter().sum();
    if total <= avail {
        return max_w;
    }
    max_w
        .into_iter()
        .map(|w| ((w * avail) / total).max(6))
        .collect()
}

fn format_cells<F>(cells: &[String], widths: &[usize], mut paint: F) -> String
where
    F: FnMut(&str) -> String,
{
    let last = widths.len().saturating_sub(1);
    widths
        .iter()
        .enumerate()
        .map(|(i, &w)| {
            let raw = cells.get(i).map(String::as_str).unwrap_or("");
            if i == last {
                paint(raw)
            } else {
                let pad = w.saturating_sub(visible_width(raw));
                let padded = format!("{raw}{}   ", " ".repeat(pad));
                paint(&padded)
            }
        })
        .collect()
}
