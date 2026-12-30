//! @file outputs/v1/progress.rs
//! @brief Determinate, indeterminate, and capacity progress output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::common::default_max;
use crate::semantics::SemanticType;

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
    #[serde(rename = "type", default)]
    pub semantic_type: SemanticType,
    /// Optional theme palette key (e.g., `"title_0"`, `"highlight"`, custom theme keys),
    /// terminal ANSI color name, or `#rrggbb` hex override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

impl ProgressDTO {
    #[must_use]
    pub fn new(
        value: Option<f64>,
        max: f64,
        label: Option<String>,
        semantic_type: SemanticType,
    ) -> Self {
        Self::with_role(ProgressRole::Progress, value, max, label, semantic_type)
    }

    #[must_use]
    pub fn capacity(
        value: f64,
        max: f64,
        label: Option<String>,
        semantic_type: SemanticType,
    ) -> Self {
        Self::with_role(
            ProgressRole::Capacity,
            Some(value),
            max,
            label,
            semantic_type,
        )
    }

    #[must_use]
    pub fn with_role(
        role: ProgressRole,
        value: Option<f64>,
        max: f64,
        label: Option<String>,
        semantic_type: SemanticType,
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
            semantic_type,
            color: None,
        }
    }

    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}
