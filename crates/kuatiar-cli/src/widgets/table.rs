//! @file widgets/table.rs
//! @brief Multi-column dynamic `Table` widget aligned 1:1 with `TableDTO` and column alignment.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{ColAlign, ColumnSpec, TableDTO};

use crate::engine::{Reporter, Widget};
use crate::terminal::{sanitize_sgr_only, strip_ansi, visible_width};
use crate::widgets::text::{render_rule, Text};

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

#[derive(Debug, Clone)]
pub struct Table<'a> {
    pub title: &'a str,
    pub headers: &'a [ColumnSpec],
    pub rows: &'a [Vec<String>],
    pub style: TableStyleConfig,
}

impl<'a> Table<'a> {
    #[must_use]
    pub fn new(title: &'a str, headers: &'a [ColumnSpec], rows: &'a [Vec<String>]) -> Self {
        Self {
            title,
            headers,
            rows,
            style: TableStyleConfig::default(),
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a TableDTO) -> Self {
        Self::from_parts(&dto.title, &dto.headers, &dto.rows)
    }

    #[must_use]
    pub fn from_parts(title: &'a str, headers: &'a [ColumnSpec], rows: &'a [Vec<String>]) -> Self {
        Self::new(title, headers, rows)
    }

    #[must_use]
    pub fn with_style(mut self, style: TableStyleConfig) -> Self {
        self.style = style;
        self
    }

    #[must_use]
    pub fn to_dto(&self) -> TableDTO {
        TableDTO::new(self.title, self.headers.to_vec(), self.rows.to_vec())
    }

    fn emit_rule(reporter: &mut (impl Reporter + ?Sized), rich: bool, color: &str, weight: &str) {
        if weight.is_empty() || weight == "none" {
            return;
        }
        if rich {
            render_rule(reporter, 1, None, Some(color), Some("solid"), Some(weight));
        } else {
            render_rule(reporter, 1, None, None, None, Some(weight));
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

        if self.headers.iter().any(|h| !h.label.is_empty()) {
            let hdr_cells: Vec<String> = if rich {
                self.headers.iter().map(|h| h.label.clone()).collect()
            } else {
                self.headers
                    .iter()
                    .map(|h| strip_ansi(&h.label).to_uppercase())
                    .collect()
            };
            let line = format_cells(&hdr_cells, widths, self.headers, |cell| {
                if !rich {
                    cell.to_string()
                } else if cell.contains('\x1b') {
                    sanitize_sgr_only(cell)
                } else {
                    reporter.bold(cell, &cfg.header_color)
                }
            });
            reporter.write_stdout(&format!("    {line}"));
            Self::emit_rule(reporter, rich, &cfg.border_color, &cfg.header_line);
        }

        for row in self.rows {
            let line = format_cells(row, widths, self.headers, |cell| {
                if !rich {
                    strip_ansi(cell)
                } else if cell.contains('\x1b') {
                    sanitize_sgr_only(cell)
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
            reporter.emit_output(self.to_dto());
            return;
        }

        if self.rows.is_empty() && self.title.is_empty() {
            return;
        }

        if !self.title.is_empty() {
            let lvl = self.style.title_level.max(1);
            Text::subtitle(self.title, -lvl)
                .with_color(&self.style.title_color)
                .with_uppercase(true)
                .render(reporter);
        }

        let widths = compute_column_widths(self.headers, self.rows, reporter.terminal_width(1));
        if !widths.is_empty() {
            self.render_rows(reporter, &widths);
        }
    }
}

fn compute_column_widths(
    headers: &[ColumnSpec],
    rows: &[Vec<String>],
    term_width: usize,
) -> Vec<usize> {
    let cols = rows.iter().map(Vec::len).fold(headers.len(), usize::max);
    if cols == 0 {
        return Vec::new();
    }

    let mut max_w = vec![4usize; cols];
    for (i, h) in headers.iter().enumerate() {
        max_w[i] = max_w[i].max(visible_width(&h.label));
    }
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            max_w[i] = max_w[i].max(visible_width(cell));
        }
    }

    let avail = term_width
        .saturating_sub(6 + (cols.saturating_sub(1) * 3))
        .max(cols * 3);
    let total: usize = max_w.iter().sum();
    if total <= avail {
        return max_w;
    }

    let mut scaled: Vec<usize> = max_w
        .into_iter()
        .map(|w| ((w * avail) / total).max(3))
        .collect();

    while scaled.iter().sum::<usize>() > avail {
        let Some((idx, _)) = scaled
            .iter()
            .enumerate()
            .filter(|(_, &w)| w > 3)
            .max_by_key(|(_, &w)| w)
        else {
            break;
        };
        scaled[idx] -= 1;
    }
    scaled
}

fn format_cells<F>(
    cells: &[String],
    widths: &[usize],
    headers: &[ColumnSpec],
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
            let align = headers.get(i).map_or(ColAlign::Left, |h| h.align);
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
