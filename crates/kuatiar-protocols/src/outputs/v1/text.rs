//! @file outputs/v1/text.rs
//! @brief Typographic text output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::semantics::SemanticType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextRole {
    Title,
    Subtitle,
    #[default]
    Body,
    Caption,
    Rule,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextDTO {
    pub text: String,
    #[serde(default)]
    pub role: TextRole,
    #[serde(default)]
    pub level: isize,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub semantic_type: Option<SemanticType>,
    /// Optional theme palette key (e.g., `"title_0"`, `"highlight"`, custom theme keys),
    /// terminal ANSI color name, or `#rrggbb` hex override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Optional horizontal rule line style (`"under"`, `"solid"`, `"dashed"`, `"dotted"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Optional horizontal rule line weight (`"strong"`, `"thin"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
    #[serde(default)]
    pub uppercase: bool,
}

impl TextDTO {
    #[must_use]
    pub fn new(text: impl Into<String>, role: TextRole) -> Self {
        Self {
            text: text.into(),
            role,
            level: 0,
            semantic_type: None,
            color: None,
            style: None,
            weight: None,
            uppercase: false,
        }
    }

    #[must_use]
    pub const fn with_level(mut self, level: isize) -> Self {
        self.level = level;
        self
    }

    #[must_use]
    pub const fn with_semantic_type(mut self, semantic_type: SemanticType) -> Self {
        self.semantic_type = Some(semantic_type);
        self
    }

    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    #[must_use]
    pub fn with_rule_styles(
        mut self,
        style: Option<impl Into<String>>,
        weight: Option<impl Into<String>>,
    ) -> Self {
        self.style = style.map(Into::into);
        self.weight = weight.map(Into::into);
        self
    }

    #[must_use]
    pub const fn with_uppercase(mut self, uppercase: bool) -> Self {
        self.uppercase = uppercase;
        self
    }
}
