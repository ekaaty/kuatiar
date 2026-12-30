//! @file widgets/text/heading.rs
//! @brief Hierarchical section heading renderer (`TextRole::Title` and `TextRole::Subtitle`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::TextRole;

use crate::engine::Reporter;
use crate::widgets::text::facade::Text;
use crate::widgets::text::rule::{default_title_color, render_rule};

pub(super) fn render_heading(reporter: &mut (impl Reporter + ?Sized), widget: &Text<'_>) {
    let resolved_color = widget.resolved_color_key(default_title_color(widget.level));
    let indicator = reporter
        .theme()
        .symbols
        .title_indicator(widget.level)
        .to_string();

    if let Some(up) = widget.rule_before {
        render_rule(
            reporter,
            widget.level,
            widget.semantic_type,
            Some(resolved_color),
            None,
            Some(up),
        );
    }

    let display_level = if widget.level < 0 {
        1
    } else {
        widget.level as usize
    };
    let heading_text = if widget.uppercase {
        widget.text.to_uppercase()
    } else {
        widget.text.to_string()
    };
    let header = reporter.format_message(
        &format!("{indicator} {heading_text}"),
        display_level,
        resolved_color,
    );
    reporter.write_stdout(&format!("\n {header}"));

    if widget.role == TextRole::Title {
        render_rule(
            reporter,
            widget.level,
            widget.semantic_type,
            Some(resolved_color),
            None,
            widget.rule_after,
        );
    }
}
