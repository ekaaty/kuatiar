//! @file widgets/text/facade.rs
//! @brief Unified `Text` widget facade aligned 1:1 with `TextDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{TextDTO, TextRole};
use kuatiar_protocols::SemanticType;

use crate::engine::{Reporter, Widget};
use crate::primitives::BoxStyle;
use crate::widgets::text::body::render_body;
use crate::widgets::text::caption::render_caption;
use crate::widgets::text::heading::render_heading;
use crate::widgets::text::rule::render_rule;

#[derive(Debug, Clone)]
pub struct Text<'a> {
    pub text: &'a str,
    pub role: TextRole,
    pub level: isize,
    pub semantic_type: Option<SemanticType>,
    pub color: Option<&'a str>,
    pub uppercase: bool,
    pub rule_before: Option<&'a str>,
    pub rule_after: Option<&'a str>,
    pub style: Option<&'a str>,
    pub weight: Option<&'a str>,
    pub boxed: Option<BoxStyle>,
}

impl<'a> Text<'a> {
    #[must_use]
    pub fn new(text: &'a str, role: TextRole) -> Self {
        Self {
            text,
            role,
            level: 0,
            semantic_type: None,
            color: None,
            uppercase: false,
            rule_before: None,
            rule_after: None,
            style: None,
            weight: None,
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
    pub fn rule(level: isize, semantic_type: Option<SemanticType>) -> Self {
        Self {
            semantic_type,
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
        Self::from_parts(
            &dto.text,
            dto.role,
            dto.level,
            dto.semantic_type,
            dto.color.as_deref(),
            dto.uppercase,
        )
        .with_rule_styles(dto.style.as_deref(), dto.weight.as_deref())
    }

    #[must_use]
    pub fn from_parts(
        text: &'a str,
        role: TextRole,
        level: isize,
        semantic_type: Option<SemanticType>,
        color: Option<&'a str>,
        uppercase: bool,
    ) -> Self {
        Self {
            semantic_type,
            color,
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
    pub const fn with_type(mut self, semantic_type: SemanticType) -> Self {
        self.semantic_type = Some(semantic_type);
        self
    }

    #[must_use]
    pub const fn with_color(mut self, color: &'a str) -> Self {
        self.color = Some(color);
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
        style: Option<&'a str>,
        weight: Option<&'a str>,
    ) -> Self {
        self.style = style;
        self.weight = weight;
        self
    }

    #[must_use]
    pub fn resolved_color_key<'b>(&'b self, fallback: &'b str) -> &'b str {
        if let Some(c) = self.color.map(str::trim).filter(|s| !s.is_empty()) {
            return c;
        }
        if let Some(sem) = self.semantic_type {
            return sem.as_str();
        }
        fallback
    }

    #[must_use]
    pub fn to_dto(&self) -> TextDTO {
        let mut dto = TextDTO::new(self.text, self.role)
            .with_level(self.level)
            .with_uppercase(self.uppercase)
            .with_rule_styles(self.style, self.weight);
        if let Some(sem) = self.semantic_type {
            dto = dto.with_semantic_type(sem);
        }
        let col = self
            .color
            .or_else(|| self.boxed.as_ref().and_then(|b| b.bg_token.as_deref()));
        if let Some(c) = col.map(str::trim).filter(|s| !s.is_empty()) {
            dto = dto.with_color(c);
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
                self.semantic_type,
                self.color,
                self.style,
                self.weight,
            ),
            TextRole::Title | TextRole::Subtitle => render_heading(reporter, self),
            TextRole::Body => render_body(reporter, self),
            TextRole::Caption => render_caption(reporter, self),
        }
    }
}
