//! @file surface.rs
//! @brief Two-dimensional `Surface` container and `SurfaceStyle` box layout descriptor.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use crate::primitives::cell::{Cell, CellStyle};
use crate::primitives::line::{Line, LineSource, LineStyle, TextAlign};
use crate::reporter::Reporter;
use crate::style::{visible_width, wrap_visible};
use crate::theme::Theme;

#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceStyle {
    pub width: Option<usize>,
    pub pad_left: usize,
    pub pad_right: usize,
    pub pad_top: usize,
    pub pad_bottom: usize,
    pub bg_token: Option<String>,
    pub tint_alpha: Option<f32>,
    pub left_bar_char: Option<String>,
    pub left_bar_token: Option<String>,
    pub line: LineStyle,
}

impl Default for SurfaceStyle {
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
            line: LineStyle {
                indent: 1,
                ..Default::default()
            },
        }
    }
}

impl SurfaceStyle {
    #[must_use]
    pub fn inner_width(&self, fallback_width: usize) -> usize {
        let bar_w = visible_width(self.left_bar_char.as_deref().unwrap_or(""));
        let box_w = self.width.unwrap_or(fallback_width);
        box_w
            .saturating_sub(bar_w + self.pad_left + self.pad_right)
            .max(1)
    }

    /// Builds a tinted left-accent callout surface style from a closed `SemanticToken`.
    #[must_use]
    pub fn callout(token: kuatiar_protocols::SemanticToken, alpha: f32, indent: usize) -> Self {
        let tok_name = token.as_str().to_string();
        Self {
            pad_left: 2,
            pad_right: 2,
            pad_top: 1,
            pad_bottom: 1,
            bg_token: Some(tok_name.clone()),
            tint_alpha: Some(alpha),
            left_bar_char: Some(crate::symbols::BLOCK_LEFT_BAR.to_string()),
            left_bar_token: Some(tok_name),
            line: LineStyle {
                indent,
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

pub enum SurfaceSource<'a> {
    Lines(Vec<Line>),
    WrappedText(&'a str, usize),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Surface {
    pub lines: Vec<Line>,
    pub style: SurfaceStyle,
}

impl Surface {
    #[must_use]
    pub fn new(source: SurfaceSource<'_>, style: SurfaceStyle) -> Self {
        let lines = match source {
            SurfaceSource::Lines(l) => l,
            SurfaceSource::WrappedText(content, max_width) => {
                let inner_w = style.inner_width(max_width);
                let wrapped = wrap_visible(content, inner_w);
                let mut buf = Vec::with_capacity(style.pad_top + wrapped.len() + style.pad_bottom);
                buf.extend(std::iter::repeat_n(Line::default(), style.pad_top));
                for raw in wrapped {
                    buf.push(Line::new(
                        LineSource::Text(&raw, CellStyle::default()),
                        LineStyle::default(),
                    ));
                }
                buf.extend(std::iter::repeat_n(Line::default(), style.pad_bottom));
                buf
            }
        };
        Self { lines, style }
    }

    pub fn change(&mut self, style: SurfaceStyle) {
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
            ..self.style.line.base.clone()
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

        self.lines
            .iter()
            .map(|src_line| {
                let mut cells = Vec::new();
                if !bar_glyph.is_empty() {
                    cells.extend(Cell::glyph(bar_glyph, bar_style.clone()));
                }
                cells.extend(std::iter::repeat_n(
                    Cell::new(' ', body_style.clone()),
                    self.style.pad_left,
                ));
                for cell in &src_line.cells {
                    let mut c = cell.clone();
                    if c.style.bg.is_none() {
                        c.style.bg.clone_from(&body_style.bg);
                    }
                    cells.push(c);
                }
                let pad_r = inner_w.saturating_sub(src_line.visible_width()) + self.style.pad_right;
                cells.extend(std::iter::repeat_n(
                    Cell::new(' ', body_style.clone()),
                    pad_r,
                ));
                Line::new(
                    LineSource::Cells(cells),
                    LineStyle::new(
                        self.style.line.indent,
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
