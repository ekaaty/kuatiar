//! @file terminal/ansi.rs
//! @brief Terminal ANSI 16-color definitions and `COLORFGBG` background polarity detection.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;

use owo_colors::{AnsiColors, DynColors};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnsiColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
}

impl AnsiColor {
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        let trimmed = name.trim().to_ascii_lowercase();
        let raw = trimmed.strip_prefix("ansi:").unwrap_or(&trimmed);
        match raw {
            "black" => Some(Self::Black),
            "red" => Some(Self::Red),
            "green" => Some(Self::Green),
            "yellow" => Some(Self::Yellow),
            "blue" => Some(Self::Blue),
            "magenta" | "purple" => Some(Self::Magenta),
            "cyan" => Some(Self::Cyan),
            "white" => Some(Self::White),
            "bright_black" => Some(Self::BrightBlack),
            "bright_red" => Some(Self::BrightRed),
            "bright_green" => Some(Self::BrightGreen),
            "bright_yellow" => Some(Self::BrightYellow),
            "bright_blue" => Some(Self::BrightBlue),
            "bright_magenta" | "bright_purple" => Some(Self::BrightMagenta),
            "bright_cyan" => Some(Self::BrightCyan),
            "bright_white" => Some(Self::BrightWhite),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) const fn to_dyn_color(self) -> DynColors {
        let ansi = match self {
            Self::Black => AnsiColors::Black,
            Self::Red => AnsiColors::Red,
            Self::Green => AnsiColors::Green,
            Self::Yellow => AnsiColors::Yellow,
            Self::Blue => AnsiColors::Blue,
            Self::Magenta => AnsiColors::Magenta,
            Self::Cyan => AnsiColors::Cyan,
            Self::White => AnsiColors::White,
            Self::BrightBlack => AnsiColors::BrightBlack,
            Self::BrightRed => AnsiColors::BrightRed,
            Self::BrightGreen => AnsiColors::BrightGreen,
            Self::BrightYellow => AnsiColors::BrightYellow,
            Self::BrightBlue => AnsiColors::BrightBlue,
            Self::BrightMagenta => AnsiColors::BrightMagenta,
            Self::BrightCyan => AnsiColors::BrightCyan,
            Self::BrightWhite => AnsiColors::BrightWhite,
        };
        DynColors::Ansi(ansi)
    }
}
