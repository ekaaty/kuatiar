//! @file tests/widgets_status.rs
//! @brief Tests for Alert, Badge, List, Status, Flow, and PropertyList.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{json_engine, plain_engine, rich_engine};
use kuatiar_cli::{
    Alert, AlertType, Badge, Flow, List, PropertyList, Status, StatusType, Text, OUTPUT_SCHEMA,
};
use kuatiar_protocols::outputs::v1::{FlowNode, ListEntry, PropertyEntry};
use kuatiar_protocols::SemanticType;
use serde_json::Value;

#[test]
fn lists_and_status_routing_to_stdout_and_stderr() {
    let (mut ui, out, err) = plain_engine(50);

    let entries = [
        ListEntry {
            text: "Top bullet".to_string(),
            nested: false,
            semantic_type: None,
        },
        ListEntry {
            text: "Nested bullet".to_string(),
            nested: true,
            semantic_type: None,
        },
    ];
    ui.render(&List::unordered(&entries, 1));

    let flagged = [ListEntry {
        text: "Flagged item".to_string(),
        nested: false,
        semantic_type: None,
    }];
    ui.render(&List::unordered(&flagged, 1).with_symbol(Some("⚑")));

    let no_marker = [ListEntry {
        text: "\x1b]2;evil\x07PlainItem".to_string(),
        nested: false,
        semantic_type: None,
    }];
    ui.render(&List::unordered(&no_marker, 1).with_symbol(Some("")));

    let ordered = [
        ListEntry {
            text: "First".to_string(),
            nested: false,
            semantic_type: None,
        },
        ListEntry {
            text: "Second".to_string(),
            nested: false,
            semantic_type: None,
        },
    ];
    ui.render(&List::ordered(&ordered, 1));

    ui.render(&Status::new(StatusType::Notice, "Notice on stdout", 1));
    ui.render(&Status::new(StatusType::Info, "Info on stdout", 1));
    ui.render(&Status::new(StatusType::Hint, "Hint on stdout", 1));
    ui.render(&Status::new(StatusType::Success, "Success on stdout", 1));
    ui.render(&Status::new(StatusType::Warning, "Warning on stdout", 1));
    ui.render(&Status::new(StatusType::Error, "Error on stderr", 1));
    ui.render(&Status::new(StatusType::Critical, "Critical on stderr", 1));

    let stdout_str = out.as_string();
    let stderr_str = err.as_string();

    for expected in [
        "▫ Top bullet",
        "• Nested bullet",
        "⚑ Flagged item",
        "PlainItem",
        "1. First",
        "2. Second",
        "▪ Notice on stdout",
        "▪ Info on stdout",
        "⟡ Hint on stdout",
        "✔ Success on stdout",
        "✱ Warning on stdout",
    ] {
        assert!(
            stdout_str.contains(expected),
            "missing {expected:?} in stdout:\n{stdout_str}"
        );
    }
    assert!(!stdout_str.contains('\x1b'));
    assert!(!stdout_str.contains('\x07'));

    assert!(stderr_str.contains("✖ Error on stderr"));
    assert!(stderr_str.contains("▲ Critical on stderr"));

    // Rich mode renders distinct ANSI color sequences for notice, info, and hint
    let (mut rich_ui, rich_out, _) = rich_engine(60);
    rich_ui.render(&Status::new(StatusType::Notice, "Sample", 1));
    rich_ui.render(&Status::new(StatusType::Info, "Sample", 1));
    rich_ui.render(&Status::new(StatusType::Hint, "Sample", 1));
    let rich_sample = rich_out.as_string();
    let rich_lines: Vec<&str> = rich_sample.lines().collect();
    assert_eq!(rich_lines.len(), 3);
    assert_ne!(rich_lines[0], rich_lines[1]);
    assert_ne!(rich_lines[1], rich_lines[2]);
    assert_ne!(rich_lines[0], rich_lines[2]);
}

#[test]
fn alerts_and_badges_in_rich_plain_and_json_modes() {
    let (mut rich_ui, rich_out, _) = rich_engine(48);
    rich_ui.render(&Alert::new(
        AlertType::Warning,
        "Check disk space before upgrade.",
        false,
    ));
    rich_ui.render(&Alert::new(AlertType::Tip, "Inline tip message.", true));
    let rich_str = rich_out.as_string();
    assert!(rich_str.contains("WARNING"));
    assert!(rich_str.contains("TIP"));

    let (mut plain_ui, plain_out, plain_err) = plain_engine(60);
    plain_ui.render(&Badge::label("\x1b[31mBETA\x1b[0m", SemanticType::Info));
    plain_ui.render(&Badge::new("✔", "READY", SemanticType::Success));
    plain_ui.render(&Alert::new(AlertType::Note, "Plain alert", true));
    plain_ui.render(
        &Alert::new(AlertType::Note, "Body survives", true)
            .with_title("Line1\nLine2")
            .with_level(1),
    );
    plain_ui.render(&Text::caption("\x1b]2;spoof\x07CleanCaption", 1));
    plain_ui.render(&Alert::new(AlertType::Note, "Indented alert", true).with_level(3));
    plain_ui.render(&Alert::new(AlertType::Caution, "Direct stderr alert", true));

    let plain_str = plain_out.as_string();
    let plain_err_str = plain_err.as_string();
    assert!(plain_str.contains("[ BETA ]"));
    assert!(plain_str.contains("[ ✔ READY ]"));
    assert!(plain_str.contains("  ▎  [NOTE] Plain alert"));
    assert!(plain_str.contains("Body survives"));
    assert!(plain_str.contains("CleanCaption"));
    assert!(plain_str.contains("      ▎  [NOTE] Indented alert"));
    assert!(!plain_str.contains("Direct stderr alert"));
    assert_eq!(plain_err_str.matches("Direct stderr alert").count(), 1);
    assert!(!plain_str.contains('\x1b'));
    assert!(!plain_str.contains('\x07'));

    let (mut json_ui, json_out, _) = json_engine(60);
    json_ui.render(&Alert::new(AlertType::Caution, "Critical failure", false).with_level(2));
    let parsed: Value =
        serde_json::from_str(json_out.as_string().trim()).expect("valid JSONL alert");
    assert_eq!(parsed["schema"], OUTPUT_SCHEMA);
    assert_eq!(parsed["event"], "alert");
    assert_eq!(parsed["type"], "caution");
    assert_eq!(parsed["level"], 2);
    assert_eq!(parsed["stderr"], true);
}

#[test]
fn flow_and_property_list_rendering() {
    let (mut ui, out, _) = plain_engine(60);

    let nodes = [
        FlowNode {
            id: "1".into(),
            label: "Init".into(),
            semantic_type: SemanticType::Success,
        },
        FlowNode {
            id: "2".into(),
            label: "Verify".into(),
            semantic_type: SemanticType::Success,
        },
        FlowNode {
            id: "3".into(),
            label: "Done".into(),
            semantic_type: SemanticType::Default,
        },
    ];
    ui.render(&Flow::new(Some("Pipeline:"), &nodes));

    let props = [PropertyEntry {
        key: "Host".into(),
        value: "node01".into(),
        semantic_type: Some(SemanticType::Info),
    }];
    ui.render(&PropertyList::new(&props, 1));

    let s = out.as_string();
    assert!(s.contains("[ Init ] ➔ [ Verify ] ➔ [ Done ]"));
    assert!(s.contains("Host: node01"));
}
