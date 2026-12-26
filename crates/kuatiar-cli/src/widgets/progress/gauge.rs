//! @file widgets/progress/gauge.rs
//! @brief Parameterized thin gauge renderer shared by progress bars and capacity meters.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::SemanticToken;

use crate::primitives::{CellStyle, Row};
use crate::theme::symbols::{LINE_CHAR_SOLID_STRONG, LINE_CHAR_SOLID_THIN};
use crate::theme::Theme;

pub(super) fn render_gauge(
    theme: &Theme,
    use_rich: bool,
    width: usize,
    ratio: f64,
    token: SemanticToken,
) -> String {
    let (fill_glyph, empty_glyph) = if use_rich {
        (LINE_CHAR_SOLID_STRONG, LINE_CHAR_SOLID_THIN)
    } else {
        ("━", "─")
    };
    Row::gauge(
        ratio,
        width,
        fill_glyph,
        empty_glyph,
        false,
        CellStyle::from_token(token, false),
        CellStyle::from_token(SemanticToken::Border, false),
    )
    .render(theme, use_rich)
}
