//! @file tests/actions_v1.rs
//! @brief Round-trip, ID isolation, and conversion tests for `kuatiar.actions.v1`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::actions::v1::{
    ActionDTO, ActionEnvelope, CancelDTO, CommandDTO, FieldInputDTO, FlagToggleDTO, SelectionDTO,
};
use kuatiar_protocols::ACTION_SCHEMA;
use serde_json::json;

#[test]
fn roundtrip_all_action_dtos() {
    let actions: Vec<ActionEnvelope> = vec![
        ActionEnvelope::new(
            "act_1",
            CommandDTO::new("toggle_repo")
                .with_target("repo_core")
                .with_arg("force", json!(true)),
        )
        .with_correlation_id("corr_10"),
        ActionEnvelope::new("act_2", FieldInputDTO::new("branch", json!("main"))),
        ActionEnvelope::new("act_3", FlagToggleDTO::new("auto_sync", true)),
        ActionEnvelope::new(
            "act_4",
            SelectionDTO::new("tbl_units", vec!["sshd.service".to_string()]),
        ),
        ActionEnvelope::new(
            "act_5",
            CancelDTO::new("job_index_1").with_reason("user_abort"),
        )
        .with_correlation_id("corr_11"),
    ];

    for original in actions {
        let raw = serde_json::to_string(&original).expect("serialize ActionEnvelope");
        let parsed: ActionEnvelope =
            serde_json::from_str(&raw).expect("deserialize ActionEnvelope");
        assert_eq!(original, parsed);
        assert_eq!(parsed.schema, ACTION_SCHEMA);
    }
}

#[test]
fn command_without_args_and_cancel_id_isolation() {
    let minimal_cmd =
        r#"{"schema":"kuatiar.actions.v1","id":"act_99","action":"command","name":"refresh"}"#;
    let parsed_cmd: ActionEnvelope =
        serde_json::from_str(minimal_cmd).expect("parse command without args");
    let cmd = CommandDTO::try_from(parsed_cmd.payload).expect("extract CommandDTO");
    assert_eq!(cmd.name, "refresh");
    assert!(cmd.target_id.is_none());
    assert!(cmd.args.is_empty());

    let cancel = ActionEnvelope::new("act_cancel_77", CancelDTO::new("job_sync_42"));
    let parsed_cancel: ActionEnvelope =
        serde_json::from_str(&serde_json::to_string(&cancel).unwrap()).unwrap();
    assert_eq!(parsed_cancel.id, "act_cancel_77");
    let cancel_dto = CancelDTO::try_from(parsed_cancel.payload).unwrap();
    assert_eq!(cancel_dto.target_id, "job_sync_42");
    assert_ne!(parsed_cancel.id, cancel_dto.target_id);
}

#[test]
fn try_from_action_rejects_variant_mismatch() {
    let act = ActionDTO::from(FlagToggleDTO::new("flag", false));
    assert!(CancelDTO::try_from(act).is_err());
}
