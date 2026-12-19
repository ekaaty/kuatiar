//! @file style.rs
//! @brief Terminal color, typographic style expression parser, and WCAG contrast helpers.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use owo_colors::{AnsiColors, DynColors, Style};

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
pub fn contrast_foreground(bg_hex: &str) -> &'static str {
    let Some(hex) = bg_hex.trim().strip_prefix('#') else {
        return "#000000";
    };
    let (r, g, b) = if hex.len() == 6 {
        let Ok(r) = u8::from_str_radix(&hex[0..2], 16) else {
            return "#000000";
        };
        let Ok(g) = u8::from_str_radix(&hex[2..4], 16) else {
            return "#000000";
        };
        let Ok(b) = u8::from_str_radix(&hex[4..6], 16) else {
            return "#000000";
        };
        (r, g, b)
    } else if hex.len() == 3 {
        let Ok(r) = u8::from_str_radix(&hex[0..1], 16) else {
            return "#000000";
        };
        let Ok(g) = u8::from_str_radix(&hex[1..2], 16) else {
            return "#000000";
        };
        let Ok(b) = u8::from_str_radix(&hex[2..3], 16) else {
            return "#000000";
        };
        (r * 17, g * 17, b * 17)
    } else {
        return "#000000";
    };

    let luma = (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
    if luma >= 128 {
        "#000000"
    } else {
        "#ffffff"
    }
}

#[must_use]
pub fn parse_style_expr(expr: &str) -> Style {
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
    if let Some(hex) = tok.strip_prefix('#') {
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            return Some(DynColors::Rgb(r, g, b));
        }
        if hex.len() == 3 {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            return Some(DynColors::Rgb(r, g, b));
        }
        return None;
    }
    let ansi = match tok {
        "black" => AnsiColors::Black,
        "red" => AnsiColors::Red,
        "green" => AnsiColors::Green,
        "yellow" => AnsiColors::Yellow,
        "blue" => AnsiColors::Blue,
        "magenta" => AnsiColors::Magenta,
        "cyan" => AnsiColors::Cyan,
        "white" => AnsiColors::White,
        "bright_black" => AnsiColors::BrightBlack,
        "bright_red" => AnsiColors::BrightRed,
        "bright_green" => AnsiColors::BrightGreen,
        "bright_yellow" => AnsiColors::BrightYellow,
        "bright_blue" => AnsiColors::BrightBlue,
        "bright_magenta" => AnsiColors::BrightMagenta,
        "bright_cyan" => AnsiColors::BrightCyan,
        "bright_white" => AnsiColors::BrightWhite,
        _ => return None,
    };
    Some(DynColors::Ansi(ansi))
}
