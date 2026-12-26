//! @file widgets/badge.rs
//! @brief Contrasting `Badge` widget (`label` and icon-prefixed `badge`) aligned 1:1 with `BadgeDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::BadgeDTO;
use kuatiar_protocols::SemanticToken;

use crate::engine::{Reporter, Widget};
use crate::primitives::{CellStyle, Row, RowSource, RowStyle};
use crate::theme::Theme;

#[derive(Debug, Clone)]
pub struct Badge<'a> {
    pub text: &'a str,
    pub icon: Option<&'a str>,
    pub token: SemanticToken,
}

impl<'a> Badge<'a> {
    #[must_use]
    pub fn label(text: &'a str, token: SemanticToken) -> Self {
        Self {
            text,
            icon: None,
            token,
        }
    }

    #[must_use]
    pub fn new(icon: &'a str, text: &'a str, token: SemanticToken) -> Self {
        Self {
            text,
            icon: Some(icon),
            token,
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a BadgeDTO) -> Self {
        Self::from_parts(&dto.text, dto.icon.as_deref(), dto.token)
    }

    #[must_use]
    pub fn from_parts(text: &'a str, icon: Option<&'a str>, token: SemanticToken) -> Self {
        Self { text, icon, token }
    }

    #[must_use]
    pub fn to_dto(&self) -> BadgeDTO {
        match self.icon.map(str::trim).filter(|s| !s.is_empty()) {
            Some(ic) => BadgeDTO::badge(ic, self.text, self.token),
            None => BadgeDTO::label(self.text, self.token),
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
        let bg_hex = theme.color_for_token(self.token);
        Row::new(
            RowSource::Text(&format!("  {combined}  "), CellStyle::new(bg_hex, true)),
            RowStyle::default(),
        )
        .render(theme, true)
    }
}

impl Widget for Badge<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }
        let rendered = self.format_inline(reporter.theme(), reporter.is_rich());
        reporter.write_stdout(&format!("  {rendered}"));
    }
}
