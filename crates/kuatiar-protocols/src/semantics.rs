//! @file semantics.rs
//! @brief Closed semantic criticality/state vocabulary (`SemanticType` and `SemanticKind`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

/// Closed semantic criticality/state identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticType {
    #[default]
    Default,
    Notice,
    Info,
    Hint,
    Success,
    Warning,
    Error,
    Critical,
    Debug,
}

impl SemanticType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Notice => "notice",
            Self::Info => "info",
            Self::Hint => "hint",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Critical => "critical",
            Self::Debug => "debug",
        }
    }

    #[must_use]
    pub fn from_name(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "default" => Some(Self::Default),
            "notice" | "noti" => Some(Self::Notice),
            "info" => Some(Self::Info),
            "hint" => Some(Self::Hint),
            "success" | "succ" | "done" | "completed" => Some(Self::Success),
            "warning" | "warn" => Some(Self::Warning),
            "error" => Some(Self::Error),
            "critical" | "crit" => Some(Self::Critical),
            "debug" | "dbg" => Some(Self::Debug),
            _ => None,
        }
    }

    /// Parses strictly an operational state/severity (`notice`..`debug`).
    #[must_use]
    pub fn from_state_name(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "notice" | "noti" => Some(Self::Notice),
            "info" => Some(Self::Info),
            "hint" => Some(Self::Hint),
            "success" | "succ" | "done" | "completed" => Some(Self::Success),
            "warning" | "warn" => Some(Self::Warning),
            "error" => Some(Self::Error),
            "critical" | "crit" => Some(Self::Critical),
            "debug" | "dbg" => Some(Self::Debug),
            _ => None,
        }
    }
}

/// Shared contract for specialized domain types (`StatusType`, `AlertType`, etc.)
/// that project onto `SemanticType`.
pub trait SemanticKind: Copy + Into<SemanticType> {
    fn semantic_type(self) -> SemanticType;

    fn defaults_to_stderr(self) -> bool {
        matches!(
            self.semantic_type(),
            SemanticType::Error | SemanticType::Critical
        )
    }
}

impl SemanticKind for SemanticType {
    fn semantic_type(self) -> SemanticType {
        self
    }
}
