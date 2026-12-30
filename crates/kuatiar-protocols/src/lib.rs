//! @file lib.rs
//! @brief Public exports for `kuatiar-protocols`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

pub mod actions;
mod common;
pub mod outputs;
mod semantics;

pub use common::{ACTION_SCHEMA, OUTPUT_SCHEMA, PROTOCOL_VERSION};
pub use semantics::{SemanticKind, SemanticType};
