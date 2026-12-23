//! @file widgets/listitem.rs
//! @brief Semantic `ListItem` widget supporting bullets, ordered indices, and status routing.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{ListDTO, ListEntry, StatusDTO, StatusKind};

use crate::primitives::{Line, LineSource, LineStyle, Span, SpanRole};
use crate::reporter::{Reporter, Widget};
use crate::symbols::{
    bullet_for_level, MISC_NONE, STATUS_CRITICAL, STATUS_DEBUG, STATUS_ERROR, STATUS_GENERIC,
    STATUS_HINT, STATUS_SUCCESS, STATUS_WARNING,
};

#[derive(Debug, Clone)]
pub enum ListMarker<'a> {
    Bullet {
        nested: bool,
        custom: Option<&'a str>,
    },
    Ordered(usize),
    Status(&'a str),
}

#[derive(Debug, Clone)]
pub struct ListItem<'a> {
    pub level: usize,
    pub marker: String,
    pub message: &'a str,
    pub token: &'a str,
    pub to_stderr: bool,
    pub kind: ListMarker<'a>,
}

impl<'a> ListItem<'a> {
    #[must_use]
    pub fn new(message: &'a str, level: usize, kind: ListMarker<'a>) -> Self {
        match kind {
            ListMarker::Bullet { nested, custom } => {
                let target_level = if nested { level + 1 } else { level };
                let marker = custom
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| bullet_for_level(target_level))
                .to_string();
                Self {
                    level: target_level,
                    marker,
                    message,
                    token: "gray",
                    to_stderr: false,
                    kind,
                }
            }
            ListMarker::Ordered(index) => Self {
                level,
                marker: format!("{index}."),
                message,
                token: "gray",
                to_stderr: false,
                kind,
            },
            ListMarker::Status(status_kind) => {
                let spec = resolve_status_spec(status_kind);
                Self {
                    level,
                    marker: spec.symbol.to_string(),
                    message,
                    token: spec.token,
                    to_stderr: spec.is_error,
                    kind,
                }
            }
        }
    }
}

impl Widget for ListItem<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            match self.kind {
                ListMarker::Status(kind) => {
                    let mut dto =
                    StatusDTO::new(parse_status_kind(kind), self.message, self.level);
                    dto.stderr = self.to_stderr;
                    reporter.emit_output(dto);
                }
                ListMarker::Bullet { nested, .. } => {
                    let base_level = if nested {
                        self.level.saturating_sub(1)
                    } else {
                        self.level
                    };
                    let mut dto = ListDTO::unordered(
                        vec![ListEntry {
                            text: self.message.to_string(),
                                                     nested,
                                                     token: None,
                        }],
                        base_level,
                    );
                    dto.symbol = Some(self.marker.clone());
                    reporter.emit_output(dto);
                }
                ListMarker::Ordered(_) => {
                    reporter.emit_output(ListDTO::ordered(
                        vec![ListEntry {
                            text: self.message.to_string(),
                                                          nested: false,
                                                          token: None,
                        }],
                        self.level,
                    ));
                }
            }
            return;
        }

        if self.marker == MISC_NONE {
            let formatted = format!("{} {}", "  ".repeat(self.level), self.message);
            if self.to_stderr {
                reporter.write_stderr(&formatted);
            } else {
                reporter.write_stdout(&formatted);
            }
            return;
        }

        let mut marker_span = Span::new(&self.marker, SpanRole::Token(self.token.to_string()));
        marker_span.style.cell.bold = true;
        let msg_span = Span::new(
            format!(" {}", self.message),
                SpanRole::Token(self.token.to_string()),
        );

        let rendered = Line::new(
            LineSource::Spans(&[marker_span, msg_span], reporter.theme()),
                                 LineStyle {
                                     indent: self.level,
                                     ..Default::default()
                                 },
        )
        .render(reporter.theme(), reporter.is_rich());

        if self.to_stderr {
            reporter.write_stderr(&rendered);
        } else {
            reporter.write_stdout(&rendered);
        }
    }
}

fn parse_status_kind(raw: &str) -> StatusKind {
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

#[derive(Debug, Clone, Copy)]
struct StatusSpec {
    symbol: &'static str,
    token: &'static str,
    is_error: bool,
}

fn resolve_status_spec(kind: &str) -> StatusSpec {
    match kind.trim().to_ascii_lowercase().as_str() {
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
