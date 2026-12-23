//! @file widgets/alert.rs
//! @brief GitHub-Flavored Markdown semantic callout `Alert` composed atop `Surface`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

pub use kuatiar_protocols::outputs::v1::AlertKind;
use kuatiar_protocols::outputs::v1::AlertDTO;

use crate::primitives::{
    CellStyle, Line, LineSource, LineStyle, Span, SpanRole, Surface, SurfaceSource, SurfaceStyle,
};
use crate::reporter::{Reporter, Widget};
use crate::style::wrap_visible;
use crate::symbols::{
    ALERT_CAUTION_ICON, ALERT_IMPORTANT_ICON, ALERT_NOTE_ICON, ALERT_TIP_ICON, ALERT_WARNING_ICON,
    BLOCK_LEFT_BAR,
};

const fn alert_icon(kind: AlertKind) -> &'static str {
    match kind {
        AlertKind::Note => ALERT_NOTE_ICON,
        AlertKind::Tip => ALERT_TIP_ICON,
        AlertKind::Important => ALERT_IMPORTANT_ICON,
        AlertKind::Warning => ALERT_WARNING_ICON,
        AlertKind::Caution => ALERT_CAUTION_ICON,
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
            reporter.emit_output(AlertDTO::new(self.kind, None, self.text, self.compact));
            return;
        }

        let sem_token = self.kind.token();
        let fallback_width = reporter.terminal_width(1);
        let style = SurfaceStyle {
            pad_left: 2,
            pad_right: 2,
            pad_top: 1,
            pad_bottom: 1,
            bg_token: Some(sem_token.as_str().to_string()),
            tint_alpha: Some(0.16),
            left_bar_char: Some(BLOCK_LEFT_BAR.to_string()),
            left_bar_token: Some(sem_token.as_str().to_string()),
            line: LineStyle {
                indent: 1,
                ..Default::default()
            },
            ..Default::default()
        };

        let header_label = if reporter.is_rich() {
            format!("{} {}", alert_icon(self.kind), self.kind.label())
        } else {
            format!("[{}]", self.kind.label())
        };

        let mut header_span = Span::from_token(header_label, sem_token);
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
