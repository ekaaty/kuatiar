//! @file widgets/property_list.rs
//! @brief Key-value `PropertyList` widget aligned 1:1 with `PropertyListDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{PropertyEntry, PropertyListDTO};
use kuatiar_protocols::SemanticType;

use crate::engine::{Reporter, Widget};
use crate::primitives::{Row, RowSource, RowStyle, Span, SpanRole, TextAlign};

#[derive(Debug, Clone)]
pub struct PropertyList<'a> {
    pub entries: &'a [PropertyEntry],
    pub level: usize,
}

impl<'a> PropertyList<'a> {
    #[must_use]
    pub fn new(entries: &'a [PropertyEntry], level: usize) -> Self {
        Self { entries, level }
    }

    #[must_use]
    pub fn from_dto(dto: &'a PropertyListDTO) -> Self {
        Self::new(&dto.entries, dto.level)
    }

    #[must_use]
    pub fn to_dto(&self) -> PropertyListDTO {
        PropertyListDTO::new(self.entries.to_vec(), self.level)
    }
}

impl Widget for PropertyList<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }

        let is_rich = reporter.is_rich();

        for entry in self.entries {
            let key_span = Span::bold_type(format!("{}: ", entry.key), SemanticType::Warning);
            if is_rich && entry.value.contains('\x1b') {
                let key_rendered = Row::new(
                    RowSource::Spans(&[key_span], reporter.theme()),
                    RowStyle::new(self.level, TextAlign::Left, None, Default::default()),
                )
                .render(reporter.theme(), true);
                let safe_val = crate::terminal::sanitize_sgr_only(&entry.value);
                reporter.write_stdout(&format!("{key_rendered}{safe_val}"));
                continue;
            }
            let val_span = match entry.semantic_type {
                Some(sem) => Span::from_type(&entry.value, sem),
                None => Span::new(&entry.value, SpanRole::Plain),
            };
            let line = Row::new(
                RowSource::Spans(&[key_span, val_span], reporter.theme()),
                RowStyle::new(self.level, TextAlign::Left, None, Default::default()),
            )
            .render(reporter.theme(), is_rich);
            reporter.write_stdout(&line);
        }
    }
}
