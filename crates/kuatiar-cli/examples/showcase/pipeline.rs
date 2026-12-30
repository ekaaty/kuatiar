//! @file examples/showcase/pipeline.rs
//! @brief Live workflow stage execution with in-place `Flow` updates and persistent stage bars.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::thread;
use std::time::Duration;

use kuatiar_cli::{Badge, Flow, List, PercentPlacement, Progress, ReportEngine, Text};
use kuatiar_protocols::outputs::v1::{FlowNode, ListEntry};
use kuatiar_protocols::SemanticType;

pub fn render(ui: &mut ReportEngine) {
    ui.render(&Text::title("Release Pipeline", 1));

    let checklist = [
        ListEntry {
            text: "Verify workspace formatting and clippy gates".into(),
            nested: false,
            semantic_type: Some(SemanticType::Success),
        },
        ListEntry {
            text: "Sync artifact bundle to staging registry".into(),
            nested: false,
            semantic_type: Some(SemanticType::Success),
        },
    ];

    ui.render(&Text::title("Pipeline Checklist", 2));
    ui.render(&List::unordered(&checklist, 3).with_symbol(Some("✔")));
    ui.render(&Text::title("Release Workflow", 2));

    let mut nodes = [
        FlowNode {
            id: "1".into(),
            label: "Lint".into(),
            semantic_type: SemanticType::Default,
        },
        FlowNode {
            id: "2".into(),
            label: "Unit Tests".into(),
            semantic_type: SemanticType::Default,
        },
        FlowNode {
            id: "3".into(),
            label: "Building".into(),
            semantic_type: SemanticType::Default,
        },
        FlowNode {
            id: "4".into(),
            label: "Release".into(),
            semantic_type: SemanticType::Default,
        },
    ];

    let stages = ["Lint", "Unit Tests", "Building", "Release"];
    let step_delay = if ui.is_rich() {
        Duration::from_millis(100)
    } else {
        Duration::ZERO
    };

    let mut rendered_lines = 0usize;

    for (idx, stage_label) in stages.iter().enumerate() {
        nodes[idx].semantic_type = SemanticType::Warning;

        for pct in [0.0, 25.0, 50.0, 75.0, 100.0] {
            if pct >= 100.0 {
                nodes[idx].semantic_type = SemanticType::Success;
            }

            if !ui.is_rich() && pct < 100.0 {
                continue;
            }

            if ui.is_rich() && rendered_lines > 0 {
                ui.write_stdout_raw(&format!("\x1b[{rendered_lines}A\r\x1b[J"));
            }

            ui.render(&Flow::new(None, &nodes).with_level(2));

            for done_label in &stages[..idx] {
                let padded = format!("{done_label:<14}");
                let line = Progress::new(100.0, 100.0, Some(&padded))
                    .with_placement(PercentPlacement::After)
                    .with_type(SemanticType::Success)
                    .with_embedded(true)
                    .format_inline(&ui.theme, ui.is_rich());
                ui.render(&Text::body(&line, 3));
            }

            let active_padded = format!("{stage_label:<14}");
            let mut bar = Progress::new(pct, 100.0, Some(&active_padded))
                .with_placement(PercentPlacement::After)
                .with_embedded(true);
            if pct >= 100.0 {
                bar = bar.with_type(SemanticType::Success);
            } else {
                bar = bar.with_color("highlight");
            }
            let active_line = bar.format_inline(&ui.theme, ui.is_rich());
            ui.render(&Text::body(&active_line, 3));

            rendered_lines = 3 + idx + 1;

            if ui.is_rich() {
                ui.flush();
                thread::sleep(step_delay);
            }
        }
    }

    ui.render(&Text::body("", 0));
    ui.render(
        &Text::rule(1, None)
            .with_color("border")
            .with_rule_styles(Some("solid"), None),
    );
    ui.render(&Text::body("", 0));

    let done_badge = Badge::new("✔", "WORKFLOW DONE", SemanticType::Success)
        .format_inline(&ui.theme, ui.is_rich());
    let status_line = format!("{} {done_badge}", ui.color("Status:", "default"));
    ui.render(&Text::body(&status_line, 2));
    ui.render(&Text::body("", 0));
}
