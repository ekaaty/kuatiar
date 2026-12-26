//! @file widgets/text/facade.rs
//! @brief Unified `Text` widget facade aligned 1:1 with `TextDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{TextDTO, TextRole};
use kuatiar_protocols::SemanticToken;

use crate::engine::{Reporter, Widget};
use crate::primitives::BoxStyle;
use crate::theme::Theme;
use crate::widgets::text::body::render_body;
use crate::widgets::text::caption::render_caption;
use crate::widgets::text::heading::render_heading;
use crate::widgets::text::rule::render_rule;

#[derive(Debug, Clone)]
pub struct Text<'a> {
    pub text: &'a str,
    pub role: TextRole,
    pub level: isize,
    pub token: Option<SemanticToken>,
    pub uppercase: bool,
    pub rule_before: Option<&'a str>,
    pub rule_after: Option<&'a str>,
    pub line_type: Option<&'a str>,
    pub line_style: Option<&'a str>,
    pub boxed: Option<BoxStyle>,
}

impl<'a> Text<'a> {
    #[must_use]
    pub fn new(text: &'a str, role: TextRole) -> Self {
        Self {
            text,
            role,
            level: 0,
            token: None,
            uppercase: false,
            rule_before: None,
            rule_after: None,
            line_type: None,
            line_style: None,
            boxed: None,
        }
    }

    #[must_use]
    pub fn title(text: &'a str, level: isize) -> Self {
        Self {
            uppercase: true,
            ..Self::new(text, TextRole::Title).with_level(level)
        }
    }

    #[must_use]
    pub fn subtitle(text: &'a str, level: isize) -> Self {
        Self::new(text, TextRole::Subtitle).with_level(level)
    }

    #[must_use]
    pub fn rule(level: isize, token: Option<SemanticToken>) -> Self {
        Self {
            token,
            ..Self::new("", TextRole::Rule).with_level(level)
        }
    }

    #[must_use]
    pub fn body(text: &'a str, level: usize) -> Self {
        Self::new(text, TextRole::Body).with_level(level as isize)
    }

    #[must_use]
    pub fn caption(text: &'a str, level: usize) -> Self {
        Self::new(text, TextRole::Caption).with_level(level as isize)
    }

    #[must_use]
    pub fn boxed(text: &'a str, style: BoxStyle) -> Self {
        let level = style.row.indent as isize;
        Self {
            boxed: Some(style),
            ..Self::new(text, TextRole::Body).with_level(level)
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a TextDTO) -> Self {
        Self::from_parts(&dto.text, dto.role, dto.level, dto.token, dto.uppercase)
    }

    #[must_use]
    pub fn from_parts(
        text: &'a str,
        role: TextRole,
        level: isize,
        token: Option<SemanticToken>,
        uppercase: bool,
    ) -> Self {
        Self {
            token,
            uppercase,
            ..Self::new(text, role).with_level(level)
        }
    }

    #[must_use]
    pub const fn with_level(mut self, level: isize) -> Self {
        self.level = level;
        self
    }

    #[must_use]
    pub const fn with_token(mut self, token: SemanticToken) -> Self {
        self.token = Some(token);
        self
    }

    #[must_use]
    pub const fn with_uppercase(mut self, uppercase: bool) -> Self {
        self.uppercase = uppercase;
        self
    }

    #[must_use]
    pub const fn with_rule_styles(
        mut self,
        line_type: Option<&'a str>,
        line_style: Option<&'a str>,
    ) -> Self {
        self.line_type = line_type;
        self.line_style = line_style;
        self
    }

    #[must_use]
    pub fn to_dto(&self) -> TextDTO {
        let mut dto = TextDTO::new(self.text, self.role)
            .with_level(self.level)
            .with_uppercase(self.uppercase);
        let tok = self.token.or_else(|| {
            self.boxed
                .as_ref()
                .and_then(|b| b.bg_token.as_deref())
                .map(|raw| Theme::parse_semantic_token(raw, SemanticToken::Default))
        });
        if let Some(t) = tok {
            dto = dto.with_token(t);
        }
        dto
    }
}

impl Widget for Text<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }

        match self.role {
            TextRole::Rule => render_rule(
                reporter,
                self.level,
                self.token,
                self.line_type,
                self.line_style,
            ),
            TextRole::Title | TextRole::Subtitle => render_heading(reporter, self),
            TextRole::Body => render_body(reporter, self),
            TextRole::Caption => render_caption(reporter, self),
        }
    }
}
