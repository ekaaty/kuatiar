//! @file list.rs
//! @brief Container `List` widget composing `ListItem` elements.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use crate::reporter::{Reporter, Widget};
use crate::widgets::listitem::{ListItem, ListMarker};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListKind {
    #[default]
    Unordered,
    Ordered,
}

#[derive(Debug, Clone)]
pub struct List<'a> {
    pub items: &'a [&'a str],
    pub kind: ListKind,
    pub level: usize,
    pub custom_symbol: Option<&'a str>,
}

impl<'a> List<'a> {
    #[must_use]
    pub fn new(
        items: &'a [&'a str],
        kind: ListKind,
        level: usize,
        custom_symbol: Option<&'a str>,
    ) -> Self {
        Self {
            items,
            kind,
            level,
            custom_symbol,
        }
    }
}

impl Widget for List<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        for (idx, text) in self.items.iter().enumerate() {
            let marker = match self.kind {
                ListKind::Unordered => ListMarker::Bullet {
                    nested: false,
                    custom: self.custom_symbol,
                },
                ListKind::Ordered => ListMarker::Ordered(idx + 1),
            };
            ListItem::new(text, self.level, marker).render(reporter);
        }
    }
}
