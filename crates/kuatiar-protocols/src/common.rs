//! @file common.rs
//! @brief Protocol constants and internal serde defaults.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use crate::tokens::SemanticToken;

pub const PROTOCOL_VERSION: u8 = 1;
pub const OUTPUT_SCHEMA: &str = "kuatiar.outputs.v1";
pub const ACTION_SCHEMA: &str = "kuatiar.actions.v1";

pub(crate) const fn default_level() -> usize {
    1
}

pub(crate) const fn default_max() -> f64 {
    100.0
}

pub(crate) const fn default_highlight() -> SemanticToken {
    SemanticToken::Highlight
}

pub(crate) const fn default_true() -> bool {
    true
}
