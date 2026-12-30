//! @file widgets/text/rule.rs
//! @brief Horizontal rule rendering helpers for `Text` (`TextRole::Rule`) and `Table`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::SemanticType;

use crate::engine::Reporter;
use crate::primitives::{CellStyle, Row, RowStyle};
use crate::theme::symbols::{
    LINE_CHAR_DASHED_STRONG, LINE_CHAR_DASHED_THIN, LINE_CHAR_DOTTED_STRONG, LINE_CHAR_DOTTED_THIN,
    LINE_CHAR_SOLID_STRONG, LINE_CHAR_SOLID_THIN, LINE_CHAR_UNDER_STRONG, LINE_CHAR_UNDER_THIN,
};

pub(crate) const fn default_title_color(level: isize) -> &'static str {
    match level {
        0 => "title_0",
        1 => "title_1",
        2 => "title_2",
        3 => "title_3",
        4 => "title_4",
        5 => "title_5",
        _ => "default",
    }
}

pub(crate) fn render_rule(
    reporter: &mut (impl Reporter + ?Sized),
    level: isize,
    semantic_type: Option<SemanticType>,
    color: Option<&str>,
    style: Option<&str>,
    weight: Option<&str>,
) {
    if level < 0 {
        return;
    }
    let ulevel = level as usize;
    let resolved_color = color
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| semantic_type.map(SemanticType::as_str))
        .unwrap_or_else(|| default_title_color(level));
    let glyph = resolve_line_glyph(ulevel, style, weight);
    let width = reporter.terminal_width(ulevel);
    let cell_style = CellStyle::new(resolved_color, false);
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

fn resolve_line_glyph(ulevel: usize, style: Option<&str>, weight: Option<&str>) -> &'static str {
    let resolved_style = style
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| match ulevel {
            0 => "under".to_string(),
            1 => "solid".to_string(),
            2 => "dashed".to_string(),
            _ => "dotted".to_string(),
        });

    let resolved_weight = weight
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if ulevel == 0 || ulevel == 1 {
                "strong".to_string()
            } else {
                "thin".to_string()
            }
        });

    match (resolved_style.as_str(), resolved_weight.as_str()) {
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
