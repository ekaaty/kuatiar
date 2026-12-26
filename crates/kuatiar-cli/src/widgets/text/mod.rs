//! @file widgets/text/mod.rs
//! @brief Typographic `Text` widget exports (`heading`, `rule`, `body`, `caption`, `facade`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod body;
mod caption;
mod facade;
mod heading;
mod rule;

pub use facade::Text;
pub(crate) use rule::render_rule;
