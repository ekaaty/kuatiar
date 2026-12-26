//! @file widgets/quote.rs
//! @brief Indented vertical-accent `Quote` widget aligned 1:1 with `QuoteDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::QuoteDTO;

use crate::engine::{Reporter, Widget};
use crate::primitives::{Box, BoxSource, BoxStyle, RowStyle};
use crate::theme::symbols::BLOCK_LEFT_BAR;

#[derive(Debug, Clone)]
pub struct Quote<'a> {
    pub text: &'a str,
    pub citation: Option<&'a str>,
    pub level: usize,
}

impl<'a> Quote<'a> {
    #[must_use]
    pub fn new(text: &'a str, level: usize) -> Self {
        Self {
            text,
            citation: None,
            level,
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a QuoteDTO) -> Self {
        Self::from_parts(&dto.text, dto.citation.as_deref(), dto.level)
    }

    #[must_use]
    pub fn from_parts(text: &'a str, citation: Option<&'a str>, level: usize) -> Self {
        Self {
            text,
            citation,
            level,
        }
    }

    #[must_use]
    pub const fn with_citation(mut self, citation: &'a str) -> Self {
        self.citation = Some(citation);
        self
    }

    #[must_use]
    pub fn to_dto(&self) -> QuoteDTO {
        let mut dto = QuoteDTO::new(self.text).with_level(self.level);
        if let Some(cit) = self.citation {
            dto = dto.with_citation(cit);
        }
        dto
    }
}

impl Widget for Quote<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }

        let fallback_width = reporter.terminal_width(self.level);
        let style = BoxStyle {
            pad_left: 1,
            pad_right: 1,
            left_bar_char: Some(BLOCK_LEFT_BAR.to_string()),
            left_bar_token: Some("border".to_string()),
            row: RowStyle {
                indent: self.level,
                ..Default::default()
            },
            ..Default::default()
        };
        Box::new(BoxSource::WrappedText(self.text, fallback_width), style)
            .render_to(reporter, fallback_width);

        if let Some(cit) = self.citation.map(str::trim).filter(|s| !s.is_empty()) {
            let formatted = reporter.format_message(&format!("— {cit}"), self.level + 1, "muted");
            reporter.write_stdout(&formatted);
        }
    }
}
