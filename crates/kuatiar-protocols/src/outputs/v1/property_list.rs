//! @file outputs/v1/property_list.rs
//! @brief Key-value property list output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::common::default_level;
use crate::semantics::SemanticType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyEntry {
    pub key: String,
    pub value: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub semantic_type: Option<SemanticType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyListDTO {
    pub entries: Vec<PropertyEntry>,
    #[serde(default = "default_level")]
    pub level: usize,
}

impl PropertyListDTO {
    #[must_use]
    pub fn new(entries: Vec<PropertyEntry>, level: usize) -> Self {
        Self { entries, level }
    }
}
