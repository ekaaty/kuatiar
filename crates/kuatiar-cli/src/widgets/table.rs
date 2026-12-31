//! @file widgets/table.rs
//! @brief Multi-column dynamic `Table` widget aligned 1:1 with `TableDTO` and column alignment.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{ColAlign, ColumnSpec, TableDTO};

use crate::engine::{Reporter, Widget};
use crate::terminal::{sanitize_plain_inline, sanitize_sgr_only, visible_width};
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
                    .map(|h| sanitize_plain_inline(&h.label).to_uppercase())
                    .collect()
            };
            let line = format_cells(&hdr_cells, widths, self.headers, rich, |cell| {
                if !rich {
                    cell.to_string()
                } else if cell.contains('\x1b') {
                    format!("{}\x1b[0m", sanitize_sgr_only(cell))
                } else {
                    reporter.bold(cell, &cfg.header_color)
                }
            });
            reporter.write_stdout(&format!("    {line}"));
            Self::emit_rule(reporter, rich, &cfg.border_color, &cfg.header_line);
        }

        for row in self.rows {
            let line = format_cells(row, widths, self.headers, rich, |cell| {
                if !rich {
                    sanitize_plain_inline(cell)
                } else if cell.contains('\x1b') {
                    format!("{}\x1b[0m", sanitize_sgr_only(cell))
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

    let mut min_w = vec![4usize; cols];
    let mut max_w = vec![4usize; cols];

    for (i, h) in headers.iter().enumerate() {
        let hw = visible_width(&h.label).max(4);
        min_w[i] = hw;
        max_w[i] = max_w[i].max(hw);
    }
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            max_w[i] = max_w[i].max(visible_width(cell));
        }
    }

    let avail = term_width
        .saturating_sub(6 + (cols.saturating_sub(1) * 3))
        .max(cols * 4);
    let total: usize = max_w.iter().sum();
    if total <= avail {
        return max_w;
    }

    // 1. Reduz primeiro apenas as colunas que excedem a largura do próprio cabeçalho
    let mut scaled = max_w;
    while scaled.iter().sum::<usize>() > avail {
        let Some((idx, _)) = scaled
            .iter()
            .enumerate()
            .filter(|(i, &w)| w > min_w[*i])
            .max_by_key(|(_, &w)| w)
        else {
            break;
        };
        scaled[idx] -= 1;
    }

    // 2. Fallback caso nem os cabeçalhos caibam no terminal
    while scaled.iter().sum::<usize>() > avail {
        let Some((idx, _)) = scaled
            .iter()
            .enumerate()
            .filter(|(_, &w)| w > 4)
            .max_by_key(|(_, &w)| w)
        else {
            break;
        };
        scaled[idx] -= 1;
    }

    scaled
}

fn truncate_ansi(input: &str, max_width: usize) -> String {
    if visible_width(input) <= max_width {
        return input.to_string();
    }
    if max_width == 0 {
        return String::new();
    }

    let target_w = max_width.saturating_sub(1);
    let mut out = String::new();
    let mut cur_w = 0usize;
    let mut has_ansi = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            has_ansi = true;
            out.push(ch);
            match chars.peek().copied() {
                Some('[') => {
                    out.push(chars.next().unwrap());
                    for seq_ch in chars.by_ref() {
                        out.push(seq_ch);
                        if (0x40..=0x7e).contains(&(seq_ch as u32)) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    out.push(chars.next().unwrap());
                    while let Some(seq_ch) = chars.next() {
                        out.push(seq_ch);
                        if seq_ch == '\x07' {
                            break;
                        }
                        if seq_ch == '\x1b' && chars.peek() == Some(&'\\') {
                            out.push(chars.next().unwrap());
                            break;
                        }
                    }
                }
                _ => {}
            }
            continue;
        }

        let cw = visible_width(&ch.to_string());
        if cur_w + cw > target_w {
            break;
        }
        out.push(ch);
        cur_w += cw;
    }

    out.push('…');
    if has_ansi {
        out.push_str("\x1b[0m");
    }
    out
}

fn format_cells<F>(
    cells: &[String],
    widths: &[usize],
    headers: &[ColumnSpec],
    rich: bool,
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
            let sanitized = if rich {
                sanitize_sgr_only(raw)
            } else {
                sanitize_plain_inline(raw)
            };
            let fitted = truncate_ansi(&sanitized, w);
            let align = headers.get(i).map_or(ColAlign::Left, |h| h.align);
            let pad = w.saturating_sub(visible_width(&fitted));
            let (left_pad, right_pad) = match align {
                ColAlign::Left => (0, pad),
                ColAlign::Right => (pad, 0),
                ColAlign::Center => (pad / 2, pad - (pad / 2)),
            };
            let suffix = if i == last { "" } else { "   " };
            let aligned = format!(
                "{}{fitted}{}{suffix}",
                " ".repeat(left_pad),
                " ".repeat(right_pad)
            );
            paint(&aligned)
        })
        .collect()
}
