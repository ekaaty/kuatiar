//! @file engine/traits.rs
//! @brief Generic `Reporter` and `Widget` contracts.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{OutputDTO, OutputEnvelope};

use crate::primitives::{CellStyle, Row, RowSource, RowStyle};
use crate::terminal::sanitize_plain;
use crate::theme::Theme;

pub trait Widget {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized));
}

pub trait Reporter {
    fn theme(&self) -> &Theme;
    fn is_rich(&self) -> bool;
    fn is_json(&self) -> bool;
    fn terminal_width(&self, level: usize) -> usize;
    fn write_stdout(&mut self, text: &str);
    fn write_stdout_raw(&mut self, text: &str);
    fn write_stderr(&mut self, text: &str);
    fn write_stderr_raw(&mut self, text: &str);
    fn flush(&mut self) {}

    fn render<W: Widget + ?Sized>(&mut self, widget: &W) {
        widget.render(self);
    }

    fn color(&self, text: &str, token: &str) -> String {
        Row::new(
            RowSource::Text(text, CellStyle::new(token, false)),
            RowStyle::default(),
        )
        .render(self.theme(), self.is_rich())
    }

    fn bold(&self, text: &str, token: &str) -> String {
        let mut style = CellStyle::new(token, false);
        style.bold = true;
        Row::new(RowSource::Text(text, style), RowStyle::default())
            .render(self.theme(), self.is_rich())
    }

    fn format_message(&self, msg: &str, level: usize, color_token: &str) -> String {
        let cleaned = color_token.trim();
        let row_style = RowStyle {
            indent: level,
            ..Default::default()
        };
        if !self.is_rich() || cleaned.is_empty() || cleaned.eq_ignore_ascii_case("none") {
            let indent = "  ".repeat(level);
            let safe_msg = sanitize_plain(msg);
            return safe_msg
                .split('\n')
                .enumerate()
                .map(|(i, line)| {
                    if i == 0 {
                        format!("{indent}{line}")
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
        }

        let cell_style = CellStyle::new(cleaned, false);
        let styled_lines: Vec<String> = msg
            .split('\n')
            .enumerate()
            .map(|(i, line)| {
                let st = if i == 0 {
                    row_style.clone()
                } else {
                    RowStyle::default()
                };
                Row::new(RowSource::Text(line, cell_style.clone()), st).render(self.theme(), true)
            })
            .collect();

        styled_lines.join("\n")
    }

    /// Serializes a versioned `kuatiar.outputs.v1` `OutputEnvelope` as a single JSONL line.
    fn emit_envelope(&mut self, envelope: &OutputEnvelope) {
        if let Ok(serialized) = serde_json::to_string(envelope) {
            self.write_stdout(&serialized);
        }
    }

    /// Wraps an `OutputDTO` in a default `OutputEnvelope` and emits it as JSONL.
    fn emit_output(&mut self, payload: impl Into<OutputDTO>) {
        self.emit_envelope(&OutputEnvelope::new(payload));
    }
}
