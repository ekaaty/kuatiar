//! @file widgets/badge.rs
//! @brief Contrasting `Badge` widget (`label` and icon-prefixed `badge`) aligned 1:1 with `BadgeDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::BadgeDTO;
use kuatiar_protocols::SemanticType;

use crate::engine::{Reporter, Widget};
use crate::primitives::{CellStyle, Row, RowSource, RowStyle};
use crate::terminal::sanitize_plain_inline;
use crate::theme::Theme;

#[derive(Debug, Clone)]
pub struct Badge<'a> {
    pub text: &'a str,
    pub icon: Option<&'a str>,
    pub semantic_type: SemanticType,
    pub color: Option<&'a str>,
}

impl<'a> Badge<'a> {
    #[must_use]
    pub fn label(text: &'a str, semantic_type: SemanticType) -> Self {
        Self {
            text,
            icon: None,
            semantic_type,
            color: None,
        }
    }

    #[must_use]
    pub fn new(icon: &'a str, text: &'a str, semantic_type: SemanticType) -> Self {
        Self {
            text,
            icon: Some(icon),
            semantic_type,
            color: None,
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a BadgeDTO) -> Self {
        Self::from_parts(
            &dto.text,
            dto.icon.as_deref(),
            dto.semantic_type,
            dto.color.as_deref(),
        )
    }

    #[must_use]
    pub fn from_parts(
        text: &'a str,
        icon: Option<&'a str>,
        semantic_type: SemanticType,
        color: Option<&'a str>,
    ) -> Self {
        Self {
            text,
            icon,
            semantic_type,
            color,
        }
    }

    #[must_use]
    pub const fn with_color(mut self, color: &'a str) -> Self {
        self.color = Some(color);
        self
    }

    #[must_use]
    pub fn to_dto(&self) -> BadgeDTO {
        let mut dto = match self.icon.map(str::trim).filter(|s| !s.is_empty()) {
            Some(ic) => BadgeDTO::badge(ic, self.text, self.semantic_type),
            None => BadgeDTO::label(self.text, self.semantic_type),
        };
        if let Some(c) = self.color.map(str::trim).filter(|s| !s.is_empty()) {
            dto = dto.with_color(c);
        }
        dto
    }

    #[must_use]
    pub fn format_inline(&self, theme: &Theme, use_rich: bool) -> String {
        let combined = match self.icon.map(str::trim).filter(|s| !s.is_empty()) {
            Some(ic) => format!("{ic} {}", self.text),
            None => self.text.to_string(),
        };
        if !use_rich {
            let safe = sanitize_plain_inline(&combined);
            return format!("[ {safe} ]");
        }
        let color_key = self
            .color
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.semantic_type.as_str());
        let bg_hex = theme.get(color_key, color_key);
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
