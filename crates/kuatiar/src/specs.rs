//! @file specs.rs
//! @brief Semantic status routing specifications and line glyph mappings for `ConsoleReporter`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use crate::symbols::{
    LINE_CHAR_DASHED_STRONG, LINE_CHAR_DASHED_THIN, LINE_CHAR_DOTTED_STRONG, LINE_CHAR_DOTTED_THIN,
    LINE_CHAR_SOLID_STRONG, LINE_CHAR_SOLID_THIN, LINE_CHAR_UNDER_STRONG, LINE_CHAR_UNDER_THIN,
    MISC_NONE, STATUS_CRITICAL, STATUS_DEBUG, STATUS_ERROR, STATUS_GENERIC, STATUS_HINT,
    STATUS_SUCCESS, STATUS_WARNING,
};

#[derive(Debug, Clone, Copy)]
pub(crate) struct StatusSpec {
    pub symbol: &'static str,
    pub token: &'static str,
    pub is_error: bool,
}

pub(crate) fn resolve_status_spec(normalized_kind: &str) -> StatusSpec {
    match normalized_kind {
        "completed" | "done" | "success" | "succ" => StatusSpec {
            symbol: STATUS_SUCCESS,
            token: "success",
            is_error: false,
        },
        "warning" | "warn" => StatusSpec {
            symbol: STATUS_WARNING,
            token: "warning",
            is_error: false,
        },
        "error" => StatusSpec {
            symbol: STATUS_ERROR,
            token: "error",
            is_error: true,
        },
        "critical" | "crit" => StatusSpec {
            symbol: STATUS_CRITICAL,
            token: "critical",
            is_error: true,
        },
        "debug" | "dbg" => StatusSpec {
            symbol: STATUS_DEBUG,
            token: "debug",
            is_error: false,
        },
        "notice" | "noti" => StatusSpec {
            symbol: STATUS_GENERIC,
            token: "cyan",
            is_error: false,
        },
        "info" => StatusSpec {
            symbol: STATUS_GENERIC,
            token: "info",
            is_error: false,
        },
        "hint" => StatusSpec {
            symbol: STATUS_HINT,
            token: "info",
            is_error: false,
        },
        "none" => StatusSpec {
            symbol: MISC_NONE,
            token: "info",
            is_error: false,
        },
        _ => StatusSpec {
            symbol: STATUS_GENERIC,
            token: "gray",
            is_error: false,
        },
    }
}

pub(crate) fn resolve_line_glyph(
    ulevel: usize,
    line_type: Option<&str>,
    style: Option<&str>,
) -> &'static str {
    let resolved_type = line_type
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| match ulevel {
            0 => "under".to_string(),
            1 => "solid".to_string(),
            2 => "dashed".to_string(),
            _ => "dotted".to_string(),
        });

    let resolved_style = style
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if ulevel == 0 || ulevel == 1 {
                "strong".to_string()
            } else {
                "thin".to_string()
            }
        });

    match (resolved_type.as_str(), resolved_style.as_str()) {
        ("under", "strong") => LINE_CHAR_UNDER_STRONG,
        ("under", "thin") => LINE_CHAR_UNDER_THIN,
        ("dashed", "strong") => LINE_CHAR_DASHED_STRONG,
        ("dashed", "thin") => LINE_CHAR_DASHED_THIN,
        ("dotted", "strong") => LINE_CHAR_DOTTED_STRONG,
        ("dotted", "thin") => LINE_CHAR_DOTTED_THIN,
        ("solid", "strong") => LINE_CHAR_SOLID_STRONG,
        _ => LINE_CHAR_SOLID_THIN,
    }
}
