//! @file tests/outputs_v1.rs
//! @brief Round-trip and conversion tests for `kuatiar.outputs.v1`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use kuatiar_protocols::outputs::v1::{
    AlertDTO, AlertKind, BadgeDTO, CodeDTO, ColAlign, ColumnSpec, FlowDTO, FlowEdge, FlowNode,
    ListDTO, ListEntry, OutputDTO, OutputEnvelope, ProgressDTO, PropertyEntry, PropertyListDTO,
    QuoteDTO, RawDataDTO, StateDTO, StateScope, StatusDTO, StatusKind, TableDTO, TextDTO,
    TextRole,
};
use kuatiar_protocols::{SemanticToken, OUTPUT_SCHEMA};
use serde_json::{json, Value};

#[test]
fn roundtrip_all_output_dtos() {
    let mut vars = HashMap::new();
    vars.insert("repo".to_string(), json!("kuatiar"));
    vars.insert("retries".to_string(), json!(3));

    let envelopes: Vec<OutputEnvelope> = vec![
        OutputEnvelope::new(
            TextDTO::new("System Overview", TextRole::Title)
            .with_level(0)
            .with_token(SemanticToken::Title0)
            .with_uppercase(true),
        )
        .with_id("txt_1"),
        OutputEnvelope::new(
            QuoteDTO::new("Simplicity is prerequisite for reliability.")
            .with_citation("Edsger W. Dijkstra")
            .with_level(1),
        ),
        OutputEnvelope::new(
            CodeDTO::new("cargo test --workspace", Some("bash".to_string()))
            .with_line_numbers(true)
            .with_level(2),
        ),
        OutputEnvelope::new(BadgeDTO::badge("✔", "READY", SemanticToken::Success)),
        OutputEnvelope::new(BadgeDTO::label("BETA", SemanticToken::Info)),
        OutputEnvelope::new(StatusDTO::new(StatusKind::Info, "Syncing...", 1)),
        OutputEnvelope::new(AlertDTO::new(
            AlertKind::Warning,
            Some("DISK".to_string()),
                                          "Low free space",
                                          false,
        )),
        OutputEnvelope::new(ProgressDTO::new(
            Some(50.0),
                                             100.0,
                                             Some("Build".to_string()),
                                             SemanticToken::Highlight,
        ))
        .with_id("job_build"),
        OutputEnvelope::new(PropertyListDTO::new(
            vec![PropertyEntry {
                key: "Host".to_string(),
                                                 value: "node01".to_string(),
                                                 token: Some(SemanticToken::Warning),
            }],
            1,
        )),
        OutputEnvelope::new(ListDTO::ordered(
            vec![ListEntry {
                text: "First step".to_string(),
                                             nested: false,
                                             token: None,
            }],
            1,
        )),
        OutputEnvelope::new(TableDTO::new(
            "Units",
            vec![
                ColumnSpec {
                    label: "Name".to_string(),
                                          align: ColAlign::Left,
                },
                ColumnSpec {
                    label: "PID".to_string(),
                                          align: ColAlign::Right,
                },
            ],
            vec![vec!["sshd".to_string(), "942".to_string()]],
        )),
        OutputEnvelope::new(FlowDTO::graph(
            Some("CI".to_string()),
                                           vec![
                                               FlowNode {
                                                   id: "a".to_string(),
                                           label: "Lint".to_string(),
                                           token: SemanticToken::Success,
                                               },
                                           FlowNode {
                                               id: "b".to_string(),
                                           label: "Test".to_string(),
                                           token: SemanticToken::Highlight,
                                           },
                                           ],
                                           vec![FlowEdge {
                                               from: "a".to_string(),
                                           to: "b".to_string(),
                                           label: Some("pass".to_string()),
                                           }],
        )),
        OutputEnvelope::new(StateDTO::new(StateScope::Session, false, vars)),
    ];

    for original in envelopes {
        let raw = serde_json::to_string(&original).expect("serialize OutputEnvelope");
        let parsed: OutputEnvelope =
        serde_json::from_str(&raw).expect("deserialize OutputEnvelope");
        assert_eq!(original, parsed);
        assert_eq!(parsed.schema, OUTPUT_SCHEMA);
    }
}

#[test]
fn roundtrip_raw_data_non_object_and_legacy_alias() {
    let payloads = [
        Value::Null,
        json!(42),
        json!(12.5),
        json!(true),
        json!("raw-text"),
        json!([1, "two", false, null]),
    ];

    for item in payloads {
        let env = OutputEnvelope::new(RawDataDTO::new(item.clone()))
        .with_id("raw_1")
        .with_correlation_id("corr_1");
        let raw = serde_json::to_string(&env).expect("serialize RawData");
        let parsed: OutputEnvelope = serde_json::from_str(&raw).expect("deserialize RawData");
        assert_eq!(env, parsed);
    }

    let legacy = r#"{"schema":"kuatiar.outputs.v1","event":"json","payload":[10,20,30]}"#;
    let parsed: OutputEnvelope = serde_json::from_str(legacy).expect("parse legacy alias");
    let extracted = RawDataDTO::try_from(parsed.payload).expect("extract RawDataDTO");
    assert_eq!(extracted.payload, json!([10, 20, 30]));
}

#[test]
fn state_scope_defaults_to_ephemeral_and_try_from_rejects_mismatch() {
    let minimal_state = r#"{"schema":"kuatiar.outputs.v1","event":"state","vars":{"k":1}}"#;
    let parsed: OutputEnvelope = serde_json::from_str(minimal_state).expect("parse state");
    let state = StateDTO::try_from(parsed.payload).expect("extract StateDTO");
    assert_eq!(state.scope, StateScope::Ephemeral);
    assert!(state.merge);

    let dto = OutputDTO::from(BadgeDTO::label("OK", SemanticToken::Success));
    assert!(TextDTO::try_from(dto).is_err());
}
