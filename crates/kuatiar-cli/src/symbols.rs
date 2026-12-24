//! @file symbols.rs
//! @brief Isolated structural symbols and glyphs for terminal rendering.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

pub const EXPANDER_COLLAPSED: &str = "+";
pub const EXPANDER_EXPANDED: &str = "-";

pub const LINE_CHAR_UNDER_STRONG: &str = "▬";
pub const LINE_CHAR_UNDER_THIN: &str = "▁";
pub const LINE_CHAR_SOLID_STRONG: &str = "━";
pub const LINE_CHAR_SOLID_THIN: &str = "─";
pub const LINE_CHAR_DASHED_STRONG: &str = "╍";
pub const LINE_CHAR_DASHED_THIN: &str = "╌";
pub const LINE_CHAR_DOTTED_STRONG: &str = "┉";
pub const LINE_CHAR_DOTTED_THIN: &str = "┄";

pub const BLOCK_LEFT_BAR: &str = "▎";
pub const BLOCK_GUTTER_SEP: &str = "│";
pub const FLUX_ARROW: &str = "➔";

pub const BAR_VERT_STRONG: &str = "┃";
pub const BAR_VERT_THIN: &str = "│";
pub const BAR_HORIZ_BLOCKS: [&str; 8] = ["▏", "▎", "▍", "▌", "▋", "▊", "▉", "█"];
pub const BAR_VERT_BLOCKS: [&str; 8] = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];

pub const STATUS_GENERIC: &str = "▪";
pub const STATUS_HINT: &str = "⟡";
pub const STATUS_SUCCESS: &str = "✔";
pub const STATUS_ERROR: &str = "✖";
pub const STATUS_CRITICAL: &str = "▲";
pub const STATUS_WARNING: &str = "✱";
pub const STATUS_DEBUG: &str = "❖";

pub const ALERT_NOTE_ICON: &str = "ℹ";
pub const ALERT_TIP_ICON: &str = "✦";
pub const ALERT_IMPORTANT_ICON: &str = "⚑";
pub const ALERT_WARNING_ICON: &str = "▲";
pub const ALERT_CAUTION_ICON: &str = "✖";

pub const HIGHLIGHT_STRONG: &str = "▬";
pub const HIGHLIGHT_THIN: &str = "▁";
pub const MISC_FLAG: &str = "⚑";
pub const MISC_ARROW_RIGHT: &str = "🢂";
pub const MISC_TERMINAL: &str = "$";
pub const MISC_NONE: &str = "";

pub const ITEM_BULLETS: [&str; 8] = ["▪", "▫", "•", "◦", "‣", "▹", "⬥", "⬦"];
pub const TITLE_INDICATORS: [&str; 6] = ["❱❱❱", "❱❱", "❱", "›››", "››", "›"];

#[must_use]
pub fn bullet_for_level(level: usize) -> &'static str {
    let idx = level.min(ITEM_BULLETS.len() - 1);
    ITEM_BULLETS[idx]
}

#[must_use]
pub fn title_indicator_for_level(level: isize) -> &'static str {
    if level < 0 {
        return TITLE_INDICATORS[TITLE_INDICATORS.len() - 1];
    }
    let idx = (level as usize).min(TITLE_INDICATORS.len() - 1);
    TITLE_INDICATORS[idx]
}
