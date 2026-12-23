//! @file widgets/pill.rs
//! @brief Contrasting `Pill` widget (`label` and icon-prefixed `badge`) with automatic WCAG contrast.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::BadgeDTO;
use kuatiar_protocols::SemanticToken;

use crate::primitives::{CellStyle, Line, LineSource, LineStyle};
use crate::reporter::{Reporter, Widget};
use crate::theme::Theme;

#[derive(Debug, Clone)]
pub struct Pill<'a> {
    pub text: &'a str,
    pub icon: Option<&'a str>,
    pub bg_token: &'a str,
}

impl<'a> Pill<'a> {
    #[must_use]
    pub fn new(text: &'a str, icon: Option<&'a str>, bg_token: &'a str) -> Self {
        Self {
            text,
            icon,
            bg_token,
        }
    }

    #[must_use]
    pub fn format_inline(&self, theme: &Theme, use_rich: bool) -> String {
        let combined = match self.icon.map(str::trim).filter(|s| !s.is_empty()) {
            Some(ic) => format!("{ic} {}", self.text),
            None => self.text.to_string(),
        };
        if !use_rich {
            return format!("[ {combined} ]");
        }
        let bg_hex = theme.get(self.bg_token, self.bg_token);
        Line::new(
            LineSource::Text(&format!("  {combined}  "), CellStyle::new(bg_hex, true)),
                  LineStyle::default(),
        )
        .render(theme, true)
    }
}

impl Widget for Pill<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            let token = SemanticToken::from_name(self.bg_token).unwrap_or(SemanticToken::Info);
            let dto = match self.icon.map(str::trim).filter(|s| !s.is_empty()) {
                Some(ic) => BadgeDTO::badge(ic, self.text, token),
                None => BadgeDTO::label(self.text, token),
            };
            reporter.emit_output(dto);
            return;
        }
        let rendered = self.format_inline(reporter.theme(), reporter.is_rich());
        reporter.write_stdout(&format!("  {rendered}"));
    }
}
