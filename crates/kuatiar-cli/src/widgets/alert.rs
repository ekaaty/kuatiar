//! @file widgets/alert.rs
//! @brief GitHub-Flavored Markdown semantic callout `Alert` aligned 1:1 with `AlertDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::AlertDTO;
pub use kuatiar_protocols::outputs::v1::AlertType;

use crate::engine::{Reporter, Widget};
use crate::primitives::{
    Box, BoxSource, BoxStyle, CellStyle, Row, RowSource, RowStyle, Span, SpanRole,
};
use crate::terminal::{sanitize_plain_inline, wrap_visible};

#[derive(Debug, Clone)]
pub struct Alert<'a> {
    pub kind: AlertType,
    pub title: Option<&'a str>,
    pub text: &'a str,
    pub compact: bool,
    pub stderr: bool,
    pub level: usize,
}

impl<'a> Alert<'a> {
    #[must_use]
    pub fn new(kind: AlertType, text: &'a str, compact: bool) -> Self {
        Self {
            kind,
            title: None,
            text,
            compact,
            stderr: kind.defaults_to_stderr(),
            level: 1,
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a AlertDTO) -> Self {
        Self::from_parts(
            dto.kind,
            dto.title.as_deref(),
            &dto.text,
            dto.compact,
            dto.level,
            dto.stderr,
        )
    }

    #[must_use]
    pub fn from_parts(
        kind: AlertType,
        title: Option<&'a str>,
        text: &'a str,
        compact: bool,
        level: usize,
        stderr: bool,
    ) -> Self {
        Self {
            kind,
            title,
            text,
            compact,
            stderr,
            level,
        }
    }

    #[must_use]
    pub const fn with_title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    #[must_use]
    pub const fn with_level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }

    #[must_use]
    pub fn to_dto(&self) -> AlertDTO {
        let mut dto = AlertDTO::new(
            self.kind,
            self.title.map(ToString::to_string),
            self.text,
            self.compact,
        )
        .with_level(self.level);
        dto.stderr = self.stderr;
        dto
    }
}

impl Widget for Alert<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }

        let sem_type = self.kind.semantic_type();
        let fallback_width = reporter.terminal_width(self.level);
        let style = BoxStyle::callout(sem_type, 0.16, self.level);
        let theme = reporter.theme();

        let sanitized_title = self
            .title
            .map(sanitize_plain_inline)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let title_str = sanitized_title
            .as_deref()
            .unwrap_or_else(|| self.kind.label());

        let header_label = if reporter.is_rich() {
            format!("{} {title_str}", theme.symbols.alert(self.kind))
        } else {
            format!("[{title_str}]")
        };
        let header_span = Span::bold_type(header_label, sem_type);

        let inner_w = style.inner_width(fallback_width);
        let mut rows = Vec::with_capacity(style.pad_top + style.pad_bottom + 4);
        rows.extend(std::iter::repeat_n(Row::default(), style.pad_top));

        let prefix = format!("{} ", header_span.text);
        let use_compact = self.compact && crate::terminal::visible_width(&prefix) < inner_w;

        if use_compact {
            let combined = format!("{prefix}{}", self.text);
            for (idx, raw) in wrap_visible(&combined, inner_w).into_iter().enumerate() {
                if idx == 0 {
                    if let Some(body_rest) = raw.strip_prefix(&prefix) {
                        let spans = [
                            header_span.clone(),
                            Span::new(format!(" {body_rest}"), SpanRole::Plain),
                        ];
                        rows.push(Row::new(
                            RowSource::Spans(&spans, theme),
                            RowStyle::default(),
                        ));
                    } else {
                        rows.push(Row::new(
                            RowSource::Text(&raw, CellStyle::default()),
                            RowStyle::default(),
                        ));
                    }
                } else {
                    rows.push(Row::new(
                        RowSource::Text(&raw, CellStyle::default()),
                        RowStyle::default(),
                    ));
                }
            }
        } else {
            rows.push(Row::new(
                RowSource::Spans(&[header_span], theme),
                RowStyle::default(),
            ));
            rows.push(Row::default());
            for raw in wrap_visible(self.text, inner_w) {
                rows.push(Row::new(
                    RowSource::Text(&raw, CellStyle::default()),
                    RowStyle::default(),
                ));
            }
        }

        rows.extend(std::iter::repeat_n(Row::default(), style.pad_bottom));

        let lines = Box::new(BoxSource::Rows(rows), style).render(
            reporter.theme(),
            reporter.is_rich(),
            fallback_width,
        );
        for line in lines {
            if self.stderr {
                reporter.write_stderr(&line);
            } else {
                reporter.write_stdout(&line);
            }
        }
    }
}
