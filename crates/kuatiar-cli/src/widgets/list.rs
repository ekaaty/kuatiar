//! @file widgets/list.rs
//! @brief Ordered and unordered `List` widget aligned 1:1 with `ListDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{ListDTO, ListEntry};

use crate::engine::{Reporter, Widget};
use crate::primitives::{Row, RowSource, RowStyle, Span, SpanRole};
use crate::terminal::sanitize_plain_inline;
use crate::theme::symbols::MISC_NONE;

#[derive(Debug, Clone)]
pub struct List<'a> {
    pub ordered: bool,
    pub items: &'a [ListEntry],
    pub level: usize,
    pub symbol: Option<&'a str>,
}

impl<'a> List<'a> {
    #[must_use]
    pub fn unordered(items: &'a [ListEntry], level: usize) -> Self {
        Self {
            ordered: false,
            items,
            level,
            symbol: None,
        }
    }

    #[must_use]
    pub fn ordered(items: &'a [ListEntry], level: usize) -> Self {
        Self {
            ordered: true,
            items,
            level,
            symbol: None,
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a ListDTO) -> Self {
        Self::from_parts(dto.ordered, &dto.items, dto.level, dto.symbol.as_deref())
    }

    #[must_use]
    pub fn from_parts(
        ordered: bool,
        items: &'a [ListEntry],
        level: usize,
        symbol: Option<&'a str>,
    ) -> Self {
        Self {
            ordered,
            items,
            level,
            symbol,
        }
    }

    #[must_use]
    pub const fn with_symbol(mut self, symbol: Option<&'a str>) -> Self {
        self.symbol = symbol;
        self
    }

    #[must_use]
    pub fn to_dto(&self) -> ListDTO {
        let mut dto = if self.ordered {
            ListDTO::ordered(self.items.to_vec(), self.level)
        } else {
            ListDTO::unordered(self.items.to_vec(), self.level)
        };
        dto.symbol = self.symbol.map(ToString::to_string);
        dto
    }
}

impl Widget for List<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }

        let is_rich = reporter.is_rich();

        for (idx, entry) in self.items.iter().enumerate() {
            let target_level = if !self.ordered && entry.nested {
                self.level + 1
            } else {
                self.level
            };

            let marker = if self.ordered {
                format!("{}.", idx + 1)
            } else {
                self.symbol
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| reporter.theme().symbols.bullet(target_level))
                    .to_string()
            };

            if marker == MISC_NONE {
                let safe_text = sanitize_plain_inline(&entry.text);
                reporter.write_stdout(&format!("{} {safe_text}", "  ".repeat(target_level)));
                continue;
            }

            let tok = entry.semantic_type.map_or("gray", |t| t.as_str());
            let mut marker_span = Span::new(&marker, SpanRole::Token(tok.to_string()));
            marker_span.style.cell.bold = true;
            let msg_span = Span::new(format!(" {}", entry.text), SpanRole::Token(tok.to_string()));

            let rendered = Row::new(
                RowSource::Spans(&[marker_span, msg_span], reporter.theme()),
                RowStyle {
                    indent: target_level,
                    ..Default::default()
                },
            )
            .render(reporter.theme(), is_rich);

            reporter.write_stdout(&rendered);
        }
    }
}
