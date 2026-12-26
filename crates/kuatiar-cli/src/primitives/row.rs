//! @file primitives/row.rs
//! @brief Horizontal 1xN grid strip (`Row`) supporting text, spans, rules, and gauges.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use owo_colors::OwoColorize;

use crate::primitives::cell::{Cell, CellStyle};
use crate::primitives::span::Span;
use crate::terminal::strip_ansi;
use crate::theme::symbols::BAR_HORIZ_BLOCKS;
use crate::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RowStyle {
    pub indent: usize,
    pub align: TextAlign,
    pub width: Option<usize>,
    pub base: CellStyle,
}

impl RowStyle {
    #[must_use]
    pub fn new(indent: usize, align: TextAlign, width: Option<usize>, base: CellStyle) -> Self {
        Self {
            indent,
            align,
            width,
            base,
        }
    }
}

pub enum RowSource<'a> {
    Cells(Vec<Cell>),
    Text(&'a str, CellStyle),
    Spans(&'a [Span], &'a Theme),
    RepeatedGlyph(&'a str, usize, CellStyle),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    pub cells: Vec<Cell>,
    pub style: RowStyle,
}

impl Row {
    #[must_use]
    pub fn new(source: RowSource<'_>, style: RowStyle) -> Self {
        let cells = match source {
            RowSource::Cells(c) => c,
            RowSource::Text(text, cell_style) => strip_ansi(text)
                .chars()
                .filter(|&c| c != '\n' && c != '\r' && !c.is_control())
                .map(|c| Cell::new(c, cell_style.clone()))
                .collect(),
            RowSource::Spans(spans, theme) => {
                spans.iter().flat_map(|s| s.to_cells(theme)).collect()
            }
            RowSource::RepeatedGlyph(glyph, count, cell_style) => {
                let unit = Cell::glyph(glyph, cell_style);
                let mut buf = Vec::with_capacity(unit.len() * count);
                for _ in 0..count {
                    buf.extend(unit.iter().cloned());
                }
                buf
            }
        };
        Self { cells, style }
    }

    /// Builds a horizontal dividing rule row of `width` columns.
    #[must_use]
    pub fn rule(glyph: &str, width: usize, cell_style: CellStyle, style: RowStyle) -> Self {
        Self::new(RowSource::RepeatedGlyph(glyph, width, cell_style), style)
    }

    /// Builds a horizontal fill gauge row (`0.0..=1.0`) with optional sub-cell fractional blocks.
    #[must_use]
    pub fn gauge(
        ratio: f64,
        width: usize,
        fill_glyph: &str,
        empty_glyph: &str,
        fractional: bool,
        fill_style: CellStyle,
        track_style: CellStyle,
    ) -> Self {
        let clamped = ratio.clamp(0.0, 1.0);
        let len = width.max(1);
        let exact = clamped * (len as f64);
        let whole = (exact.floor() as usize).min(len);
        let rem = exact - (whole as f64);
        let partial = (whole < len && rem > 0.0).then(|| ((rem * 8.0).floor() as usize).min(7));

        let mut row = Self::new(
            RowSource::RepeatedGlyph(fill_glyph, whole, fill_style.clone()),
            RowStyle::default(),
        );
        let mut used = whole;

        if fractional {
            if let Some(idx) = partial {
                row.cells
                    .extend(Cell::glyph(BAR_HORIZ_BLOCKS[idx], fill_style));
                used += 1;
            }
        }

        let track = Self::new(
            RowSource::RepeatedGlyph(empty_glyph, len.saturating_sub(used), track_style),
            RowStyle::default(),
        );
        row.cells.extend(track.cells);
        row
    }

    pub fn change(&mut self, style: RowStyle) {
        self.style = style;
    }

    #[must_use]
    pub fn visible_width(&self) -> usize {
        self.cells.iter().map(|c| usize::from(c.width)).sum()
    }

    #[must_use]
    pub fn render(&self, theme: &Theme, use_rich: bool) -> String {
        let indent_str = "  ".repeat(self.style.indent);
        let content_w = self.visible_width();
        let (left_pad, right_pad) = match self.style.width {
            Some(target) if target > content_w => {
                let rem = target - content_w;
                match self.style.align {
                    TextAlign::Left => (0, rem),
                    TextAlign::Right => (rem, 0),
                    TextAlign::Center => (rem / 2, rem - (rem / 2)),
                }
            }
            _ => (0, 0),
        };

        let mut composed = Vec::with_capacity(left_pad + self.cells.len() + right_pad);
        composed.extend(std::iter::repeat_n(
            Cell::new(' ', self.style.base.clone()),
            left_pad,
        ));
        for cell in &self.cells {
            let mut merged = cell.clone();
            if merged.style.bg.is_none() {
                merged.style.bg.clone_from(&self.style.base.bg);
            }
            if merged.style.fg.is_none() {
                merged.style.fg.clone_from(&self.style.base.fg);
            }
            composed.push(merged);
        }
        composed.extend(std::iter::repeat_n(
            Cell::new(' ', self.style.base.clone()),
            right_pad,
        ));

        if !use_rich {
            let text: String = composed.iter().map(|c| c.ch).collect();
            return format!("{indent_str}{text}");
        }

        let mut out = indent_str;
        let mut idx = 0;
        while idx < composed.len() {
            let cur_style = &composed[idx].style;
            let mut run = String::new();
            while idx < composed.len() && &composed[idx].style == cur_style {
                run.push(composed[idx].ch);
                idx += 1;
            }
            let styled = if *cur_style == CellStyle::default() {
                run
            } else {
                run.style(cur_style.to_owo_style(theme)).to_string()
            };
            if let Some(url) = &cur_style.link {
                let safe: String = url
                    .chars()
                    .filter(|&c| !c.is_control() && c != '\x1b' && c != '\x07')
                    .collect();
                out.push_str(&format!("\x1b]8;;{safe}\x1b\\{styled}\x1b]8;;\x1b\\"));
            } else {
                out.push_str(&styled);
            }
        }
        out
    }
}
