//! @file mod.rs
//! @brief Reporter-agnostic terminal UI widgets implementing the `Widget` trait.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod alert;
mod bar;
mod blockquote;
mod codebox;
mod flux;
mod json_dump;
mod list;
mod listitem;
mod pill;
mod progress;
mod rule;
mod table;
mod textbox;
mod title;

pub use alert::{Alert, AlertKind};
pub use bar::{Bar, BarDirection, BarOptions, BarStyle};
pub use blockquote::Blockquote;
pub use codebox::{CodeBox, CodeBoxOptions};
pub use flux::Flux;
pub use json_dump::JsonDump;
pub use list::{List, ListKind};
pub use listitem::{ListItem, ListMarker};
pub use pill::Pill;
pub use progress::{PercentPlacement, Progress, ProgressOptions};
pub use rule::Rule;
pub use table::{Table, TableData, TableRow, TableStyleConfig};
pub use textbox::{TextBox, TextBoxOptions};
pub use title::{Title, TitleOptions};
