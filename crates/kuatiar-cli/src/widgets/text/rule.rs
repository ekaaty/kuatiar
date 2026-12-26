//! @file widgets/text/rule.rs
//! @brief Horizontal rule rendering helpers for `Text` (`TextRole::Rule`) and `Table`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::SemanticToken;

use crate::engine::Reporter;
use crate::primitives::{CellStyle, Row, RowStyle};
use crate::theme::symbols::{
    LINE_CHAR_DASHED_STRONG, LINE_CHAR_DASHED_THIN, LINE_CHAR_DOTTED_STRONG, LINE_CHAR_DOTTED_THIN,
    LINE_CHAR_SOLID_STRONG, LINE_CHAR_SOLID_THIN, LINE_CHAR_UNDER_STRONG, LINE_CHAR_UNDER_THIN,
};

pub(crate) const fn default_title_token(level: isize) -> SemanticToken {
    match level {
        0 => SemanticToken::Title0,
        1 => SemanticToken::Title1,
        2 => SemanticToken::Title2,
        3 => SemanticToken::Title3,
        4 => SemanticToken::Title4,
        5 => SemanticToken::Title5,
        _ => SemanticToken::Default,
    }
}

pub(crate) fn render_rule(
    reporter: &mut (impl Reporter + ?Sized),
    level: isize,
    token: Option<SemanticToken>,
    line_type: Option<&str>,
    style: Option<&str>,
) {
    if level < 0 {
        return;
    }
    let ulevel = level as usize;
    let resolved_tok = token.unwrap_or_else(|| default_title_token(level));
    let glyph = resolve_line_glyph(ulevel, line_type, style);
    let width = reporter.terminal_width(ulevel);
    let cell_style = CellStyle::from_token(resolved_tok, false);
    let row = Row::rule(
        glyph,
        width,
        cell_style,
        RowStyle {
            indent: ulevel,
            ..Default::default()
        },
    );
    let rendered = row.render(reporter.theme(), reporter.is_rich());
    reporter.write_stdout(&format!(" {rendered}"));
}

fn resolve_line_glyph(ulevel: usize, line_type: Option<&str>, style: Option<&str>) -> &'static str {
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
