//! @file widgets/status.rs
//! @brief Inline operational `Status` widget aligned 1:1 with `StatusDTO` and stream routing.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{StatusDTO, StatusKind};

use crate::engine::{Reporter, Widget};
use crate::primitives::{Row, RowSource, RowStyle, Span};

#[derive(Debug, Clone)]
pub struct Status<'a> {
    pub kind: StatusKind,
    pub message: &'a str,
    pub level: usize,
    pub stderr: bool,
}

impl<'a> Status<'a> {
    #[must_use]
    pub fn new(kind: StatusKind, message: &'a str, level: usize) -> Self {
        Self {
            kind,
            message,
            level,
            stderr: kind.defaults_to_stderr(),
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a StatusDTO) -> Self {
        Self::from_parts(dto.kind, &dto.message, dto.level, dto.stderr)
    }

    #[must_use]
    pub fn from_parts(kind: StatusKind, message: &'a str, level: usize, stderr: bool) -> Self {
        Self {
            kind,
            message,
            level,
            stderr,
        }
    }

    #[must_use]
    pub fn parse_kind(raw: &str) -> StatusKind {
        match raw.trim().to_ascii_lowercase().as_str() {
            "notice" | "noti" => StatusKind::Notice,
            "hint" => StatusKind::Hint,
            "completed" | "done" | "success" | "succ" => StatusKind::Success,
            "warning" | "warn" => StatusKind::Warning,
            "error" => StatusKind::Error,
            "critical" | "crit" => StatusKind::Critical,
            "debug" | "dbg" => StatusKind::Debug,
            _ => StatusKind::Info,
        }
    }

    #[must_use]
    pub fn to_dto(&self) -> StatusDTO {
        let mut dto = StatusDTO::new(self.kind, self.message, self.level);
        dto.stderr = self.stderr;
        dto
    }
}

impl Widget for Status<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }

        let token = self.kind.token();
        let glyph = reporter.theme().symbols.status(self.kind);
        let marker_span = Span::bold_token(glyph, token);
        let msg_span = Span::from_token(format!(" {}", self.message), token);

        let rendered = Row::new(
            RowSource::Spans(&[marker_span, msg_span], reporter.theme()),
            RowStyle {
                indent: self.level,
                ..Default::default()
            },
        )
        .render(reporter.theme(), reporter.is_rich());

        if self.stderr {
            reporter.write_stderr(&rendered);
        } else {
            reporter.write_stdout(&rendered);
        }
    }
}
