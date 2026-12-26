//! @file widgets/text/caption.rs
//! @brief Secondary micro-context renderer for captions, hints, and metadata (`TextRole::Caption`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::SemanticToken;

use crate::engine::Reporter;
use crate::widgets::text::facade::Text;

pub(super) fn render_caption(reporter: &mut (impl Reporter + ?Sized), widget: &Text<'_>) {
    let indent = widget.level.max(0) as usize;
    let tok = widget.token.unwrap_or(SemanticToken::Muted).as_str();
    let body = if widget.uppercase {
        widget.text.to_uppercase()
    } else {
        widget.text.to_string()
    };
    let formatted = reporter.format_message(&body, indent, tok);
    reporter.write_stdout(&formatted);
}
