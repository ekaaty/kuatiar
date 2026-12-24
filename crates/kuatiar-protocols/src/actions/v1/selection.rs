//! @file actions/v1/selection.rs
//! @brief Component item selection action DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionDTO {
    pub component_id: String,
    pub selected_ids: Vec<String>,
}

impl SelectionDTO {
    #[must_use]
    pub fn new(component_id: impl Into<String>, selected_ids: Vec<String>) -> Self {
        Self {
            component_id: component_id.into(),
            selected_ids,
        }
    }
}
