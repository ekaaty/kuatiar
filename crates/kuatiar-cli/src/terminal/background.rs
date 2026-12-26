//! @file terminal/background.rs
//! @brief Non-blocking terminal background polarity detection (`COLORFGBG`) and contrast adaptation.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;

use crate::terminal::parse_hex_rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TerminalBackground {
    #[default]
    Dark,
    Light,
}

impl TerminalBackground {
    /// Detects whether the host terminal uses a light or dark background without blocking PTY I/O.
    #[must_use]
    pub fn detect() -> Self {
        let raw = env::var("COLORFGBG").unwrap_or_default();
        Self::from_colorfgbg(&raw).unwrap_or(Self::Dark)
    }

    /// Parses standard `fg;bg` (or `fg;ext;bg`) ANSI color indices from `COLORFGBG`.
    #[must_use]
    pub fn from_colorfgbg(raw: &str) -> Option<Self> {
        let bg_code: u8 = raw.trim().rsplit(';').next()?.trim().parse().ok()?;
        // Standard XTerm/Konsole ANSI palette: 7 (light gray) and 15 (white) are light backgrounds
        if matches!(bg_code, 7 | 15) {
            Some(Self::Light)
        } else {
            Some(Self::Dark)
        }
    }
}

/// Returns `true` when `hex` has high WCAG relative luminance (`> 0.5`, i.e., a light color).
#[must_use]
pub fn is_light_hex(hex: &str) -> bool {
    let Some((r, g, b)) = parse_hex_rgb(hex) else {
        return false;
    };
    let linear = |c: u8| -> f64 {
        let s = f64::from(c) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
    lum > 0.5
}
