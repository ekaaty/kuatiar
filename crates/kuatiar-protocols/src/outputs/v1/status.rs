//! @file outputs/v1/status.rs
//! @brief Inline operational status output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::common::default_level;
use crate::semantics::{SemanticKind, SemanticType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusType {
    Notice,
    Info,
    Hint,
    Success,
    Warning,
    Error,
    Critical,
    Debug,
}

impl StatusType {
    #[must_use]
    pub fn parse_strict(raw: &str) -> Option<Self> {
        match SemanticType::from_state_name(raw)? {
            SemanticType::Notice => Some(Self::Notice),
            SemanticType::Info => Some(Self::Info),
            SemanticType::Hint => Some(Self::Hint),
            SemanticType::Success => Some(Self::Success),
            SemanticType::Warning => Some(Self::Warning),
            SemanticType::Error => Some(Self::Error),
            SemanticType::Critical => Some(Self::Critical),
            SemanticType::Debug => Some(Self::Debug),
            SemanticType::Default => None,
        }
    }

    #[must_use]
    pub const fn semantic_type(self) -> SemanticType {
        match self {
            Self::Notice => SemanticType::Notice,
            Self::Info => SemanticType::Info,
            Self::Hint => SemanticType::Hint,
            Self::Success => SemanticType::Success,
            Self::Warning => SemanticType::Warning,
            Self::Error => SemanticType::Error,
            Self::Critical => SemanticType::Critical,
            Self::Debug => SemanticType::Debug,
        }
    }

    #[must_use]
    pub const fn defaults_to_stderr(self) -> bool {
        matches!(self, Self::Error | Self::Critical)
    }
}

impl From<StatusType> for SemanticType {
    fn from(value: StatusType) -> Self {
        value.semantic_type()
    }
}

impl SemanticKind for StatusType {
    fn semantic_type(self) -> SemanticType {
        Self::semantic_type(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusDTO {
    #[serde(rename = "type")]
    pub kind: StatusType,
    pub message: String,
    #[serde(default = "default_level")]
    pub level: usize,
    #[serde(default)]
    pub stderr: bool,
}

impl StatusDTO {
    #[must_use]
    pub fn new(kind: StatusType, message: impl Into<String>, level: usize) -> Self {
        Self {
            kind,
            message: message.into(),
            level,
            stderr: kind.defaults_to_stderr(),
        }
    }
}
