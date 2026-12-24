//! @file textbox.rs
//! @brief Rectangular padded container widget (`TextBox`) composed atop the `Surface` primitive.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use crate::primitives::{LineStyle, Surface, SurfaceSource, SurfaceStyle};
use crate::reporter::{Reporter, Widget};

#[derive(Debug, Clone)]
pub struct TextBoxOptions<'a> {
    pub level: usize,
    pub width: Option<usize>,
    pub pad_left: usize,
    pub pad_right: usize,
    pub pad_top: usize,
    pub pad_bottom: usize,
    pub bg_token: Option<&'a str>,
    pub tint_alpha: Option<f32>,
    pub left_bar_char: Option<&'a str>,
    pub left_bar_token: Option<&'a str>,
}

impl Default for TextBoxOptions<'_> {
    fn default() -> Self {
        Self {
            level: 1,
            width: None,
            pad_left: 2,
            pad_right: 2,
            pad_top: 0,
            pad_bottom: 0,
            bg_token: None,
            tint_alpha: None,
            left_bar_char: None,
            left_bar_token: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TextBox<'a> {
    pub content: &'a str,
    pub options: TextBoxOptions<'a>,
}

impl<'a> TextBox<'a> {
    #[must_use]
    pub fn new(content: &'a str, options: TextBoxOptions<'a>) -> Self {
        Self { content, options }
    }
}

impl Widget for TextBox<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        let opts = &self.options;
        if reporter.is_json() {
            let mut dto = kuatiar_protocols::outputs::v1::TextDTO::new(
                self.content,
                kuatiar_protocols::outputs::v1::TextRole::Body,
            )
            .with_level(opts.level as isize);
            if let Some(raw) = opts.bg_token {
                dto = dto.with_token(crate::theme::Theme::parse_semantic_token(
                    raw,
                    kuatiar_protocols::SemanticToken::Default,
                ));
            }
            reporter.emit_output(dto);
            return;
        }

        let fallback_width = reporter.terminal_width(opts.level);
        let style = SurfaceStyle {
            width: opts.width,
            pad_left: opts.pad_left,
            pad_right: opts.pad_right,
            pad_top: opts.pad_top,
            pad_bottom: opts.pad_bottom,
            bg_token: opts.bg_token.map(ToString::to_string),
            tint_alpha: opts.tint_alpha,
            left_bar_char: opts.left_bar_char.map(ToString::to_string),
            left_bar_token: opts.left_bar_token.map(ToString::to_string),
            line: LineStyle {
                indent: opts.level,
                ..Default::default()
            },
        };

        Surface::new(
            SurfaceSource::WrappedText(self.content, fallback_width),
            style,
        )
        .render_to(reporter, fallback_width);
    }
}
