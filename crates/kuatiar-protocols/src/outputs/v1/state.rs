//! @file outputs/v1/state.rs
//! @brief Reactive state variables output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::common::default_true;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateScope {
    #[default]
    Ephemeral,
    Session,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateDTO {
    #[serde(default)]
    pub scope: StateScope,
    #[serde(default = "default_true")]
    pub merge: bool,
    pub vars: HashMap<String, Value>,
}

impl StateDTO {
    #[must_use]
    pub fn new(scope: StateScope, merge: bool, vars: HashMap<String, Value>) -> Self {
        Self { scope, merge, vars }
    }
}
