//! @file engine/mod.rs
//! @brief Core `Reporter` and `Widget` contracts plus `ReportOptions`, `ReportEngine`, and `ReportProtocol`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod options;
mod protocol;
mod runner;
mod traits;

pub use kuatiar_protocols::outputs::v1::{OutputDTO, OutputEnvelope};
pub use kuatiar_protocols::{OUTPUT_SCHEMA, PROTOCOL_VERSION};

pub use options::{OutputMode, ReportOptions};
pub use protocol::ReportProtocol;
pub use runner::ReportEngine;
pub use traits::{Reporter, Widget};
