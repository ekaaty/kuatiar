//! @file terminal/termutils.rs
//! @brief ANSI-aware terminal visible width calculation, escape stripping, and line wrapping.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

fn visible_chars(mut rest: &str) -> impl Iterator<Item = char> + '_ {
    std::iter::from_fn(move || {
        while let Some(after_esc) = rest.strip_prefix('\x1b') {
            rest = skip_escape_sequence(after_esc);
        }
        let ch = rest.chars().next()?;
        rest = &rest[ch.len_utf8()..];
        Some(ch)
    })
}

/// Removes CSI (`\x1b[...`) and OSC (`\x1b]...\x07` / `\x1b]...\x1b\\`) escape sequences from `text`.
#[must_use]
pub fn strip_ansi(text: &str) -> String {
    visible_chars(text).collect()
}

/// Strips all escape sequences and unsafe control characters while preserving `\n` and `\t`.
#[must_use]
pub fn sanitize_plain(text: &str) -> String {
    strip_ansi(text)
        .chars()
        .filter(|&c| !c.is_control() || c == '\n' || c == '\t')
        .collect()
}

/// Strips all escape sequences and all control characters (including `\n` and `\r`).
#[must_use]
pub fn sanitize_plain_inline(text: &str) -> String {
    strip_ansi(text)
        .chars()
        .filter(|&c| !c.is_control())
        .collect()
}

/// Computes the visible terminal cell width of `text`, ignoring CSI (`\x1b[...m`)
/// and OSC (`\x1b]...\x07` / `\x1b]...\x1b\\`) escape sequences.
#[must_use]
pub fn visible_width(text: &str) -> usize {
    visible_chars(text).map(char_display_width).sum()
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
    if cp < 0x20
        || (0x7f..=0x9f).contains(&cp)
        || (0x200b..=0x200d).contains(&cp)
        || (0xfe00..=0xfe0f).contains(&cp)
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

/// Strips all terminal escape sequences except safe CSI SGR (`\x1b[<digits;>m`) styling codes.
#[must_use]
pub fn sanitize_sgr_only(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while !rest.is_empty() {
        if let Some(after_esc) = rest.strip_prefix('\x1b') {
            let next_rest = skip_escape_sequence(after_esc);
            let consumed = rest.len() - next_rest.len();
            let seq = &rest[..consumed];
            if is_safe_sgr_sequence(seq) {
                out.push_str(seq);
            }
            rest = next_rest;
            continue;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        if !ch.is_control() || ch == '\t' {
            out.push(ch);
        }
        rest = &rest[ch.len_utf8()..];
    }

    out
}

fn is_safe_sgr_sequence(seq: &str) -> bool {
    let Some(body) = seq.strip_prefix("\x1b[").and_then(|s| s.strip_suffix('m')) else {
        return false;
    };
    body.bytes().all(|b| b.is_ascii_digit() || b == b';')
}
