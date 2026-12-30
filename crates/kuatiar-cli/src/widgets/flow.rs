//! @file widgets/flow.rs
//! @brief Horizontal workflow `Flow` widget aligned 1:1 with `FlowDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{FlowDTO, FlowNode, StatusType};
use kuatiar_protocols::SemanticType;

use crate::engine::{Reporter, Widget};
use crate::widgets::badge::Badge;
use crate::widgets::status::Status;

#[derive(Debug, Clone)]
pub struct Flow<'a> {
    pub label: Option<&'a str>,
    pub nodes: &'a [FlowNode],
    pub level: usize,
}

impl<'a> Flow<'a> {
    #[must_use]
    pub fn new(label: Option<&'a str>, nodes: &'a [FlowNode]) -> Self {
        Self {
            label,
            nodes,
            level: 1,
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a FlowDTO) -> Self {
        Self::from_parts(dto.label.as_deref(), &dto.nodes)
    }

    #[must_use]
    pub fn from_parts(label: Option<&'a str>, nodes: &'a [FlowNode]) -> Self {
        Self {
            label,
            nodes,
            level: 1,
        }
    }

    #[must_use]
    pub const fn with_level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }

    #[must_use]
    pub fn to_dto(&self) -> FlowDTO {
        FlowDTO::pipeline(
            self.label
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string),
            self.nodes.to_vec(),
        )
    }
}

impl Widget for Flow<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }
        if self.nodes.is_empty() {
            return;
        }

        let is_rich = reporter.is_rich();
        let theme = reporter.theme();
        let pills: Vec<String> = self
            .nodes
            .iter()
            .map(|node| {
                let mut badge = Badge::label(&node.label, node.semantic_type);
                if node.semantic_type == SemanticType::Default {
                    badge = badge.with_color("title_0");
                }
                badge.format_inline(theme, is_rich)
            })
            .collect();

        let arrow = format!(
            " {} ",
            reporter.color(theme.symbols.flux_arrow(), "success")
        );

        if let Some(lbl) = self.label.map(str::trim).filter(|s| !s.is_empty()) {
            Status::new(StatusType::Info, lbl, self.level).render(reporter);
        }

        let indent = "  ".repeat(self.level + 1);
        let leading_newline = if is_rich { "\n" } else { "" };
        reporter.write_stdout(&format!(
            "{leading_newline}{indent}{}\n",
            pills.join(&arrow)
        ));
    }
}
