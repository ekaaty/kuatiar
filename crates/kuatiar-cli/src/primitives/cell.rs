//! @file primitives/cell.rs
//! @brief Atomic terminal cell (`Cell`) and cell styling descriptor (`CellStyle`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use owo_colors::{DynColors, Style};

use crate::style::{contrast_foreground, parse_hex_rgb, visible_width};
use crate::theme::Theme;

use kuatiar_protocols::SemanticToken;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CellStyle {
    pub fg: Option<String>,
    pub bg: Option<String>,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub link: Option<String>,
}

impl CellStyle {
    #[must_use]
    pub fn new(token_or_expr: &str, contrast_bg: bool) -> Self {
        let trimmed = token_or_expr.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
            return Self::default();
        }
        if contrast_bg {
            return Self {
                fg: Some(contrast_foreground(trimmed).to_string()),
                bg: Some(trimmed.to_string()),
                bold: true,
                ..Self::default()
            };
        }
        Self {
            fg: Some(trimmed.to_string()),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn to_owo_style(&self, theme: &Theme) -> Style {
        let mut style = match &self.fg {
            Some(tok) => theme.resolve_style(tok),
            None => Style::new(),
        };
        if self.bold {
            style = style.bold();
        }
        if self.dim {
            style = style.dimmed();
        }
        if self.italic {
            style = style.italic();
        }
        if self.underline {
            style = style.underline();
        }
        if self.strikethrough {
            style = style.strikethrough();
        }
        if let Some(bg_tok) = &self.bg {
            let bg_hex = theme.get(bg_tok, bg_tok);
            if let Some((r, g, b)) = parse_hex_rgb(bg_hex) {
                style = style.on_color(DynColors::Rgb(r, g, b));
            }
        }
        style
    }

    /// Creates a `CellStyle` directly from a closed `SemanticToken`.
    #[must_use]
    pub fn from_token(token: SemanticToken, contrast_bg: bool) -> Self {
        Self::new(token.as_str(), contrast_bg)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub width: u8,
    pub style: CellStyle,
}

impl Cell {
    #[must_use]
    pub fn new(ch: char, style: CellStyle) -> Self {
        let mut buf = [0u8; 4];
        let width = visible_width(ch.encode_utf8(&mut buf)) as u8;
        Self { ch, width, style }
    }

    pub fn change(&mut self, style: CellStyle) {
        self.style = style;
    }

    #[must_use]
    pub fn glyph(symbol: &str, style: CellStyle) -> Vec<Self> {
        symbol
            .chars()
            .filter(|&c| !c.is_control())
            .map(|c| Self::new(c, style.clone()))
            .collect()
    }
}
