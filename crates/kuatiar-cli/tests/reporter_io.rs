//! @file tests/reporter_io.rs
//! @brief Tests for `ConsoleReporter` terminal width calculation, stream writers, and `JsonDump`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{plain_reporter, rich_reporter};
use serde::Serialize;

#[test]
fn terminal_width_and_direct_stream_writers() {
    let (mut ui, out, err) = plain_reporter(80);
    assert_eq!(ui.terminal_width(0), 76);
    assert_eq!(ui.terminal_width(2), 72);

    ui.write_stdout("stdout-line");
    ui.write_stderr("stderr-line");

    assert_eq!(out.as_string(), "stdout-line\n");
    assert_eq!(err.as_string(), "stderr-line\n");
}

#[test]
fn json_dump_renders_pretty_plain_and_rich_highlighted_output() {
    #[derive(Serialize)]
    struct Snapshot<'a> {
        host: &'a str,
        cores: u8,
        active: bool,
        note: Option<&'a str>,
    }

    let snap = Snapshot {
        host: "node01",
        cores: 8,
        active: true,
        note: None,
    };

    let (mut plain_ui, plain_out, _) = plain_reporter(80);
    plain_ui.json_dump(&snap).expect("plain json_dump");
    let plain_str = plain_out.as_string();
    assert!(plain_str.contains("\"host\": \"node01\""));
    assert!(plain_str.contains("\"cores\": 8"));
    assert!(!plain_str.contains('\x1b'));

    let (mut rich_ui, rich_out, _) = rich_reporter(80);
    rich_ui.json_dump(&snap).expect("rich json_dump");
    let rich_str = rich_out.as_string();
    assert!(rich_str.contains("node01"));
    assert!(rich_str.contains('\x1b'));
}
