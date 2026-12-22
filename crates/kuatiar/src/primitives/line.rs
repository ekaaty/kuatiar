//! @file line.rs
//! @brief Horizontal `Line` sequence of terminal `Cell`s and `LineStyle` layout descriptor.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use owo_colors::OwoColorize;

use crate::primitives::cell::{Cell, CellStyle};
use crate::primitives::span::Span;
use crate::style::strip_ansi;
use crate::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LineStyle {
    pub indent: usize,
    pub align: TextAlign,
    pub width: Option<usize>,
    pub base: CellStyle,
}

impl LineStyle {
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

pub enum LineSource<'a> {
    Cells(Vec<Cell>),
    Text(&'a str, CellStyle),
    Spans(&'a [Span], &'a Theme),
    RepeatedGlyph(&'a str, usize, CellStyle),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line {
    pub cells: Vec<Cell>,
    pub style: LineStyle,
}

impl Line {
    #[must_use]
    pub fn new(source: LineSource<'_>, style: LineStyle) -> Self {
        let cells = match source {
            LineSource::Cells(c) => c,
            LineSource::Text(text, cell_style) => strip_ansi(text)
                .chars()
                .filter(|&c| c != '\n' && c != '\r' && !c.is_control())
                .map(|c| Cell::new(c, cell_style.clone()))
                .collect(),
            LineSource::Spans(spans, theme) => {
                spans.iter().flat_map(|s| s.to_cells(theme)).collect()
            }
            LineSource::RepeatedGlyph(glyph, count, cell_style) => {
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

    pub fn change(&mut self, style: LineStyle) {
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
