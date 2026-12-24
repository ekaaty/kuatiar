//! @file tokens.rs
//! @brief Closed semantic token vocabulary.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

/// Semantic visual token identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticToken {
    #[default]
    Default,
    Muted,
    Gray,
    Border,
    Highlight,
    Link,
    Info,
    Success,
    Warning,
    Error,
    Critical,
    Debug,
    Title0,
    Title1,
    Title2,
    Title3,
    Title4,
    Title5,
}

impl SemanticToken {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Muted => "muted",
            Self::Gray => "gray",
            Self::Border => "border",
            Self::Highlight => "highlight",
            Self::Link => "link",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Critical => "critical",
            Self::Debug => "debug",
            Self::Title0 => "title_0",
            Self::Title1 => "title_1",
            Self::Title2 => "title_2",
            Self::Title3 => "title_3",
            Self::Title4 => "title_4",
            Self::Title5 => "title_5",
        }
    }

    #[must_use]
    pub fn from_name(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "default" => Some(Self::Default),
            "muted" => Some(Self::Muted),
            "gray" => Some(Self::Gray),
            "border" => Some(Self::Border),
            "highlight" => Some(Self::Highlight),
            "link" => Some(Self::Link),
            "info" => Some(Self::Info),
            "success" => Some(Self::Success),
            "warning" => Some(Self::Warning),
            "error" => Some(Self::Error),
            "critical" => Some(Self::Critical),
            "debug" => Some(Self::Debug),
            "title_0" => Some(Self::Title0),
            "title_1" => Some(Self::Title1),
            "title_2" => Some(Self::Title2),
            "title_3" => Some(Self::Title3),
            "title_4" => Some(Self::Title4),
            "title_5" => Some(Self::Title5),
            _ => None,
        }
    }
}
