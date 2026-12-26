//! @file tests/engine_io.rs
//! @brief Tests for ReportEngine terminal width calculation, raw/line stream writers, and RawData.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{plain_engine, rich_engine};
use kuatiar_cli::{OutputMode, RawData};
use serde::Serialize;

#[test]
fn terminal_width_and_direct_stream_writers() {
    let (mut engine, out, err) = plain_engine(80);
    assert_eq!(engine.terminal_width(0), 76);
    assert_eq!(engine.terminal_width(2), 72);

    engine.write_stdout_raw("raw-");
    engine.write_stdout("stdout-line");
    engine.write_stderr_raw("err-");
    engine.write_stderr("stderr-line");
    engine.flush();

    assert_eq!(
        kuatiar_cli::PagerMode::parse("auto"),
        kuatiar_cli::PagerMode::Auto
    );
    assert_eq!(
        kuatiar_cli::PagerMode::parse("always"),
        kuatiar_cli::PagerMode::Always
    );
    assert_eq!(
        kuatiar_cli::PagerMode::parse("never"),
        kuatiar_cli::PagerMode::Never
    );
    assert_eq!(out.as_string(), "raw-stdout-line\n");
    assert_eq!(err.as_string(), "err-stderr-line\n");
}

#[test]
fn raw_data_renders_pretty_plain_and_rich_highlighted_output() {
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

    let (mut plain_ui, plain_out, _) = plain_engine(80);
    RawData::new(&snap)
        .try_render(&mut plain_ui)
        .expect("plain raw_data");
    let plain_str = plain_out.as_string();
    assert!(plain_str.contains("\"host\": \"node01\""));
    assert!(plain_str.contains("\"cores\": 8"));
    assert!(!plain_str.contains('\x1b'));

    let (mut rich_ui, rich_out, _) = rich_engine(80);
    RawData::new(&snap)
        .try_render(&mut rich_ui)
        .expect("rich raw_data");
    let rich_str = rich_out.as_string();
    assert!(rich_str.contains("node01"));
    assert!(rich_str.contains('\x1b'));
}

#[test]
fn output_mode_parsing_aliases() {
    assert_eq!(OutputMode::parse("RICH"), OutputMode::Rich);
    assert_eq!(OutputMode::parse("ansi"), OutputMode::Rich);
    assert_eq!(OutputMode::parse("text"), OutputMode::Plain);
    assert_eq!(OutputMode::parse("plain"), OutputMode::Plain);
    assert_eq!(OutputMode::parse("jsonl"), OutputMode::Json);
    assert_eq!(OutputMode::parse("gui"), OutputMode::Json);
    assert_eq!(OutputMode::parse("unknown"), OutputMode::Auto);
}
