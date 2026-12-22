//! @file style.rs
//! @brief Terminal color, typographic style expression parser, WCAG contrast, and ANSI-aware width helpers.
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

/// Computes the visible terminal cell width of `text`, ignoring CSI (`\x1b[...m`)
/// and OSC (`\x1b]...\x07` / `\x1b]...\x1b\\`) escape sequences.
#[must_use]
pub fn visible_width(text: &str) -> usize {
    let mut width = 0usize;
    let mut rest = text;

    while !rest.is_empty() {
        if let Some(after_esc) = rest.strip_prefix('\x1b') {
            rest = skip_escape_sequence(after_esc);
            continue;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        width += char_display_width(ch);
        rest = &rest[ch.len_utf8()..];
    }
    width
}

/// Wraps `text` to `max_width` visible terminal columns without splitting ANSI/OSC
/// sequences and preserving active SGR styles across wrapped line breaks.
#[must_use]
pub fn wrap_visible(text: &str, max_width: usize) -> Vec<String> {
    let limit = max_width.max(1);
    let mut out = Vec::new();

    for raw_line in text.split('\n') {
        if raw_line.is_empty() {
            out.push(String::new());
            continue;
        }
        wrap_single_line(raw_line, limit, &mut out);
    }

    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn wrap_single_line(line: &str, limit: usize, out: &mut Vec<String>) {
    let mut current = String::new();
    let mut cur_width = 0usize;
    let mut active_sgr: Vec<String> = Vec::new();
    let mut rest = line;

    while !rest.is_empty() {
        if let Some(after_esc) = rest.strip_prefix('\x1b') {
            let next_rest = skip_escape_sequence(after_esc);
            let consumed = rest.len() - next_rest.len();
            let seq = &rest[..consumed];
            track_sgr_state(seq, &mut active_sgr);
            current.push_str(seq);
            rest = next_rest;
            continue;
        }

        let Some(ch) = rest.chars().next() else {
            break;
        };
        let cw = char_display_width(ch);

        if cur_width > 0 && cur_width + cw > limit {
            if !active_sgr.is_empty() {
                current.push_str("\x1b[0m");
            }
            out.push(current);
            current = active_sgr.concat();
            cur_width = 0;
        }

        current.push(ch);
        cur_width += cw;
        rest = &rest[ch.len_utf8()..];
    }

    out.push(current);
}

fn track_sgr_state(seq: &str, active_sgr: &mut Vec<String>) {
    if !seq.starts_with("\x1b[") || !seq.ends_with('m') {
        return;
    }
    if seq == "\x1b[0m" || seq == "\x1b[m" {
        active_sgr.clear();
    } else {
        active_sgr.push(seq.to_string());
    }
}

fn skip_escape_sequence(after_esc: &str) -> &str {
    if let Some(csi) = after_esc.strip_prefix('[') {
        for (idx, b) in csi.bytes().enumerate() {
            if (0x40..=0x7e).contains(&b) {
                return &csi[idx + 1..];
            }
        }
        return "";
    }
    if let Some(osc) = after_esc.strip_prefix(']') {
        let bytes = osc.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == 0x07 {
                return &osc[i + 1..];
            }
            if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                return &osc[i + 2..];
            }
            i += 1;
        }
        return "";
    }
    if let Some(ch) = after_esc.chars().next() {
        return &after_esc[ch.len_utf8()..];
    }
    ""
}

fn char_display_width(ch: char) -> usize {
    let cp = ch as u32;
    if cp < 0x20 || cp == 0x7f || (0x200b..=0x200d).contains(&cp) || (0xfe00..=0xfe0f).contains(&cp)
    {
        return 0;
    }
    if is_wide_codepoint(cp) {
        2
    } else {
        1
    }
}

fn is_wide_codepoint(cp: u32) -> bool {
    matches!(
        cp,
        0x1100..=0x115f
        | 0x2329..=0x232a
        | 0x2e80..=0x303e
        | 0x3040..=0x33ff
        | 0x3400..=0x4dbf
        | 0x4e00..=0x9fff
        | 0xa000..=0xa4cf
        | 0xac00..=0xd7a3
        | 0xf900..=0xfaff
        | 0xfe10..=0xfe19
        | 0xfe30..=0xfe6f
        | 0xff00..=0xff60
        | 0xffe0..=0xffe6
        | 0x1f300..=0x1f64f
        | 0x1f900..=0x1f9ff
        | 0x20000..=0x2fffd
        | 0x30000..=0x3fffd
    )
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
