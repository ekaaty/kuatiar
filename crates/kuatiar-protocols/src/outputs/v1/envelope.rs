//! @file outputs/v1/envelope.rs
//! @brief Output stream envelope (`kuatiar.outputs.v1`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::common::OUTPUT_SCHEMA;
use crate::outputs::v1::OutputDTO;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputEnvelope {
    pub schema: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(flatten)]
    pub payload: OutputDTO,
}

impl OutputEnvelope {
    #[must_use]
    pub fn new(payload: impl Into<OutputDTO>) -> Self {
        Self {
            schema: OUTPUT_SCHEMA.to_string(),
            id: None,
            correlation_id: None,
            payload: payload.into(),
        }
    }

    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    #[must_use]
    pub fn with_correlation_id(mut self, correlation_id: impl Into<String>) -> Self {
        self.correlation_id = Some(correlation_id.into());
        self
    }
}
