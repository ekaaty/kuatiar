//! @file primitives/rbox.rs
//! @brief Two-dimensional rectangular `Box` container and `BoxStyle` layout descriptor.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::SemanticType;

use crate::engine::Reporter;
use crate::primitives::cell::{Cell, CellStyle};
use crate::primitives::row::{Row, RowSource, RowStyle, TextAlign};
use crate::terminal::{visible_width, wrap_visible};
use crate::theme::symbols::BLOCK_LEFT_BAR;
use crate::theme::Theme;

#[derive(Debug, Clone, PartialEq)]
pub struct BoxStyle {
    pub width: Option<usize>,
    pub pad_left: usize,
    pub pad_right: usize,
    pub pad_top: usize,
    pub pad_bottom: usize,
    pub bg_token: Option<String>,
    pub tint_alpha: Option<f32>,
    pub left_bar_char: Option<String>,
    pub left_bar_token: Option<String>,
    pub row: RowStyle,
}

impl Default for BoxStyle {
    fn default() -> Self {
        Self {
            width: None,
            pad_left: 2,
            pad_right: 2,
            pad_top: 0,
            pad_bottom: 0,
            bg_token: None,
            tint_alpha: None,
            left_bar_char: None,
            left_bar_token: None,
            row: RowStyle {
                indent: 1,
                ..Default::default()
            },
        }
    }
}

impl BoxStyle {
    #[must_use]
    pub fn inner_width(&self, fallback_width: usize) -> usize {
        let bar_w = visible_width(self.left_bar_char.as_deref().unwrap_or(""));
        let box_w = self.width.unwrap_or(fallback_width);
        box_w
            .saturating_sub(bar_w + self.pad_left + self.pad_right)
            .max(1)
    }

    /// Builds a tinted left-accent callout box style from a closed `SemanticType`.
    #[must_use]
    pub fn callout(semantic_type: SemanticType, alpha: f32, indent: usize) -> Self {
        let tok_name = semantic_type.as_str().to_string();
        Self {
            pad_left: 2,
            pad_right: 2,
            pad_top: 1,
            pad_bottom: 1,
            bg_token: Some(tok_name.clone()),
            tint_alpha: Some(alpha),
            left_bar_char: Some(BLOCK_LEFT_BAR.to_string()),
            left_bar_token: Some(tok_name),
            row: RowStyle {
                indent,
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub enum BoxSource<'a> {
    Rows(Vec<Row>),
    WrappedText(&'a str, usize),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Box {
    pub rows: Vec<Row>,
    pub style: BoxStyle,
}

impl Box {
    #[must_use]
    pub fn new(source: BoxSource<'_>, style: BoxStyle) -> Self {
        let rows = match source {
            BoxSource::Rows(r) => r,
            BoxSource::WrappedText(content, max_width) => {
                let inner_w = style.inner_width(max_width);
                let wrapped = wrap_visible(content, inner_w);
                let mut buf = Vec::with_capacity(style.pad_top + wrapped.len() + style.pad_bottom);
                buf.extend(std::iter::repeat_n(Row::default(), style.pad_top));
                for raw in wrapped {
                    buf.push(Row::new(
                        RowSource::Text(&raw, CellStyle::default()),
                        RowStyle::default(),
                    ));
                }
                buf.extend(std::iter::repeat_n(Row::default(), style.pad_bottom));
                buf
            }
        };
        Self { rows, style }
    }

    pub fn change(&mut self, style: BoxStyle) {
        self.style = style;
    }

    pub(crate) fn render_to(&self, reporter: &mut (impl Reporter + ?Sized), fallback_width: usize) {
        for line in self.render(reporter.theme(), reporter.is_rich(), fallback_width) {
            reporter.write_stdout(&line);
        }
    }

    #[must_use]
    pub fn render(&self, theme: &Theme, use_rich: bool, fallback_width: usize) -> Vec<String> {
        let inner_w = self.style.inner_width(fallback_width);
        let bar_glyph = self.style.left_bar_char.as_deref().unwrap_or("");
        let bg_hex = self
            .style
            .bg_token
            .as_deref()
            .map(|tok| match self.style.tint_alpha {
                Some(alpha) => theme.tint_background(tok, alpha),
                None => theme.get(tok, tok).to_string(),
            });

        let body_style = CellStyle {
            bg: bg_hex.clone(),
            ..self.style.row.base.clone()
        };
        let bar_style = self
            .style
            .left_bar_token
            .as_deref()
            .map(|tok| CellStyle {
                fg: Some(tok.to_string()),
                bg: bg_hex,
                bold: true,
                ..Default::default()
            })
            .unwrap_or_else(|| body_style.clone());

        self.rows
            .iter()
            .map(|src_row| {
                let mut cells = Vec::new();
                if !bar_glyph.is_empty() {
                    cells.extend(Cell::glyph(bar_glyph, bar_style.clone()));
                }
                cells.extend(std::iter::repeat_n(
                    Cell::new(' ', body_style.clone()),
                    self.style.pad_left,
                ));
                let mut used_w = 0usize;
                for cell in &src_row.cells {
                    let cw = usize::from(cell.width);
                    if used_w + cw > inner_w {
                        break;
                    }
                    let mut c = cell.clone();
                    if c.style.bg.is_none() {
                        c.style.bg.clone_from(&body_style.bg);
                    }
                    cells.push(c);
                    used_w += cw;
                }
                let pad_r = inner_w.saturating_sub(used_w) + self.style.pad_right;
                cells.extend(std::iter::repeat_n(
                    Cell::new(' ', body_style.clone()),
                    pad_r,
                ));
                Row::new(
                    RowSource::Cells(cells),
                    RowStyle::new(
                        self.style.row.indent,
                        TextAlign::Left,
                        None,
                        CellStyle::default(),
                    ),
                )
                .render(theme, use_rich)
            })
            .collect()
    }
}
