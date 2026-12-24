//! @file tests/widgets_alerts_and_pills.rs
//! @brief Tests for `Alert`, `AlertKind`, `Pill`, `List`, and `ListItem` status routing.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{json_reporter, plain_reporter, rich_reporter};
use kuatiar_cli::{Alert, AlertKind, List, ListKind, OUTPUT_SCHEMA};
use serde_json::Value;

#[test]
fn lists_and_status_routing_to_stdout_and_stderr() {
    let (mut ui, out, err) = plain_reporter(50);

    ui.item("Top bullet", 1, false, None);
    ui.item("Nested bullet", 1, true, None);
    ui.item("Flagged item", 1, false, Some("⚑"));
    ui.render(&List::new(&["First", "Second"], ListKind::Ordered, 1, None));

    ui.status("info", "Info on stdout", 1);
    ui.status("success", "Success on stdout", 1);
    ui.status("warning", "Warning on stdout", 1);
    ui.status("error", "Error on stderr", 1);
    ui.status("critical", "Critical on stderr", 1);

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
fn alerts_and_pills_in_rich_plain_and_json_modes() {
    let (mut rich_ui, rich_out, _) = rich_reporter(48);
    rich_ui.alert(
        AlertKind::Warning,
        "Check disk space before upgrade.",
        false,
    );
    rich_ui.alert(AlertKind::Tip, "Inline tip message.", true);
    let rich_str = rich_out.as_string();
    assert!(rich_str.contains("WARNING"));
    assert!(rich_str.contains("TIP"));

    let (mut plain_ui, plain_out, _) = plain_reporter(60);
    plain_ui.label("BETA", "info");
    plain_ui.badge("✔", "READY", "success");
    plain_ui.render(&Alert::new(AlertKind::Note, "Plain alert", true));
    let plain_str = plain_out.as_string();
    assert!(plain_str.contains("[ BETA ]"));
    assert!(plain_str.contains("[ ✔ READY ]"));
    assert!(plain_str.contains("[NOTE] Plain alert"));
    assert!(!plain_str.contains('\x1b'));

    let (mut json_ui, json_out, _) = json_reporter(60);
    json_ui.alert(AlertKind::Caution, "Critical failure", false);
    let parsed: Value =
        serde_json::from_str(json_out.as_string().trim()).expect("valid JSONL alert");
    assert_eq!(parsed["schema"], OUTPUT_SCHEMA);
    assert_eq!(parsed["event"], "alert");
    assert_eq!(parsed["kind"], "caution");
    assert_eq!(parsed["stderr"], true);
}
