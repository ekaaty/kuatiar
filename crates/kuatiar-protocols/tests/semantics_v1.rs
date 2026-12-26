//! @file tests/semantics_v1.rs
//! @brief Domain invariant tests for stderr routing, semantic tokens, and progress clamping.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{
    AlertDTO, AlertKind, OutputEnvelope, ProgressDTO, StatusDTO, StatusKind,
};
use kuatiar_protocols::SemanticToken;

#[test]
fn stderr_defaults_and_explicit_override_preservation() {
    assert!(StatusDTO::new(StatusKind::Error, "err", 1).stderr);
    assert!(StatusDTO::new(StatusKind::Critical, "crit", 0).stderr);
    assert!(!StatusDTO::new(StatusKind::Warning, "warn", 1).stderr);
    assert!(!StatusDTO::new(StatusKind::Notice, "noti", 1).stderr);

    assert!(AlertDTO::new(AlertKind::Caution, None, "danger", false).stderr);
    assert!(!AlertDTO::new(AlertKind::Warning, None, "warn", false).stderr);
    assert!(!AlertDTO::new(AlertKind::Note, None, "note", true).stderr);

    // Explicit stderr: false must not be mutated during deserialization
    let raw = r#"{"schema":"kuatiar.outputs.v1","event":"alert","kind":"caution","text":"Non-fatal","stderr":false}"#;
    let parsed: OutputEnvelope = serde_json::from_str(raw).expect("deserialize explicit stderr");
    let alert = AlertDTO::try_from(parsed.payload).expect("extract AlertDTO");
    assert_eq!(alert.kind, AlertKind::Caution);
    assert!(!alert.stderr);
}

#[test]
fn semantic_token_closed_vocabulary() {
    for tok in [
        SemanticToken::Default,
        SemanticToken::Muted,
        SemanticToken::Gray,
        SemanticToken::Border,
        SemanticToken::Highlight,
        SemanticToken::Link,
        SemanticToken::Info,
        SemanticToken::Success,
        SemanticToken::Warning,
        SemanticToken::Error,
        SemanticToken::Critical,
        SemanticToken::Debug,
        SemanticToken::Title0,
        SemanticToken::Title1,
        SemanticToken::Title2,
        SemanticToken::Title3,
        SemanticToken::Title4,
        SemanticToken::Title5,
    ] {
        let name = tok.as_str();
        assert_eq!(SemanticToken::from_name(name), Some(tok));
        assert_eq!(SemanticToken::from_name(&name.to_uppercase()), Some(tok));
    }

    assert_eq!(SemanticToken::from_name("#ff0000"), None);
    assert_eq!(SemanticToken::from_name("bold red on blue"), None);
    assert_eq!(SemanticToken::from_name(""), None);
}

#[test]
fn progress_clamping_and_non_finite_handling() {
    let over = ProgressDTO::new(Some(145.0), 100.0, None, SemanticToken::Highlight);
    assert_eq!(over.value, Some(100.0));
    assert_eq!(over.percent, Some(100));

    let under = ProgressDTO::new(Some(-25.0), 100.0, None, SemanticToken::Highlight);
    assert_eq!(under.value, Some(0.0));
    assert_eq!(under.percent, Some(0));

    let nan = ProgressDTO::new(Some(f64::NAN), 0.0, None, SemanticToken::Info);
    assert_eq!(nan.value, None);
    assert_eq!(nan.percent, None);
    assert_eq!(nan.max, 100.0);

    let inf = ProgressDTO::new(Some(f64::INFINITY), -50.0, None, SemanticToken::Info);
    assert_eq!(inf.value, None);
    assert_eq!(inf.percent, None);
    assert_eq!(inf.max, 100.0);

    let cap = ProgressDTO::capacity(72.0, 100.0, Some("Disk /".into()), SemanticToken::Warning);
    assert_eq!(
        cap.role,
        kuatiar_protocols::outputs::v1::ProgressRole::Capacity
    );
    assert_eq!(cap.percent, Some(72));

    let default_json = serde_json::to_string(&over).expect("serialize default progress");
    assert!(!default_json.contains("\"role\""));

    let cap_json = serde_json::to_string(&cap).expect("serialize capacity progress");
    assert!(cap_json.contains(r#""role":"capacity""#));

    let parsed_cap: ProgressDTO =
        serde_json::from_str(&cap_json).expect("deserialize capacity progress");
    assert_eq!(parsed_cap, cap);

    let invalid_role = r#"{"role":"invalid","value":50.0,"max":100.0}"#;
    assert!(serde_json::from_str::<ProgressDTO>(invalid_role).is_err());

    let cap_env = OutputEnvelope::new(cap).with_id("cap_disk");
    let cap_env_json = serde_json::to_string(&cap_env).expect("serialize capacity envelope");
    assert!(cap_env_json.contains(r#""event":"progress""#));
    assert!(cap_env_json.contains(r#""role":"capacity""#));

    let parsed_cap_env: OutputEnvelope =
        serde_json::from_str(&cap_env_json).expect("deserialize capacity envelope");
    assert_eq!(parsed_cap_env, cap_env);

    let invalid_env =
        r#"{"schema":"kuatiar.outputs.v1","event":"progress","role":"invalid","value":50.0}"#;
    assert!(serde_json::from_str::<OutputEnvelope>(invalid_env).is_err());
}
