//! @file outputs/v1/badge.rs
//! @brief Inline pill and badge output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::tokens::SemanticToken;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BadgeDTO {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default)]
    pub token: SemanticToken,
}

impl BadgeDTO {
    #[must_use]
    pub fn label(text: impl Into<String>, token: SemanticToken) -> Self {
        Self {
            text: text.into(),
            icon: None,
            token,
        }
    }

    #[must_use]
    pub fn badge(icon: impl Into<String>, text: impl Into<String>, token: SemanticToken) -> Self {
        Self {
            text: text.into(),
            icon: Some(icon.into()),
            token,
        }
    }
}
