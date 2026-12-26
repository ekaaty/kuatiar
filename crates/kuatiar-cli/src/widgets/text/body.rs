//! @file widgets/text/body.rs
//! @brief Body copy and boxed multi-sentence paragraph renderer (`TextRole::Body`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::SemanticToken;

use crate::engine::Reporter;
use crate::primitives::{Box, BoxSource};
use crate::widgets::text::facade::Text;

pub(super) fn render_body(reporter: &mut (impl Reporter + ?Sized), widget: &Text<'_>) {
    if let Some(box_style) = &widget.boxed {
        let fallback_width = reporter.terminal_width(box_style.row.indent);
        Box::new(
            BoxSource::WrappedText(widget.text, fallback_width),
            box_style.clone(),
        )
        .render_to(reporter, fallback_width);
        return;
    }

    let indent = widget.level.max(0) as usize;
    let tok = widget.token.unwrap_or(SemanticToken::Default).as_str();
    let body = if widget.uppercase {
        widget.text.to_uppercase()
    } else {
        widget.text.to_string()
    };
    let formatted = reporter.format_message(&body, indent, tok);
    reporter.write_stdout(&formatted);
}
