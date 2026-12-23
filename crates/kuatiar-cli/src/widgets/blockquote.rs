//! @file blockquote.rs
//! @brief Indented vertical-accent `Blockquote` widget composed atop `Surface`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde_json::json;

use crate::primitives::{LineStyle, Surface, SurfaceSource, SurfaceStyle};
use crate::reporter::{Reporter, Widget};
use crate::symbols::BLOCK_LEFT_BAR;

#[derive(Debug, Clone)]
pub struct Blockquote<'a> {
    pub text: &'a str,
    pub level: usize,
}

impl<'a> Blockquote<'a> {
    #[must_use]
    pub fn new(text: &'a str, level: usize) -> Self {
        Self { text, level }
    }
}

impl Widget for Blockquote<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_event(
                "blockquote",
                json!({ "text": self.text, "level": self.level }),
            );
            return;
        }

        let fallback_width = reporter.terminal_width(self.level);
        let style = SurfaceStyle {
            pad_left: 1,
            pad_right: 1,
            left_bar_char: Some(BLOCK_LEFT_BAR.to_string()),
            left_bar_token: Some("border".to_string()),
            line: LineStyle {
                indent: self.level,
                ..Default::default()
            },
            ..Default::default()
        };
        Surface::new(SurfaceSource::WrappedText(self.text, fallback_width), style)
            .render_to(reporter, fallback_width);
    }
}
