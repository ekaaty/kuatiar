//! @file widgets/mod.rs
//! @brief The 12 semantic terminal widgets aligned 1:1 with `kuatiar.outputs.v1` DTOs.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod alert;
mod badge;
mod code;
mod flow;
mod list;
mod progress;
mod property_list;
mod quote;
mod raw_data;
mod status;
mod table;
mod text;

pub use alert::{Alert, AlertType};
pub use badge::Badge;
pub use code::Code;
pub use flow::Flow;
pub use list::List;
pub use progress::{PercentPlacement, Progress};
pub use property_list::PropertyList;
pub use quote::Quote;
pub use raw_data::RawData;
pub use status::{Status, StatusType};
pub use table::{Table, TableStyleConfig};
pub use text::Text;
