//! @file primitives/span.rs
//! @brief Inline styled text molecule (`Span`) and decoupled style descriptor (`SpanStyle`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use crate::primitives::cell::{Cell, CellStyle};
use crate::primitives::line::{Line, LineSource, LineStyle};
use crate::style::visible_width;
use crate::theme::Theme;

use kuatiar_protocols::SemanticToken;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SpanRole {
    #[default]
    Plain,
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Code,
    Kbd,
    Mark,
    Link(String),
    Token(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpanStyle {
    pub cell: CellStyle,
    pub role: SpanRole,
    pub pad: usize,
}

impl SpanStyle {
    #[must_use]
    pub fn new(role: SpanRole) -> Self {
        let mut cell = CellStyle::default();
        let mut pad = 0;

        match &role {
            SpanRole::Plain => {}
            SpanRole::Bold => cell.bold = true,
            SpanRole::Italic => cell.italic = true,
            SpanRole::Underline => cell.underline = true,
            SpanRole::Strikethrough => cell.strikethrough = true,
            SpanRole::Code => {
                cell = CellStyle::new("info", false);
                pad = 1;
            }
            SpanRole::Kbd => {
                cell = CellStyle::new("border", true);
                pad = 1;
            }
            SpanRole::Mark => {
                cell = CellStyle::new("warning", true);
                pad = 1;
            }
            SpanRole::Link(url) => {
                cell.fg = Some("link".to_string());
                cell.underline = true;
                cell.link = Some(url.clone());
            }
            SpanRole::Token(expr) => {
                cell = CellStyle::new(expr, false);
            }
        }

        Self { cell, role, pad }
    }

    /// Creates a `SpanStyle` directly from a closed `SemanticToken`.
    #[must_use]
    pub fn from_token(token: SemanticToken) -> Self {
        Self::new(SpanRole::Token(token.as_str().to_string()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: SpanStyle,
}

impl Span {
    #[must_use]
    pub fn new(text: impl Into<String>, role: SpanRole) -> Self {
        Self {
            text: text.into(),
            style: SpanStyle::new(role),
        }
    }

    /// Creates an inline `Span` styled with a closed `SemanticToken`.
    #[must_use]
    pub fn from_token(text: impl Into<String>, token: SemanticToken) -> Self {
        Self {
            text: text.into(),
            style: SpanStyle::from_token(token),
        }
    }

    /// Creates a bold inline `Span` styled with a closed `SemanticToken`.
    #[must_use]
    pub fn bold_token(text: impl Into<String>, token: SemanticToken) -> Self {
        let mut span = Self::from_token(text, token);
        span.style.cell.bold = true;
        span
    }

    pub fn change(&mut self, role: SpanRole) {
        self.style = SpanStyle::new(role);
    }

    #[must_use]
    pub fn to_cells(&self, theme: &Theme) -> Vec<Cell> {
        let mut resolved_cell = self.style.cell.clone();
        if let Some(bg_tok) = &resolved_cell.bg {
            let bg_hex = theme.get(bg_tok, bg_tok).to_string();
            if matches!(self.style.role, SpanRole::Kbd | SpanRole::Mark) {
                resolved_cell = CellStyle::new(&bg_hex, true);
            } else {
                resolved_cell.bg = Some(bg_hex);
            }
        }
        let margin = " ".repeat(self.style.pad);
        let display = format!("{margin}{}{margin}", self.text);
        Line::new(
            LineSource::Text(&display, resolved_cell),
            LineStyle::default(),
        )
        .cells
    }

    #[must_use]
    pub fn render(&self, theme: &Theme, use_rich: bool) -> String {
        if !use_rich {
            return match &self.style.role {
                SpanRole::Code => format!("`{}`", self.text),
                SpanRole::Kbd => format!("[{}]", self.text),
                SpanRole::Link(url) if url != &self.text => format!("{} ({url})", self.text),
                _ => self.text.clone(),
            };
        }
        Line::new(
            LineSource::Cells(self.to_cells(theme)),
            LineStyle::default(),
        )
        .render(theme, true)
    }

    #[must_use]
    pub fn visible_width(&self, theme: &Theme, use_rich: bool) -> usize {
        visible_width(&self.render(theme, use_rich))
    }
}
