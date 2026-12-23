//! @file widgets/title.rs
//! @brief Hierarchical section `Title` widget with automatic indicator and optional horizontal rules.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{TextDTO, TextRole};
use kuatiar_protocols::SemanticToken;

use crate::reporter::{Reporter, Widget};
use crate::symbols::title_indicator_for_level;
use crate::widgets::rule::Rule;

#[derive(Debug, Clone)]
pub struct TitleOptions<'a> {
    pub rule_before: Option<&'a str>,
    pub rule_after: Option<&'a str>,
    pub no_rule_after: bool,
    pub color_token: Option<&'a str>,
    pub uppercase: bool,
}

impl Default for TitleOptions<'_> {
    fn default() -> Self {
        Self {
            rule_before: None,
            rule_after: None,
            no_rule_after: false,
            color_token: None,
            uppercase: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Title<'a> {
    pub text: &'a str,
    pub level: isize,
    pub options: TitleOptions<'a>,
}

impl<'a> Title<'a> {
    #[must_use]
    pub fn new(text: &'a str, level: isize, options: TitleOptions<'a>) -> Self {
        Self {
            text,
            level,
            options,
        }
    }
}

impl Widget for Title<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        let default_token = match self.level {
            0 => "title_0",
            1 => "title_1",
            2 => "title_2",
            3 => "title_3",
            4 => "title_4",
            5 => "title_5",
            _ => "default",
        };
        let resolved_color = self.options.color_token.unwrap_or(default_token);

        if reporter.is_json() {
            let role = if self.options.no_rule_after || self.level < 0 {
                TextRole::Subtitle
            } else {
                TextRole::Title
            };
            let mut dto = TextDTO::new(self.text, role)
            .with_level(self.level)
            .with_uppercase(self.options.uppercase);
            if let Some(tok) = SemanticToken::from_name(resolved_color) {
                dto = dto.with_token(tok);
            }
            reporter.emit_output(dto);
            return;
        }

        let indicator = title_indicator_for_level(self.level);
        if let Some(up) = self.options.rule_before {
            Rule::new(self.level, self.options.color_token, None, Some(up)).render(reporter);
        }

        let display_level = if self.level < 0 {
            1
        } else {
            self.level as usize
        };

        let heading_text = if self.options.uppercase {
            self.text.to_uppercase()
        } else {
            self.text.to_string()
        };
        let header = reporter.format_message(
            &format!("{indicator} {heading_text}"),
                                             display_level,
                                             resolved_color,
        );
        reporter.write_stdout(&format!("\n {header}"));

        if !self.options.no_rule_after {
            Rule::new(
                self.level,
                self.options.color_token,
                None,
                self.options.rule_after,
            )
            .render(reporter);
        }
    }
}
