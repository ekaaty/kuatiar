//! @file tests/widgets_status.rs
//! @brief Tests for Alert, Badge, List, Status, Flow, and PropertyList.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{json_engine, plain_engine, rich_engine};
use kuatiar_cli::{Alert, AlertKind, Badge, Flow, List, PropertyList, Status, OUTPUT_SCHEMA};
use kuatiar_protocols::outputs::v1::{FlowNode, ListEntry, PropertyEntry, StatusKind};
use kuatiar_protocols::SemanticToken;
use serde_json::Value;

#[test]
fn lists_and_status_routing_to_stdout_and_stderr() {
    let (mut ui, out, err) = plain_engine(50);

    let entries = [
        ListEntry {
            text: "Top bullet".to_string(),
            nested: false,
            token: None,
        },
        ListEntry {
            text: "Nested bullet".to_string(),
            nested: true,
            token: None,
        },
    ];
    ui.render(&List::unordered(&entries, 1));

    let flagged = [ListEntry {
        text: "Flagged item".to_string(),
        nested: false,
        token: None,
    }];
    ui.render(&List::unordered(&flagged, 1).with_symbol(Some("⚑")));

    let ordered = [
        ListEntry {
            text: "First".to_string(),
            nested: false,
            token: None,
        },
        ListEntry {
            text: "Second".to_string(),
            nested: false,
            token: None,
        },
    ];
    ui.render(&List::ordered(&ordered, 1));

    ui.render(&Status::new(StatusKind::Info, "Info on stdout", 1));
    ui.render(&Status::new(StatusKind::Success, "Success on stdout", 1));
    ui.render(&Status::new(StatusKind::Warning, "Warning on stdout", 1));
    ui.render(&Status::new(StatusKind::Error, "Error on stderr", 1));
    ui.render(&Status::new(StatusKind::Critical, "Critical on stderr", 1));

    let stdout_str = out.as_string();
    let stderr_str = err.as_string();

    for expected in [
        "▫ Top bullet",
        "• Nested bullet",
        "⚑ Flagged item",
        "1. First",
        "2. Second",
        "▪ Info on stdout",
        "✔ Success on stdout",
        "✱ Warning on stdout",
    ] {
        assert!(
            stdout_str.contains(expected),
            "missing {expected:?} in stdout:\n{stdout_str}"
        );
    }

    assert!(stderr_str.contains("✖ Error on stderr"));
    assert!(stderr_str.contains("▲ Critical on stderr"));
}

#[test]
fn alerts_and_badges_in_rich_plain_and_json_modes() {
    let (mut rich_ui, rich_out, _) = rich_engine(48);
    rich_ui.render(&Alert::new(
        AlertKind::Warning,
        "Check disk space before upgrade.",
        false,
    ));
    rich_ui.render(&Alert::new(AlertKind::Tip, "Inline tip message.", true));
    let rich_str = rich_out.as_string();
    assert!(rich_str.contains("WARNING"));
    assert!(rich_str.contains("TIP"));

    let (mut plain_ui, plain_out, _) = plain_engine(60);
    plain_ui.render(&Badge::label("BETA", SemanticToken::Info));
    plain_ui.render(&Badge::new("✔", "READY", SemanticToken::Success));
    plain_ui.render(&Alert::new(AlertKind::Note, "Plain alert", true));
    let plain_str = plain_out.as_string();
    assert!(plain_str.contains("[ BETA ]"));
    assert!(plain_str.contains("[ ✔ READY ]"));
    assert!(plain_str.contains("[NOTE] Plain alert"));
    assert!(!plain_str.contains('\x1b'));

    let (mut json_ui, json_out, _) = json_engine(60);
    json_ui.render(&Alert::new(AlertKind::Caution, "Critical failure", false));
    let parsed: Value =
        serde_json::from_str(json_out.as_string().trim()).expect("valid JSONL alert");
    assert_eq!(parsed["schema"], OUTPUT_SCHEMA);
    assert_eq!(parsed["event"], "alert");
    assert_eq!(parsed["kind"], "caution");
    assert_eq!(parsed["stderr"], true);
}

#[test]
fn flow_and_property_list_rendering() {
    let (mut ui, out, _) = plain_engine(60);

    let nodes = [
        FlowNode {
            id: "1".into(),
            label: "Init".into(),
            token: SemanticToken::Success,
        },
        FlowNode {
            id: "2".into(),
            label: "Verify".into(),
            token: SemanticToken::Success,
        },
        FlowNode {
            id: "3".into(),
            label: "Done".into(),
            token: SemanticToken::Highlight,
        },
    ];
    ui.render(&Flow::new(Some("Pipeline:"), &nodes));

    let props = [PropertyEntry {
        key: "Host".into(),
        value: "node01".into(),
        token: Some(SemanticToken::Info),
    }];
    ui.render(&PropertyList::new(&props, 1));

    let s = out.as_string();
    assert!(s.contains("[ Init ] ➔ [ Verify ] ➔ [ Done ]"));
    assert!(s.contains("Host: node01"));
}
