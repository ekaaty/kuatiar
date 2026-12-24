//! @file actions/v1/flag_toggle.rs
//! @brief Boolean flag toggle action DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlagToggleDTO {
    pub name: String,
    pub checked: bool,
}

impl FlagToggleDTO {
    #[must_use]
    pub fn new(name: impl Into<String>, checked: bool) -> Self {
        Self {
            name: name.into(),
            checked,
        }
    }
}
