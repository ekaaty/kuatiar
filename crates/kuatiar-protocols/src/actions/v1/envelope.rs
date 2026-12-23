//! @file actions/v1/envelope.rs
//! @brief Action stream envelope (`kuatiar.actions.v1`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::actions::v1::ActionDTO;
use crate::common::ACTION_SCHEMA;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionEnvelope {
    pub schema: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(flatten)]
    pub payload: ActionDTO,
}

impl ActionEnvelope {
    #[must_use]
    pub fn new(id: impl Into<String>, payload: impl Into<ActionDTO>) -> Self {
        Self {
            schema: ACTION_SCHEMA.to_string(),
            id: id.into(),
            correlation_id: None,
            payload: payload.into(),
        }
    }

    #[must_use]
    pub fn with_correlation_id(mut self, correlation_id: impl Into<String>) -> Self {
        self.correlation_id = Some(correlation_id.into());
        self
    }
}
