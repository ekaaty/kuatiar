//! @file outputs/v1/status.rs
//! @brief Inline operational status output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::common::default_level;
use crate::tokens::SemanticToken;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusKind {
    Notice,
    Info,
    Hint,
    Success,
    Warning,
    Error,
    Critical,
    Debug,
}

impl StatusKind {
    #[must_use]
    pub const fn defaults_to_stderr(self) -> bool {
        matches!(self, Self::Error | Self::Critical)
    }

    #[must_use]
    pub const fn token(self) -> SemanticToken {
        match self {
            Self::Notice | Self::Info | Self::Hint => SemanticToken::Info,
            Self::Success => SemanticToken::Success,
            Self::Warning => SemanticToken::Warning,
            Self::Error => SemanticToken::Error,
            Self::Critical => SemanticToken::Critical,
            Self::Debug => SemanticToken::Debug,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusDTO {
    pub kind: StatusKind,
    pub message: String,
    #[serde(default = "default_level")]
    pub level: usize,
    #[serde(default)]
    pub stderr: bool,
}

impl StatusDTO {
    #[must_use]
    pub fn new(kind: StatusKind, message: impl Into<String>, level: usize) -> Self {
        Self {
            kind,
            message: message.into(),
            level,
            stderr: kind.defaults_to_stderr(),
        }
    }
}
