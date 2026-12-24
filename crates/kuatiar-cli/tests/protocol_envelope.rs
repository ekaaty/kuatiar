//! @file tests/protocol_envelope.rs
//! @brief Tests for `OutputMode` and `kuatiar.outputs.v1` envelope emission.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::json_reporter;
use kuatiar_cli::{
    AlertKind, BarStyle, OutputEnvelope, OutputMode, Rule, TableData, TableRow, OUTPUT_SCHEMA,
};
use kuatiar_protocols::outputs::v1::{BadgeDTO, StatusDTO, StatusKind};
use kuatiar_protocols::SemanticToken;
use serde::Serialize;
use serde_json::{json, Value};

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

#[test]
fn emit_envelope_and_emit_output_serialize_outputs_v1() {
    let (mut ui, out, _) = json_reporter(80);

    let explicit = OutputEnvelope::new(StatusDTO::new(StatusKind::Error, "Disk full", 1))
        .with_id("st_1")
        .with_correlation_id("req_9");
    ui.emit_envelope(&explicit);
    ui.emit_output(BadgeDTO::label("READY", SemanticToken::Success));

    let lines: Vec<Value> = out
        .as_string()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).expect("valid JSONL line"))
        .collect();

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["schema"], OUTPUT_SCHEMA);
    assert_eq!(lines[0]["id"], "st_1");
    assert_eq!(lines[0]["correlation_id"], "req_9");
    assert_eq!(lines[0]["event"], "status");
    assert_eq!(lines[0]["kind"], "error");
    assert_eq!(lines[0]["stderr"], true);

    assert_eq!(lines[1]["schema"], OUTPUT_SCHEMA);
    assert_eq!(lines[1]["event"], "badge");
    assert_eq!(lines[1]["token"], "success");
}

#[test]
fn all_widgets_emit_valid_outputs_v1_stream() {
    #[derive(Serialize)]
    struct Payload<'a> {
        component: &'a str,
        ok: bool,
    }

    let (mut ui, out, _) = json_reporter(80);
    ui.title("Build", 0);
    ui.status("error", "Boom", 1);
    ui.item("Task", 1, false, None);
    ui.label("TAG", "info");
    ui.badge("✔", "OK", "success");
    ui.flux_diagram(&["A", "B"], "Flow");
    ui.textbox("Box");
    ui.codebox("let x = 1;", Some("rust"), false);
    ui.blockquote("Quote", 1);
    ui.alert(AlertKind::Caution, "Danger", true);
    ui.bar(10, BarStyle::Strong, "info");
    ui.progress(40.0, 100.0, Some("Load"));
    ui.render(&Rule::new(1, None, None, None));
    ui.table(&TableData {
        title: "T".into(),
        headers: vec!["K".into()],
        rows: vec![TableRow::from_cols(["V"])],
    });
    ui.json_dump(&Payload {
        component: "core",
        ok: true,
    })
    .expect("json dump");

    let raw_output = out.as_string();
    let raw_lines: Vec<&str> = raw_output.lines().collect();
    assert_eq!(raw_lines.len(), 15);

    // All 15 widget outputs deserialize cleanly as versioned kuatiar.outputs.v1 envelopes
    let envelopes: Vec<OutputEnvelope> = raw_lines
        .iter()
        .map(|l| serde_json::from_str::<OutputEnvelope>(l).expect("valid OutputEnvelope"))
        .collect();

    assert_eq!(envelopes.len(), 15);
    for env in &envelopes {
        assert_eq!(env.schema, OUTPUT_SCHEMA);
    }

    let lines: Vec<Value> = raw_lines
        .iter()
        .map(|l| serde_json::from_str::<Value>(l).expect("valid JSONL line"))
        .collect();

    assert_eq!(lines[0]["event"], "text");
    assert_eq!(lines[0]["role"], "title");
    assert_eq!(lines[1]["event"], "status");
    assert_eq!(lines[1]["stderr"], true);
    assert_eq!(lines[2]["event"], "list");
    assert_eq!(lines[3]["event"], "badge");
    assert_eq!(lines[4]["event"], "badge");
    assert_eq!(lines[5]["event"], "flow");
    assert_eq!(lines[6]["event"], "text");
    assert_eq!(lines[7]["event"], "code");
    assert_eq!(lines[8]["event"], "quote");
    assert_eq!(lines[9]["event"], "alert");
    assert_eq!(lines[9]["kind"], "caution");
    assert_eq!(lines[9]["stderr"], true);
    assert_eq!(lines[10]["event"], "progress");
    assert_eq!(lines[11]["event"], "progress");
    assert_eq!(lines[12]["event"], "text");
    assert_eq!(lines[12]["role"], "rule");
    assert_eq!(lines[13]["event"], "table");
    assert_eq!(lines[14]["event"], "raw_data");
    assert_eq!(lines[14]["payload"]["component"], "core");
}

