//! @file theme/mod.rs
//! @brief Unified theme module exports (`Theme`, `ThemeError`, `SymbolSet`, store, and importers).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

pub mod defaults;
pub mod importers;
mod model;
pub mod store;
pub mod symbols;

pub use defaults::MAX_THEME_BYTES;
pub(crate) use model::sanitize_ini_value;
pub use model::{Theme, ThemeError};
pub use symbols::SymbolSet;
