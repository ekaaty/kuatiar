//! @file outputs/v1/progress.rs
//! @brief Determinate, indeterminate, and capacity progress output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::common::{default_highlight, default_max};
use crate::tokens::SemanticToken;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgressRole {
    #[default]
    Progress,
    Capacity,
}

impl ProgressRole {
    #[must_use]
    pub const fn is_default(&self) -> bool {
        matches!(self, Self::Progress)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressDTO {
    #[serde(default, skip_serializing_if = "ProgressRole::is_default")]
    pub role: ProgressRole,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(default = "default_max")]
    pub max: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default = "default_highlight")]
    pub token: SemanticToken,
}

impl ProgressDTO {
    #[must_use]
    pub fn new(value: Option<f64>, max: f64, label: Option<String>, token: SemanticToken) -> Self {
        Self::with_role(ProgressRole::Progress, value, max, label, token)
    }

    #[must_use]
    pub fn capacity(value: f64, max: f64, label: Option<String>, token: SemanticToken) -> Self {
        Self::with_role(ProgressRole::Capacity, Some(value), max, label, token)
    }

    #[must_use]
    pub fn with_role(
        role: ProgressRole,
        value: Option<f64>,
        max: f64,
        label: Option<String>,
        token: SemanticToken,
    ) -> Self {
        let safe_max = if max.is_finite() && max > 0.0 {
            max
        } else {
            default_max()
        };
        let (clean_value, percent) = match value {
            Some(v) if v.is_finite() => {
                let clamped = v.clamp(0.0, safe_max);
                let pct = ((clamped / safe_max) * 100.0).round() as u32;
                (Some(clamped), Some(pct.min(100)))
            }
            _ => (None, None),
        };

        Self {
            role,
            value: clean_value,
            max: safe_max,
            percent,
            label,
            token,
        }
    }
}
