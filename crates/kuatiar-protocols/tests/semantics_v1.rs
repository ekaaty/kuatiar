//! @file tests/semantics_v1.rs
//! @brief Domain invariant tests for stderr routing, semantic types, and progress clamping.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{
    AlertDTO, AlertType, OutputEnvelope, ProgressDTO, StatusDTO, StatusType,
};
use kuatiar_protocols::{SemanticKind, SemanticType};

#[test]
fn stderr_defaults_and_explicit_override_preservation() {
    assert!(StatusDTO::new(StatusType::Error, "err", 1).stderr);
    assert!(StatusDTO::new(StatusType::Critical, "crit", 0).stderr);
    assert!(!StatusDTO::new(StatusType::Warning, "warn", 1).stderr);
    assert!(!StatusDTO::new(StatusType::Notice, "noti", 1).stderr);
    assert!(!StatusDTO::new(StatusType::Info, "info", 1).stderr);
    assert!(!StatusDTO::new(StatusType::Hint, "hint", 1).stderr);

    let default_alert = AlertDTO::new(AlertType::Caution, None, "danger", false);
    assert!(default_alert.stderr);
    assert_eq!(default_alert.level, 1);
    assert!(AlertDTO::new(AlertType::Error, None, "err", false).stderr);
    assert!(AlertDTO::new(AlertType::Critical, None, "crit", false).stderr);
    assert!(!AlertDTO::new(AlertType::Warning, None, "warn", false).stderr);
    assert!(!AlertDTO::new(AlertType::Note, None, "note", true).stderr);
    assert!(!AlertDTO::new(AlertType::Notice, None, "notice", true).stderr);
    assert!(!AlertDTO::new(AlertType::Hint, None, "hint", true).stderr);

    let raw = r#"{"schema":"kuatiar.outputs.v1","event":"alert","type":"caution","text":"Non-fatal","stderr":false}"#;
    let parsed: OutputEnvelope = serde_json::from_str(raw).expect("deserialize explicit stderr");
    let alert = AlertDTO::try_from(parsed.payload).expect("extract AlertDTO");
    assert_eq!(alert.kind, AlertType::Caution);
    assert_eq!(alert.level, 1);
    assert!(!alert.stderr);

    let leveled =
        AlertDTO::new(AlertType::Note, Some("Heads up".into()), "Body", true).with_level(3);
    let leveled_env = OutputEnvelope::new(leveled.clone());
    let roundtrip: OutputEnvelope =
        serde_json::from_str(&serde_json::to_string(&leveled_env).unwrap()).unwrap();
    assert_eq!(AlertDTO::try_from(roundtrip.payload).unwrap(), leveled);
}

#[test]
fn semantic_type_closed_vocabulary_and_kind_projection() {
    for tok in [
        SemanticType::Default,
        SemanticType::Notice,
        SemanticType::Info,
        SemanticType::Hint,
        SemanticType::Success,
        SemanticType::Warning,
        SemanticType::Error,
        SemanticType::Critical,
        SemanticType::Debug,
    ] {
        let name = tok.as_str();
        assert_eq!(SemanticType::from_name(name), Some(tok));
        assert_eq!(SemanticType::from_name(&name.to_uppercase()), Some(tok));
        assert_eq!(tok.semantic_type(), tok);
    }

    assert_eq!(StatusType::Notice.semantic_type(), SemanticType::Notice);
    assert_eq!(StatusType::Info.semantic_type(), SemanticType::Info);
    assert_eq!(StatusType::Hint.semantic_type(), SemanticType::Hint);
    assert_eq!(SemanticType::from(AlertType::Tip), SemanticType::Success);
    assert_eq!(SemanticType::from(AlertType::Caution), SemanticType::Error);

    assert_eq!(SemanticType::from_state_name("default"), None);
    assert_eq!(
        SemanticType::from_state_name("info"),
        Some(SemanticType::Info)
    );
    assert_eq!(
        SemanticType::from_state_name("notice"),
        Some(SemanticType::Notice)
    );
    assert_eq!(
        SemanticType::from_state_name("hint"),
        Some(SemanticType::Hint)
    );

    for non_semantic in [
        "title_0",
        "muted",
        "gray",
        "border",
        "highlight",
        "link",
        "#ff0000",
        "bold red on blue",
        "",
    ] {
        assert_eq!(SemanticType::from_name(non_semantic), None);
    }
}

#[test]
fn progress_clamping_and_non_finite_handling() {
    let over = ProgressDTO::new(Some(145.0), 100.0, None, SemanticType::Default);
    assert_eq!(over.value, Some(100.0));
    assert_eq!(over.percent, Some(100));

    let under = ProgressDTO::new(Some(-25.0), 100.0, None, SemanticType::Default);
    assert_eq!(under.value, Some(0.0));
    assert_eq!(under.percent, Some(0));

    let nan = ProgressDTO::new(Some(f64::NAN), 0.0, None, SemanticType::Info);
    assert_eq!(nan.value, None);
    assert_eq!(nan.percent, None);
    assert_eq!(nan.max, 100.0);

    let inf = ProgressDTO::new(Some(f64::INFINITY), -50.0, None, SemanticType::Info);
    assert_eq!(inf.value, None);
    assert_eq!(inf.percent, None);
    assert_eq!(inf.max, 100.0);

    let cap = ProgressDTO::capacity(72.0, 100.0, Some("Disk /".into()), SemanticType::Warning);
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
