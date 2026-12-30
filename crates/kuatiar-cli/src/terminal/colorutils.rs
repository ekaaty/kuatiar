//! @file terminal/colorutils.rs
//! @brief Hex/RGB conversion, WCAG luminance contrast, and SGR style expression parsing.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::SemanticType;
use owo_colors::{DynColors, Style};

use crate::terminal::ansi::AnsiColor;
use crate::theme::defaults::DEFAULT_PALETTE;

/// Returns `true` if `name` is a recognized terminal ANSI color identifier.
#[must_use]
pub fn is_ansi_color_name(name: &str) -> bool {
    AnsiColor::from_name(name).is_some()
}

/// Validates whether `raw` is a semantic type, theme palette key, terminal ANSI color, or `#rgb`/`#rrggbb` hex.
#[must_use]
pub fn is_valid_color_spec(raw: &str) -> bool {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return false;
    }
    if SemanticType::from_name(&trimmed).is_some() {
        return true;
    }
    if DEFAULT_PALETTE.iter().any(|(key, _)| *key == trimmed) {
        return true;
    }
    is_ansi_color_name(&trimmed) || parse_hex_rgb(&trimmed).is_some()
}

#[must_use]
pub fn rgb_to_hex(val: &str) -> Option<String> {
    if val.starts_with('#') {
        return Some(val.to_string());
    }
    let parts: Vec<&str> = val.split(',').collect();
    if parts.len() != 3 && parts.len() != 4 {
        return None;
    }
    let r: u8 = parts[0].trim().parse().ok()?;
    let g: u8 = parts[1].trim().parse().ok()?;
    let b: u8 = parts[2].trim().parse().ok()?;
    Some(format!("#{r:02x}{g:02x}{b:02x}"))
}

#[must_use]
pub(crate) fn parse_hex_rgb(hex_str: &str) -> Option<(u8, u8, u8)> {
    let hex = hex_str.trim().strip_prefix('#')?;
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        return Some((r, g, b));
    }
    if hex.len() == 3 {
        let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
        let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
        let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
        return Some((r, g, b));
    }
    None
}

fn relative_luminance(r: u8, g: u8, b: u8) -> f64 {
    let linear = |c: u8| -> f64 {
        let s = f64::from(c) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

/// Returns `true` when `hex` has high WCAG relative luminance (`> 0.5`, i.e., a light color).
#[must_use]
pub fn is_light_hex(hex: &str) -> bool {
    let Some((r, g, b)) = parse_hex_rgb(hex) else {
        return false;
    };
    relative_luminance(r, g, b) > 0.5
}

#[must_use]
pub fn contrast_foreground(bg_hex: &str) -> &'static str {
    let Some((r, g, b)) = parse_hex_rgb(bg_hex) else {
        return "#181a1c";
    };
    if relative_luminance(r, g, b) > 0.179 {
        "#181a1c"
    } else {
        "#ffffff"
    }
}

#[must_use]
pub(crate) fn parse_style_expr(expr: &str) -> Style {
    let mut style = Style::new();
    let lower = expr.trim().to_ascii_lowercase();
    let mut expect_bg = false;

    for tok in lower.split_whitespace() {
        if tok == "on" {
            expect_bg = true;
            continue;
        }
        if expect_bg {
            if let Some(col) = parse_color_token(tok) {
                style = style.on_color(col);
            }
            expect_bg = false;
            continue;
        }
        match tok {
            "bold" => style = style.bold(),
            "dim" => style = style.dimmed(),
            "italic" => style = style.italic(),
            "underline" => style = style.underline(),
            "strikethrough" | "strike" => style = style.strikethrough(),
            "default" | "none" => {}
            _ => {
                if let Some(col) = parse_color_token(tok) {
                    style = style.color(col);
                }
            }
        }
    }
    style
}

fn parse_color_token(tok: &str) -> Option<DynColors> {
    if let Some((r, g, b)) = parse_hex_rgb(tok) {
        return Some(DynColors::Rgb(r, g, b));
    }
    AnsiColor::from_name(tok).map(AnsiColor::to_dyn_color)
}
