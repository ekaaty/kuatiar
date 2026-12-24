//! @file outputs/v1/flow.rs
//! @brief Linear pipeline and directed acyclic graph output DTO.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde::{Deserialize, Serialize};

use crate::common::default_highlight;
use crate::tokens::SemanticToken;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowNode {
    pub id: String,
    pub label: String,
    #[serde(default = "default_highlight")]
    pub token: SemanticToken,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowEdge {
    pub from: String,
    pub to: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowDTO {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub nodes: Vec<FlowNode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<FlowEdge>,
}

impl FlowDTO {
    #[must_use]
    pub fn pipeline(label: Option<String>, nodes: Vec<FlowNode>) -> Self {
        Self {
            label,
            nodes,
            edges: Vec::new(),
        }
    }

    #[must_use]
    pub fn graph(label: Option<String>, nodes: Vec<FlowNode>, edges: Vec<FlowEdge>) -> Self {
        Self {
            label,
            nodes,
            edges,
        }
    }
}
