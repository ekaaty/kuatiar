//! @file outputs/v1/list.rs
//! @brief Ordered and unordered list output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::common::default_level;
use crate::semantics::SemanticType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListEntry {
    pub text: String,
    #[serde(default)]
    pub nested: bool,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub semantic_type: Option<SemanticType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListDTO {
    #[serde(default)]
    pub ordered: bool,
    pub items: Vec<ListEntry>,
    #[serde(default = "default_level")]
    pub level: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
}

impl ListDTO {
    #[must_use]
    pub fn unordered(items: Vec<ListEntry>, level: usize) -> Self {
        Self {
            ordered: false,
            items,
            level,
            symbol: None,
        }
    }

    #[must_use]
    pub fn ordered(items: Vec<ListEntry>, level: usize) -> Self {
        Self {
            ordered: true,
            items,
            level,
            symbol: None,
        }
    }
}
