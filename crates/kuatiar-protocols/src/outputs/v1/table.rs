//! @file outputs/v1/table.rs
//! @brief Multi-column tabular output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnSpec {
    pub label: String,
    #[serde(default)]
    pub align: ColAlign,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableDTO {
    #[serde(default)]
    pub title: String,
    pub headers: Vec<ColumnSpec>,
    pub rows: Vec<Vec<String>>,
}

impl TableDTO {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        headers: Vec<ColumnSpec>,
        rows: Vec<Vec<String>>,
    ) -> Self {
        Self {
            title: title.into(),
            headers,
            rows,
        }
    }
}
