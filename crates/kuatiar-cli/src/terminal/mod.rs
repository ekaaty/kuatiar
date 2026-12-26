//! @file terminal/mod.rs
//! @brief Terminal background polarity detection (`COLORFGBG`), pager support, and ANSI/WCAG helpers.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod background;
mod pager;
mod utils;

pub use background::{is_light_hex, TerminalBackground};
pub use pager::{PagerMode, PagerWriter};
pub(crate) use utils::parse_hex_rgb;
pub use utils::{
    contrast_foreground, parse_style_expr, rgb_to_hex, strip_ansi, visible_width, wrap_visible,
};
