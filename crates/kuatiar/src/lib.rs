//! @file lib.rs
//! @brief Public library exports for the Kuatiar Rust terminal rendering engine.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

pub mod colorscheme;
pub mod defaults;
pub mod protocol;
pub mod reporter;
pub mod style;
pub mod symbols;
pub mod table;
pub mod theme;
pub mod widgets;

pub use protocol::{OutputMode, PROTOCOL_VERSION};
pub use reporter::{ConsoleReporter, TitleOptions};
pub use table::{TableData, TableRow, TableStyleConfig};
pub use theme::{Theme, ThemeError, MAX_THEME_BYTES};
