//! @file tests/envelope_wire.rs
//! @brief Wire-level JSON structure, flatten key positioning, and malformed input tests.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::actions::v1::{ActionEnvelope, CommandDTO};
use kuatiar_protocols::outputs::v1::{BadgeDTO, OutputEnvelope};
use kuatiar_protocols::SemanticToken;
use serde_json::Value;

#[test]
fn flattened_tags_sit_at_top_level_of_envelopes() {
    let out_env = OutputEnvelope::new(BadgeDTO::label("LIVE", SemanticToken::Success))
        .with_id("b1")
        .with_correlation_id("c1");
    let out_val: Value = serde_json::to_value(&out_env).expect("to_value OutputEnvelope");
    let out_obj = out_val.as_object().expect("must be JSON object");

    assert_eq!(
        out_obj.get("schema").and_then(Value::as_str),
        Some("kuatiar.outputs.v1")
    );
    assert_eq!(out_obj.get("id").and_then(Value::as_str), Some("b1"));
    assert_eq!(
        out_obj.get("correlation_id").and_then(Value::as_str),
        Some("c1")
    );
    assert_eq!(out_obj.get("event").and_then(Value::as_str), Some("badge"));
    assert!(!out_obj.contains_key("payload"));

    let act_env = ActionEnvelope::new("a1", CommandDTO::new("ping")).with_correlation_id("c2");
    let act_val: Value = serde_json::to_value(&act_env).expect("to_value ActionEnvelope");
    let act_obj = act_val.as_object().expect("must be JSON object");

    assert_eq!(
        act_obj.get("schema").and_then(Value::as_str),
        Some("kuatiar.actions.v1")
    );
    assert_eq!(act_obj.get("id").and_then(Value::as_str), Some("a1"));
    assert_eq!(
        act_obj.get("action").and_then(Value::as_str),
        Some("command")
    );
    assert!(!act_obj.contains_key("payload"));
}

#[test]
fn malformed_and_unknown_variants_fail_cleanly() {
    let unknown_event = r#"{"schema":"kuatiar.outputs.v1","event":"non_existent","text":"hi"}"#;
    assert!(serde_json::from_str::<OutputEnvelope>(unknown_event).is_err());

    let missing_action_id = r#"{"schema":"kuatiar.actions.v1","action":"command","name":"ping"}"#;
    assert!(serde_json::from_str::<ActionEnvelope>(missing_action_id).is_err());

    let invalid_token =
        r##"{"schema":"kuatiar.outputs.v1","event":"badge","text":"X","token":"#ff00ff"}"##;
    assert!(serde_json::from_str::<OutputEnvelope>(invalid_token).is_err());
}
