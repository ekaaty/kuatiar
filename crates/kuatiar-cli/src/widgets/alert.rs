//! @file alert.rs
//! @brief GitHub-Flavored Markdown semantic callout `Alert` composed atop `Surface`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde_json::json;

use crate::primitives::{
    CellStyle, Line, LineSource, LineStyle, Span, SpanRole, Surface, SurfaceSource, SurfaceStyle,
};
use crate::reporter::{Reporter, Widget};
use crate::style::wrap_visible;
use crate::symbols::{
    ALERT_CAUTION_ICON, ALERT_IMPORTANT_ICON, ALERT_NOTE_ICON, ALERT_TIP_ICON, ALERT_WARNING_ICON,
    BLOCK_LEFT_BAR,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl AlertKind {
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "tip" => Self::Tip,
            "important" => Self::Important,
            "warning" | "warn" => Self::Warning,
            "caution" | "danger" | "error" => Self::Caution,
            _ => Self::Note,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Tip => "tip",
            Self::Important => "important",
            Self::Warning => "warning",
            Self::Caution => "caution",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Note => "NOTE",
            Self::Tip => "TIP",
            Self::Important => "IMPORTANT",
            Self::Warning => "WARNING",
            Self::Caution => "CAUTION",
        }
    }

    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Note => ALERT_NOTE_ICON,
            Self::Tip => ALERT_TIP_ICON,
            Self::Important => ALERT_IMPORTANT_ICON,
            Self::Warning => ALERT_WARNING_ICON,
            Self::Caution => ALERT_CAUTION_ICON,
        }
    }

    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Note => "info",
            Self::Tip => "success",
            Self::Important => "debug",
            Self::Warning => "warning",
            Self::Caution => "error",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Alert<'a> {
    pub kind: AlertKind,
    pub text: &'a str,
    pub compact: bool,
}

impl<'a> Alert<'a> {
    #[must_use]
    pub fn new(kind: AlertKind, text: &'a str, compact: bool) -> Self {
        Self {
            kind,
            text,
            compact,
        }
    }
}

impl Widget for Alert<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_event(
                "alert",
                json!({
                    "kind": self.kind.as_str(),
                    "text": self.text,
                    "compact": self.compact,
                }),
            );
            return;
        }

        let token = self.kind.token();
        let fallback_width = reporter.terminal_width(1);
        let style = SurfaceStyle {
            pad_left: 2,
            pad_right: 2,
            pad_top: 1,
            pad_bottom: 1,
            bg_token: Some(token.to_string()),
            tint_alpha: Some(0.16),
            left_bar_char: Some(BLOCK_LEFT_BAR.to_string()),
            left_bar_token: Some(token.to_string()),
            line: LineStyle {
                indent: 1,
                ..Default::default()
            },
            ..Default::default()
        };

        let header_label = if reporter.is_rich() {
            format!("{} {}", self.kind.icon(), self.kind.label())
        } else {
            format!("[{}]", self.kind.label())
        };
        let mut header_span = Span::new(header_label, SpanRole::Token(token.to_string()));
        header_span.style.cell.bold = true;

        let inner_w = style.inner_width(fallback_width);
        let theme = reporter.theme();
        let mut lines = Vec::with_capacity(style.pad_top + style.pad_bottom + 4);
        lines.extend(std::iter::repeat_n(Line::default(), style.pad_top));

        if self.compact {
            let prefix = format!("{} ", header_span.text);
            let combined = format!("{prefix}{}", self.text);
            for (idx, raw) in wrap_visible(&combined, inner_w).into_iter().enumerate() {
                if idx == 0 {
                    let body_rest = raw.strip_prefix(&prefix).unwrap_or("");
                    let spans = [
                        header_span.clone(),
                        Span::new(format!(" {body_rest}"), SpanRole::Plain),
                    ];
                    lines.push(Line::new(
                        LineSource::Spans(&spans, theme),
                        LineStyle::default(),
                    ));
                } else {
                    lines.push(Line::new(
                        LineSource::Text(&raw, CellStyle::default()),
                        LineStyle::default(),
                    ));
                }
            }
        } else {
            lines.push(Line::new(
                LineSource::Spans(&[header_span], theme),
                LineStyle::default(),
            ));
            lines.push(Line::default());
            for raw in wrap_visible(self.text, inner_w) {
                lines.push(Line::new(
                    LineSource::Text(&raw, CellStyle::default()),
                    LineStyle::default(),
                ));
            }
        }

        lines.extend(std::iter::repeat_n(Line::default(), style.pad_bottom));

        Surface::new(SurfaceSource::Lines(lines), style).render_to(reporter, fallback_width);
    }
}
