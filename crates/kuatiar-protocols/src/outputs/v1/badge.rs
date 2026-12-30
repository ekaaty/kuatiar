//! @file outputs/v1/badge.rs
//! @brief Inline pill and badge output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::semantics::SemanticType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BadgeDTO {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(rename = "type", default)]
    pub semantic_type: SemanticType,
    /// Optional theme palette key (e.g., `"title_0"`, `"highlight"`, custom theme keys),
    /// terminal ANSI color name, or `#rrggbb` hex override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

impl BadgeDTO {
    #[must_use]
    pub fn label(text: impl Into<String>, semantic_type: SemanticType) -> Self {
        Self {
            text: text.into(),
            icon: None,
            semantic_type,
            color: None,
        }
    }

    #[must_use]
    pub fn badge(
        icon: impl Into<String>,
        text: impl Into<String>,
        semantic_type: SemanticType,
    ) -> Self {
        Self {
            text: text.into(),
            icon: Some(icon.into()),
            semantic_type,
            color: None,
        }
    }

    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}
