//! @file flux.rs
//! @brief Horizontal forward workflow `Flux` widget composing contrasting `Pill` items.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use serde_json::json;

use crate::reporter::{Reporter, Widget};
use crate::symbols::FLUX_ARROW;
use crate::widgets::listitem::{ListItem, ListMarker};
use crate::widgets::pill::Pill;

#[derive(Debug, Clone)]
pub struct Flux<'a, S: AsRef<str>> {
    pub steps: &'a [S],
    pub label: &'a str,
}

impl<'a, S: AsRef<str>> Flux<'a, S> {
    #[must_use]
    pub fn new(steps: &'a [S], label: &'a str) -> Self {
        Self { steps, label }
    }
}

impl<S: AsRef<str>> Widget for Flux<'_, S> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        let step_list: Vec<&str> = self.steps.iter().map(AsRef::as_ref).collect();
        if reporter.is_json() {
            reporter.emit_event(
                "flux",
                json!({
                    "label": self.label,
                    "steps": step_list,
                }),
            );
            return;
        }

        let is_rich = reporter.is_rich();
        let pills: Vec<String> = step_list
            .iter()
            .map(|step| Pill::new(step, None, "title_0").format_inline(reporter.theme(), is_rich))
            .collect();

        let arrow = format!(" {} ", reporter.color(FLUX_ARROW, "success"));

        if !self.label.trim().is_empty() {
            ListItem::new(self.label.trim(), 1, ListMarker::Status("info")).render(reporter);
        }

        let leading_newline = if is_rich { "\n" } else { "" };
        reporter.write_stdout(&format!("{leading_newline}    {}\n", pills.join(&arrow)));
    }
}
