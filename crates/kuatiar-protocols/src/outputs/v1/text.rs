//! @file outputs/v1/text.rs
//! @brief Typographic text output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::tokens::SemanticToken;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<SemanticToken>,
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
            token: None,
            uppercase: false,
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
}
