//! @file outputs/v1/alert.rs
//! @brief Semantic callout alert output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::tokens::SemanticToken;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl AlertKind {
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "tip" => Self::Tip,
            "important" => Self::Important,
            "warning" | "warn" => Self::Warning,
            "caution" | "danger" | "error" => Self::Caution,
            _ => Self::Note,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Tip => "tip",
            Self::Important => "important",
            Self::Warning => "warning",
            Self::Caution => "caution",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Note => "NOTE",
            Self::Tip => "TIP",
            Self::Important => "IMPORTANT",
            Self::Warning => "WARNING",
            Self::Caution => "CAUTION",
        }
    }

    #[must_use]
    pub const fn defaults_to_stderr(self) -> bool {
        matches!(self, Self::Caution)
    }

    #[must_use]
    pub const fn token(self) -> SemanticToken {
        match self {
            Self::Note => SemanticToken::Info,
            Self::Tip => SemanticToken::Success,
            Self::Important => SemanticToken::Debug,
            Self::Warning => SemanticToken::Warning,
            Self::Caution => SemanticToken::Error,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlertDTO {
    pub kind: AlertKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub text: String,
    #[serde(default)]
    pub compact: bool,
    #[serde(default)]
    pub stderr: bool,
}

impl AlertDTO {
    #[must_use]
    pub fn new(
        kind: AlertKind,
        title: Option<String>,
        text: impl Into<String>,
        compact: bool,
    ) -> Self {
        Self {
            kind,
            title,
            text: text.into(),
            compact,
            stderr: kind.defaults_to_stderr(),
        }
    }
}
