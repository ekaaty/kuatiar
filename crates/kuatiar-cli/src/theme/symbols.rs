//! @file symbols.rs
//! @brief Configurable semantic glyph vocabulary (`SymbolSet`) and structural box-drawing constants.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use kuatiar_protocols::outputs::v1::{AlertType, StatusType};

use crate::theme::defaults::SYMBOL_DEFAULTS;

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
pub const BAR_VERT_STRONG: &str = "┃";
pub const BAR_VERT_THIN: &str = "│";
pub const BAR_HORIZ_BLOCKS: [&str; 8] = ["▏", "▎", "▍", "▌", "▋", "▊", "▉", "█"];
pub const BAR_VERT_BLOCKS: [&str; 8] = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
pub const MISC_NONE: &str = "";

const MAX_SYMBOL_BYTES: usize = 24;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolSet {
    glyphs: HashMap<String, String>,
}

impl Default for SymbolSet {
    fn default() -> Self {
        Self {
            glyphs: SYMBOL_DEFAULTS
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect(),
        }
    }
}

impl SymbolSet {
    #[must_use]
    pub fn get<'a>(&'a self, key: &str, fallback: &'a str) -> &'a str {
        self.glyphs.get(key).map_or(fallback, String::as_str)
    }

    #[must_use]
    pub fn title_indicator(&self, level: isize) -> &str {
        let idx = if level < 0 {
            5
        } else {
            (level as usize).min(5)
        };
        let key = match idx {
            0 => "title_0",
            1 => "title_1",
            2 => "title_2",
            3 => "title_3",
            4 => "title_4",
            _ => "title_5",
        };
        self.get(key, "❱")
    }

    #[must_use]
    pub fn bullet(&self, level: usize) -> &str {
        let key = match level.min(7) {
            0 => "bullet_0",
            1 => "bullet_1",
            2 => "bullet_2",
            3 => "bullet_3",
            4 => "bullet_4",
            5 => "bullet_5",
            6 => "bullet_6",
            _ => "bullet_7",
        };
        self.get(key, "▪")
    }

    #[must_use]
    pub fn flux_arrow(&self) -> &str {
        self.get("flux_arrow", "➔")
    }

    #[must_use]
    pub fn status(&self, kind: StatusType) -> &str {
        let key = match kind {
            StatusType::Notice => "status_notice",
            StatusType::Info => "status_info",
            StatusType::Hint => "status_hint",
            StatusType::Success => "status_success",
            StatusType::Warning => "status_warning",
            StatusType::Error => "status_error",
            StatusType::Critical => "status_critical",
            StatusType::Debug => "status_debug",
        };
        self.get(key, "▪")
    }

    #[must_use]
    pub fn alert(&self, kind: AlertType) -> &str {
        let key = match kind {
            AlertType::Notice => "alert_notice",
            AlertType::Info => "alert_info",
            AlertType::Hint => "alert_hint",
            AlertType::Success => "alert_success",
            AlertType::Warning => "alert_warning",
            AlertType::Error => "alert_error",
            AlertType::Critical => "alert_critical",
            AlertType::Debug => "alert_debug",
            AlertType::Note => "alert_note",
            AlertType::Tip => "alert_tip",
            AlertType::Important => "alert_important",
            AlertType::Caution => "alert_caution",
        };
        self.get(key, "ℹ")
    }

    pub(crate) fn apply_ini_map(&mut self, map: &HashMap<String, String>) {
        for (k, v) in map {
            let trimmed = v.trim();
            if !trimmed.is_empty()
                && trimmed.len() <= MAX_SYMBOL_BYTES
                && !trimmed.chars().any(char::is_control)
            {
                self.glyphs.insert(k.clone(), trimmed.to_string());
            }
        }
    }

    pub(crate) fn write_ini_section(&self, out: &mut String) {
        out.push_str("\n[Symbols]\n");
        let mut keys: Vec<&String> = self.glyphs.keys().collect();
        keys.sort();
        for k in keys {
            out.push_str(&format!("{k}={}\n", self.glyphs[k]));
        }
    }
}
