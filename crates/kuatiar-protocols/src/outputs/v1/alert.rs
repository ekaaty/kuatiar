//! @file outputs/v1/alert.rs
//! @brief Semantic callout alert output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::common::default_level;
use crate::semantics::{SemanticKind, SemanticType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertType {
    Notice,
    Info,
    Hint,
    Success,
    Warning,
    Error,
    Critical,
    Debug,
    Note,
    Tip,
    Important,
    Caution,
}

impl AlertType {
    #[must_use]
    pub fn parse_strict(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "notice" | "noti" => Some(Self::Notice),
            "info" => Some(Self::Info),
            "hint" => Some(Self::Hint),
            "success" | "succ" | "done" | "completed" => Some(Self::Success),
            "warning" | "warn" => Some(Self::Warning),
            "error" => Some(Self::Error),
            "critical" | "crit" => Some(Self::Critical),
            "debug" | "dbg" => Some(Self::Debug),
            "note" => Some(Self::Note),
            "tip" => Some(Self::Tip),
            "important" => Some(Self::Important),
            "caution" | "danger" => Some(Self::Caution),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Notice => "notice",
            Self::Info => "info",
            Self::Hint => "hint",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Critical => "critical",
            Self::Debug => "debug",
            Self::Note => "note",
            Self::Tip => "tip",
            Self::Important => "important",
            Self::Caution => "caution",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Notice => "NOTICE",
            Self::Info => "INFO",
            Self::Hint => "HINT",
            Self::Success => "SUCCESS",
            Self::Warning => "WARNING",
            Self::Error => "ERROR",
            Self::Critical => "CRITICAL",
            Self::Debug => "DEBUG",
            Self::Note => "NOTE",
            Self::Tip => "TIP",
            Self::Important => "IMPORTANT",
            Self::Caution => "CAUTION",
        }
    }

    #[must_use]
    pub const fn semantic_type(self) -> SemanticType {
        match self {
            Self::Notice | Self::Important => SemanticType::Notice,
            Self::Info | Self::Note => SemanticType::Info,
            Self::Hint => SemanticType::Hint,
            Self::Success | Self::Tip => SemanticType::Success,
            Self::Warning => SemanticType::Warning,
            Self::Error | Self::Caution => SemanticType::Error,
            Self::Critical => SemanticType::Critical,
            Self::Debug => SemanticType::Debug,
        }
    }

    #[must_use]
    pub const fn defaults_to_stderr(self) -> bool {
        matches!(self, Self::Error | Self::Critical | Self::Caution)
    }
}

impl From<AlertType> for SemanticType {
    fn from(value: AlertType) -> Self {
        value.semantic_type()
    }
}

impl SemanticKind for AlertType {
    fn semantic_type(self) -> SemanticType {
        Self::semantic_type(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlertDTO {
    #[serde(rename = "type")]
    pub kind: AlertType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub text: String,
    #[serde(default)]
    pub compact: bool,
    #[serde(default = "default_level")]
    pub level: usize,
    #[serde(default)]
    pub stderr: bool,
}

impl AlertDTO {
    #[must_use]
    pub fn new(
        kind: AlertType,
        title: Option<String>,
        text: impl Into<String>,
        compact: bool,
    ) -> Self {
        Self {
            kind,
            title,
            text: text.into(),
            compact,
            level: default_level(),
            stderr: kind.defaults_to_stderr(),
        }
    }

    #[must_use]
    pub const fn with_level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }
}
