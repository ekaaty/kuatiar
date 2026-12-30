//! @file tests/protocol_envelope.rs
//! @brief Tests for OutputMode, ReportProtocol, and kuatiar.outputs.v1 round-trips.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{json_engine, plain_engine};
use kuatiar_cli::{
    Alert, AlertType, Badge, Code, Flow, List, OutputEnvelope, Progress, PropertyList, Quote,
    RawData, ReportProtocol, Status, StatusType, Table, Text, OUTPUT_SCHEMA,
};
use kuatiar_protocols::outputs::v1::{
    AlertDTO, BadgeDTO, CodeDTO, ColAlign, ColumnSpec, FlowDTO, FlowNode, ListDTO, ListEntry,
    ProgressDTO, PropertyEntry, PropertyListDTO, QuoteDTO, RawDataDTO, StateDTO, StateScope,
    StatusDTO, TableDTO, TextDTO, TextRole,
};
use kuatiar_protocols::SemanticType;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;

#[test]
fn emit_envelope_and_emit_output_serialize_outputs_v1() {
    let (mut ui, out, _) = json_engine(80);

    let explicit = OutputEnvelope::new(StatusDTO::new(StatusType::Error, "Disk full", 1))
        .with_id("st_1")
        .with_correlation_id("req_9");
    ui.emit_envelope(&explicit);
    ui.emit_output(BadgeDTO::label("READY", SemanticType::Success));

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
    assert_eq!(lines[0]["type"], "error");
    assert_eq!(lines[0]["stderr"], true);

    assert_eq!(lines[1]["schema"], OUTPUT_SCHEMA);
    assert_eq!(lines[1]["event"], "badge");
    assert_eq!(lines[1]["type"], "success");
}

#[test]
fn all_12_widgets_emit_valid_outputs_v1_stream() {
    #[derive(Serialize)]
    struct Payload<'a> {
        component: &'a str,
        ok: bool,
    }

    let (mut ui, out, _) = json_engine(80);
    ui.render(&Text::title("Build", 0));
    ui.render(&Status::new(StatusType::Error, "Boom", 1));
    ui.render(&List::unordered(
        &[ListEntry {
            text: "Task".into(),
            nested: false,
            semantic_type: None,
        }],
        1,
    ));
    ui.render(&Badge::label("TAG", SemanticType::Info));
    ui.render(&Badge::new("✔", "OK", SemanticType::Success));
    ui.render(&Flow::new(
        Some("Flow"),
        &[FlowNode {
            id: "1".into(),
            label: "A".into(),
            semantic_type: SemanticType::Success,
        }],
    ));
    ui.render(&Text::body("Body", 1));
    ui.render(&Code::new("let x = 1;").with_language(Some("rust")));
    ui.render(&Quote::new("Quote", 1));
    ui.render(&Alert::new(AlertType::Caution, "Danger", true));
    ui.render(&Progress::capacity(40.0, 100.0, Some("Disk")));
    ui.render(&Progress::new(40.0, 100.0, Some("Load")));
    ui.render(&Text::rule(1, None));
    ui.render(&PropertyList::new(
        &[PropertyEntry {
            key: "Env".into(),
            value: "prod".into(),
            semantic_type: Some(SemanticType::Success),
        }],
        1,
    ));
    ui.render(&Table::new(
        "T",
        &[ColumnSpec {
            label: "K".into(),
            align: ColAlign::Left,
        }],
        &[vec!["V".into()]],
    ));
    RawData::new(&Payload {
        component: "core",
        ok: true,
    })
    .try_render(&mut ui)
    .expect("raw_data");

    let raw_output = out.as_string();
    let raw_lines: Vec<&str> = raw_output.lines().collect();
    assert_eq!(raw_lines.len(), 16);

    let envelopes: Vec<OutputEnvelope> = raw_lines
        .iter()
        .map(|l| serde_json::from_str::<OutputEnvelope>(l).expect("valid OutputEnvelope"))
        .collect();
    for env in &envelopes {
        assert_eq!(env.schema, OUTPUT_SCHEMA);
    }

    let lines: Vec<Value> = raw_lines
        .iter()
        .map(|l| serde_json::from_str::<Value>(l).expect("valid JSONL line"))
        .collect();
    assert_eq!(lines[10]["event"], "progress");
    assert_eq!(lines[10]["role"], "capacity");
    assert_eq!(lines[10]["label"], "Disk");
    assert_eq!(lines[13]["event"], "property_list");
    assert_eq!(lines[15]["event"], "raw_data");
}

#[test]
fn report_protocol_consumes_outputs_v1_and_routes_streams() {
    let (mut ui, out, err) = plain_engine(80);

    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(
            TextDTO::new("Deployment", TextRole::Title)
                .with_level(0)
                .with_uppercase(true),
        ),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(QuoteDTO::new("Keep it simple.").with_citation("Dijkstra")),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(
            CodeDTO::new("fn boot() {}", Some("rust".to_string()))
                .with_line_numbers(true)
                .with_level(1),
        ),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(BadgeDTO::badge("✔", "OK", SemanticType::Success)),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(ProgressDTO::new(
            Some(75.0),
            100.0,
            Some("Sync".to_string()),
            SemanticType::Default,
        )),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(PropertyListDTO::new(
            vec![PropertyEntry {
                key: "Host".to_string(),
                value: "node01".to_string(),
                semantic_type: Some(SemanticType::Info),
            }],
            1,
        )),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(ListDTO::ordered(
            vec![ListEntry {
                text: "Verify".to_string(),
                nested: false,
                semantic_type: None,
            }],
            1,
        )),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(TableDTO::new(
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
        )),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(FlowDTO::pipeline(
            Some("Steps".to_string()),
            vec![FlowNode {
                id: "1".to_string(),
                label: "Build".to_string(),
                semantic_type: SemanticType::Success,
            }],
        )),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(RawDataDTO::new(json!({"ok": true}))),
    );

    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(StatusDTO::new(StatusType::Error, "Fatal status", 1)),
    );
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(
            AlertDTO::new(
                AlertType::Caution,
                Some("HALT".to_string()),
                "Fatal alert",
                true,
            )
            .with_level(2),
        ),
    );

    let stdout_before_state = out.as_string();
    let stderr_before_state = err.as_string();

    let mut vars = HashMap::new();
    vars.insert("step".to_string(), json!(2));
    ReportProtocol::render_envelope(
        &mut ui,
        &OutputEnvelope::new(StateDTO::new(StateScope::Ephemeral, true, vars)),
    );

    assert_eq!(out.as_string(), stdout_before_state);
    assert_eq!(err.as_string(), stderr_before_state);

    let stdout_str = out.as_string();
    assert!(stdout_str.contains("DEPLOYMENT"));
    assert!(stdout_str.contains("Keep it simple."));
    assert!(stdout_str.contains("— Dijkstra"));
    assert!(stdout_str.contains("rust"));
    assert!(stdout_str.contains("fn boot() {}"));
    assert!(stdout_str.contains("[ ✔ OK ]"));
    assert!(stdout_str.contains("Sync ━"));
    assert!(stdout_str.contains("Host: node01"));
    assert!(stdout_str.contains("1. Verify"));
    assert!(stdout_str.contains("METRICS"));
    assert!(stdout_str.contains("[ Build ]"));
    assert!(stdout_str.contains("\"ok\": true"));

    let stderr_str = err.as_string();
    assert!(stderr_str.contains("Fatal status"));
    assert_eq!(stderr_str.matches("[HALT] Fatal alert").count(), 1);
    assert!(stderr_str.contains("    ▎  [HALT] Fatal alert"));
}
