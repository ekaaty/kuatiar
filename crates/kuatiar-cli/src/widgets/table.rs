//! @file widgets/table.rs
//! @brief Multi-column dynamic `Table` widget and styling configuration.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{ColAlign, ColumnSpec, TableDTO};

use crate::reporter::{Reporter, Widget};
use crate::style::{strip_ansi, visible_width};
use crate::widgets::rule::Rule;
use crate::widgets::title::{Title, TitleOptions};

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
    pub alignments: Vec<ColAlign>,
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
            alignments: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Table<'a> {
    pub data: &'a TableData,
    pub style: TableStyleConfig,
}

impl<'a> Table<'a> {
    #[must_use]
    pub fn new(data: &'a TableData, style: TableStyleConfig) -> Self {
        Self { data, style }
    }

    fn emit_rule(reporter: &mut (impl Reporter + ?Sized), rich: bool, color: &str, style: &str) {
        if style.is_empty() || style == "none" {
            return;
        }
        if rich {
            Rule::new(1, Some(color), Some("solid"), Some(style)).render(reporter);
        } else {
            Rule::new(1, None, None, Some(style)).render(reporter);
        }
    }

    fn render_rows(&self, reporter: &mut (impl Reporter + ?Sized), widths: &[usize]) {
        let rich = reporter.is_rich();
        let cfg = &self.style;

        if rich {
            Self::emit_rule(reporter, true, &cfg.border_color, &cfg.top_border);
        } else {
            reporter.write_stdout("");
        }

        if self.data.headers.iter().any(|h| !h.is_empty()) {
            let hdr_cells: Vec<String> = if rich {
                self.data.headers.clone()
            } else {
                self.data
                    .headers
                    .iter()
                    .map(|h| strip_ansi(h).to_uppercase())
                    .collect()
            };
            let line = format_cells(&hdr_cells, widths, &cfg.alignments, |cell| {
                if !rich || cell.contains('\x1b') {
                    cell.to_string()
                } else {
                    reporter.bold(cell, &cfg.header_color)
                }
            });
            reporter.write_stdout(&format!("    {line}"));
            Self::emit_rule(reporter, rich, &cfg.border_color, &cfg.header_line);
        }

        for row in &self.data.rows {
            let line = format_cells(&row.0, widths, &cfg.alignments, |cell| {
                if !rich {
                    strip_ansi(cell)
                } else if cell.contains('\x1b') {
                    cell.to_string()
                } else {
                    reporter.color(cell, "default")
                }
            });
            reporter.write_stdout(&format!("    {line}"));
        }

        Self::emit_rule(reporter, rich, &cfg.border_color, &cfg.bottom_border);
        if rich {
            reporter.write_stdout("");
        }
    }
}

impl Widget for Table<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            let headers: Vec<ColumnSpec> = self
                .data
                .headers
                .iter()
                .enumerate()
                .map(|(i, h)| ColumnSpec {
                    label: h.clone(),
                    align: self.style.alignments.get(i).copied().unwrap_or_default(),
                })
                .collect();
            let rows: Vec<Vec<String>> = self.data.rows.iter().map(|r| r.0.clone()).collect();
            reporter.emit_output(TableDTO::new(&self.data.title, headers, rows));
            return;
        }

        if self.data.rows.is_empty() && self.data.title.is_empty() {
            return;
        }

        if !self.data.title.is_empty() {
            let lvl = self.style.title_level.max(1);
            Title::new(
                &self.data.title,
                -lvl,
                TitleOptions {
                    color_token: Some(&self.style.title_color),
                    ..Default::default()
                },
            )
            .render(reporter);
        }

        let widths = compute_column_widths(self.data, reporter.terminal_width(1));
        if !widths.is_empty() {
            self.render_rows(reporter, &widths);
        }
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

fn format_cells<F>(
    cells: &[String],
    widths: &[usize],
    alignments: &[ColAlign],
    mut paint: F,
) -> String
where
    F: FnMut(&str) -> String,
{
    let last = widths.len().saturating_sub(1);
    widths
        .iter()
        .enumerate()
        .map(|(i, &w)| {
            let raw = cells.get(i).map(String::as_str).unwrap_or("");
            let align = alignments.get(i).copied().unwrap_or(ColAlign::Left);
            let pad = w.saturating_sub(visible_width(raw));
            let (left_pad, right_pad) = match align {
                ColAlign::Left => (0, pad),
                ColAlign::Right => (pad, 0),
                ColAlign::Center => (pad / 2, pad - (pad / 2)),
            };
            let suffix = if i == last { "" } else { "   " };
            let aligned = format!(
                "{}{raw}{}{suffix}",
                " ".repeat(left_pad),
                " ".repeat(right_pad)
            );
            paint(&aligned)
        })
        .collect()
}