#[test]
fn render_envelope_consumes_outputs_v1_and_routes_streams() {
    use kuatiar_protocols::outputs::v1::{
        AlertDTO, CodeDTO, ColAlign, ColumnSpec, FlowDTO, FlowNode, ListDTO, ListEntry,
        ProgressDTO, PropertyEntry, PropertyListDTO, QuoteDTO, RawDataDTO, StateDTO, StateScope,
        TableDTO, TextDTO, TextRole,
    };
    use std::collections::HashMap;

    let (mut ui, out, err) = common::plain_reporter(80);

    ui.render_envelope(&OutputEnvelope::new(
        TextDTO::new("Deployment", TextRole::Title)
            .with_level(0)
            .with_uppercase(true),
    ));
    ui.render_envelope(&OutputEnvelope::new(
        QuoteDTO::new("Keep it simple.").with_citation("Dijkstra"),
    ));
    ui.render_envelope(&OutputEnvelope::new(
        CodeDTO::new("fn boot() {}", Some("rust".to_string()))
            .with_line_numbers(true)
            .with_level(1),
    ));
    ui.render_envelope(&OutputEnvelope::new(BadgeDTO::badge(
        "✔",
        "OK",
        SemanticToken::Success,
    )));
    ui.render_envelope(&OutputEnvelope::new(ProgressDTO::new(
        Some(75.0),
        100.0,
        Some("Sync".to_string()),
        SemanticToken::Highlight,
    )));
    ui.render_envelope(&OutputEnvelope::new(PropertyListDTO::new(
        vec![PropertyEntry {
            key: "Host".to_string(),
            value: "node01".to_string(),
            token: Some(SemanticToken::Info),
        }],
        1,
    )));
    ui.render_envelope(&OutputEnvelope::new(ListDTO::ordered(
        vec![ListEntry {
            text: "Verify".to_string(),
            nested: false,
            token: None,
        }],
        1,
    )));
    ui.render_envelope(&OutputEnvelope::new(TableDTO::new(
        "Metrics",
        vec![
            ColumnSpec {
                label: "Metric".to_string(),
                align: ColAlign::Left,
            },
            ColumnSpec {
                label: "Val".to_string(),
                align: ColAlign::Right,
            },
        ],
        vec![vec!["Load".to_string(), "0.42".to_string()]],
    )));
    ui.render_envelope(&OutputEnvelope::new(FlowDTO::pipeline(
        Some("Steps".to_string()),
        vec![FlowNode {
            id: "1".to_string(),
            label: "Build".to_string(),
            token: SemanticToken::Success,
        }],
    )));
    ui.render_envelope(&OutputEnvelope::new(RawDataDTO::new(json!({"ok": true}))));

    // Status and Alert with stderr = true must route to stderr
    ui.render_envelope(&OutputEnvelope::new(StatusDTO::new(
        StatusKind::Error,
        "Fatal status",
        1,
    )));
    ui.render_envelope(&OutputEnvelope::new(AlertDTO::new(
        AlertKind::Caution,
        Some("HALT".to_string()),
        "Fatal alert",
        true,
    )));

    let stdout_before_state = out.as_string();
    let stderr_before_state = err.as_string();

    // StateDTO produces no terminal visual output
    let mut vars = HashMap::new();
    vars.insert("step".to_string(), json!(2));
    ui.render_envelope(&OutputEnvelope::new(StateDTO::new(
        StateScope::Ephemeral,
        true,
        vars,
    )));

    assert_eq!(out.as_string(), stdout_before_state);
    assert_eq!(err.as_string(), stderr_before_state);

    let stdout_str = out.as_string();
    assert!(stdout_str.contains("DEPLOYMENT"));
    assert!(stdout_str.contains("Keep it simple."));
    assert!(stdout_str.contains("— Dijkstra"));
    assert!(stdout_str.contains("rust"));
    assert!(stdout_str.contains("fn boot() {}"));
    assert!(stdout_str.contains("[ ✔ OK ]"));
    assert!(stdout_str.contains("Sync ["));
    assert!(stdout_str.contains("Host: node01"));
    assert!(stdout_str.contains("1. Verify"));
    assert!(stdout_str.contains("METRICS"));
    assert!(stdout_str.contains("[ Build ]"));
    assert!(stdout_str.contains("\"ok\": true"));

    let stderr_str = err.as_string();
    assert!(stderr_str.contains("Fatal status"));
    assert!(stderr_str.contains("[CAUTION] HALT: Fatal alert"));
}

#[test]
fn table_alignment_with_ansi_preserves_visible_column_widths() {
    use kuatiar_cli::{visible_width, TableStyleConfig};
    use kuatiar_protocols::outputs::v1::ColAlign;

    let (mut ui, out, _) = common::rich_reporter(60);
    let data = TableData {
        title: "Aligned".to_string(),
        headers: vec!["Key".to_string(), "Count".to_string(), "State".to_string()],
        rows: vec![
            TableRow::from_cols(["alpha", "7", "\x1b[1;32mok\x1b[0m"]),
            TableRow::from_cols(["beta", "1234", "\x1b[1;31mfail\x1b[0m"]),
        ],
    };

    ui.table_with_style(
        &data,
        &TableStyleConfig {
            alignments: vec![ColAlign::Left, ColAlign::Right, ColAlign::Center],
            ..Default::default()
        },
    );

    let data_lines: Vec<String> = out
        .as_string()
        .lines()
        .filter(|l| l.contains("alpha") || l.contains("beta"))
        .map(ToString::to_string)
        .collect();

    assert_eq!(data_lines.len(), 2);
    assert_eq!(visible_width(&data_lines[0]), visible_width(&data_lines[1]));
}
