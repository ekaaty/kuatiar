//! @file outputs/v1/raw_data.rs
//! @brief Machine-readable structured JSON payload output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawDataDTO {
    pub payload: Value,
}

impl RawDataDTO {
    #[must_use]
    pub fn new(payload: Value) -> Self {
        Self { payload }
    }
}
