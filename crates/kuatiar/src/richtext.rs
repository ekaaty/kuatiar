//! @file richtext.rs
//! @brief Structured inline text spans (`RichText` / `TextSpan`) with ANSI, OSC 8, and plain rendering.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use owo_colors::OwoColorize;

use crate::style::{contrast_foreground, parse_style_expr, visible_width};
use crate::theme::Theme;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpanKind {
    Plain,
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Code,
    Kbd,
    Mark,
    Link { url: String },
    Styled { style_expr: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextSpan {
    pub text: String,
    pub kind: SpanKind,
}

impl TextSpan {
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Plain,
        }
    }

    #[must_use]
    pub fn bold(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Bold,
        }
    }

    #[must_use]
    pub fn italic(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Italic,
        }
    }

    #[must_use]
    pub fn underline(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Underline,
        }
    }

    #[must_use]
    pub fn strikethrough(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Strikethrough,
        }
    }

    #[must_use]
    pub fn code(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Code,
        }
    }

    #[must_use]
    pub fn kbd(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Kbd,
        }
    }

    #[must_use]
    pub fn mark(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Mark,
        }
    }

    #[must_use]
    pub fn link(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Link { url: url.into() },
        }
    }

    #[must_use]
    pub fn styled(text: impl Into<String>, style_expr: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            kind: SpanKind::Styled {
                style_expr: style_expr.into(),
            },
        }
    }

    #[must_use]
    pub fn render(&self, theme: &Theme, use_rich: bool) -> String {
        if !use_rich {
            return match &self.kind {
                SpanKind::Code => format!("`{}`", self.text),
                SpanKind::Kbd => format!("[{}]", self.text),
                SpanKind::Link { url } if url != &self.text => format!("{} ({url})", self.text),
                _ => self.text.clone(),
            };
        }

        match &self.kind {
            SpanKind::Plain => self.text.clone(),
            SpanKind::Bold => self.text.bold().to_string(),
            SpanKind::Italic => self.text.italic().to_string(),
            SpanKind::Underline => self.text.underline().to_string(),
            SpanKind::Strikethrough => self.text.strikethrough().to_string(),
            SpanKind::Code => {
                let style = theme.resolve_style("info");
                format!(" {} ", self.text).style(style).to_string()
            }
            SpanKind::Kbd => {
                let bg = theme.get("border", "gray");
                let fg = contrast_foreground(bg);
                let style = parse_style_expr(&format!("bold {fg} on {bg}"));
                format!(" {} ", self.text).style(style).to_string()
            }
            SpanKind::Mark => {
                let bg = theme.get("warning", "yellow");
                let fg = contrast_foreground(bg);
                let style = parse_style_expr(&format!("bold {fg} on {bg}"));
                format!(" {} ", self.text).style(style).to_string()
            }
            SpanKind::Link { url } => {
                let style = theme.resolve_style("link").underline();
                let styled_text = self.text.style(style).to_string();
                let safe_url = sanitize_osc8_url(url);
                format!("\x1b]8;;{safe_url}\x1b\\{styled_text}\x1b]8;;\x1b\\")
            }
            SpanKind::Styled { style_expr } => {
                let style = theme.resolve_style(style_expr);
                self.text.style(style).to_string()
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RichText {
    pub spans: Vec<TextSpan>,
}

impl RichText {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn push(mut self, span: TextSpan) -> Self {
        self.spans.push(span);
        self
    }

    pub fn add(&mut self, span: TextSpan) {
        self.spans.push(span);
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    #[must_use]
    pub fn plain_text(&self) -> String {
        self.spans.iter().map(|s| s.text.as_str()).collect()
    }

    #[must_use]
    pub fn render(&self, theme: &Theme, use_rich: bool) -> String {
        self.spans
            .iter()
            .map(|s| s.render(theme, use_rich))
            .collect()
    }

    #[must_use]
    pub fn visible_width(&self, theme: &Theme, use_rich: bool) -> usize {
        visible_width(&self.render(theme, use_rich))
    }
}

fn sanitize_osc8_url(url: &str) -> String {
    url.chars()
        .filter(|&c| !c.is_control() && c != '\x1b' && c != '\x07')
        .collect()
}
