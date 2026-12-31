//! @file terminal/mod.rs
//! @brief Terminal ANSI/background definitions, WCAG color helpers, pager support, and cell geometry.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod ansi;
mod colorutils;
mod pager;
mod termutils;

pub use ansi::{AnsiColor, TerminalBackground};
pub use colorutils::{
    contrast_foreground, is_ansi_color_name, is_light_hex, is_valid_color_spec, rgb_to_hex,
};
pub(crate) use colorutils::{parse_hex_rgb, parse_style_expr};
pub use pager::{PagerMode, PagerWriter};
pub use termutils::{
    sanitize_plain, sanitize_plain_inline, sanitize_sgr_only, strip_ansi, visible_width,
    wrap_visible,
};
