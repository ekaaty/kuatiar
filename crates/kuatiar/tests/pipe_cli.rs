//! @file tests/pipe_cli.rs
//! @brief End-to-end stdin/stdout/stderr tests for `kuatiar --pipe` consuming `kuatiar.outputs.v1`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

#[test]
fn pipe_mode_renders_valid_schema_routes_invalid_json_to_stderr_and_skips_state() {
    let bin = env!("CARGO_BIN_EXE_kuatiar");
    let mut child = Command::new(bin)
        .args(["--output", "plain", "--pipe"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn kuatiar --pipe");

    let input = [
        r#"{"schema":"kuatiar.outputs.v1","event":"text","role":"title","level":0,"text":"Pipe Run","uppercase":true}"#,
        r#"{"schema":"kuatiar.outputs.v1","event":"status","type":"success","level":1,"message":"All good"}"#,
        r#"{"schema":"kuatiar.outputs.v1","event":"state","vars":{"hidden":true}}"#,
        r#"{"schema":"kuatiar.outputs.v99","event":"status","type":"info","message":"Wrong version"}"#,
        r#"{"schema":"kuatiar.outputs.v1","event":"broken_json""#,
        "Plain fallback line",
    ]
    .join("\n");

    child
        .stdin
        .take()
        .expect("stdin handle")
        .write_all(input.as_bytes())
        .expect("write stdin");

    let output = child.wait_with_output().expect("wait for kuatiar");
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stdout.contains("PIPE RUN"), "stdout:\n{stdout}");
    assert!(stdout.contains("All good"), "stdout:\n{stdout}");
    assert!(
        stdout.contains("▪ Plain fallback line"),
        "stdout:\n{stdout}"
    );
    assert!(
        !stdout.contains("broken_json"),
        "malformed JSON object should go to stderr, not stdout:\n{stdout}"
    );
    assert!(
        !stdout.contains("hidden"),
        "state leaked to stdout:\n{stdout}"
    );

    assert!(
        stderr.contains("Unsupported pipe protocol schema: kuatiar.outputs.v99"),
        "stderr:\n{stderr}"
    );
    assert!(
        stderr.contains("Invalid JSONL payload:"),
        "expected malformed JSON error on stderr:\n{stderr}"
    );
}

#[test]
fn pipe_mode_in_json_output_forwards_envelopes_verbatim() {
    let bin = env!("CARGO_BIN_EXE_kuatiar");
    let mut child = Command::new(bin)
        .args(["--output", "json", "--pipe"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn kuatiar --output json --pipe");

    let input = [
        r#"{"schema":"kuatiar.outputs.v1","id":"msg_1","event":"badge","text":"READY","type":"success"}"#,
        r#"{"schema":"kuatiar.outputs.v1","event":"state","vars":{"step":3}}"#,
    ]
    .join("\n");

    child
        .stdin
        .take()
        .expect("stdin handle")
        .write_all(input.as_bytes())
        .expect("write stdin");

    let output = child.wait_with_output().expect("wait for kuatiar");
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: Vec<Value> = stdout
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).expect("valid JSONL passthrough line"))
        .collect();

    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0]["schema"], "kuatiar.outputs.v1");
    assert_eq!(parsed[0]["id"], "msg_1");
    assert_eq!(parsed[0]["event"], "badge");
    assert_eq!(parsed[1]["event"], "state");
    assert_eq!(parsed[1]["vars"]["step"], 3);
}

#[test]
fn pipe_mode_routes_alert_stderr_without_duplicates_and_preserves_gauge_label() {
    let bin = env!("CARGO_BIN_EXE_kuatiar");
    let mut child = Command::new(bin)
        .args(["--output", "plain", "--pipe"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn kuatiar --pipe");

    let input = [
        r#"{"schema":"kuatiar.outputs.v1","event":"alert","type":"caution","title":"HALT","text":"Single stderr line","compact":true,"level":2,"stderr":true}"#,
        r#"{"schema":"kuatiar.outputs.v1","event":"progress","role":"capacity","value":50,"max":100,"label":"Root Volume"}"#,
    ]
    .join("\n");

    child
        .stdin
        .take()
        .expect("stdin handle")
        .write_all(input.as_bytes())
        .expect("write stdin");

    let output = child.wait_with_output().expect("wait for kuatiar");
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert_eq!(stdout.matches("Single stderr line").count(), 0);
    assert_eq!(stderr.matches("[HALT] Single stderr line").count(), 1);
    assert!(
        stderr.contains("    ▎  [HALT] Single stderr line"),
        "expected level 2 indentation in stderr:\n{stderr}"
    );
    assert!(
        stdout.contains("  Root Volume ━━━━━"),
        "expected labeled capacity gauge in stdout:\n{stdout}"
    );
}

#[test]
fn pipe_mode_enforces_closed_semantic_type_on_badges() {
    let bin = env!("CARGO_BIN_EXE_kuatiar");
    let mut child = Command::new(bin)
        .args(["--output", "plain", "--pipe"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn kuatiar --pipe");

    let input = [
        r#"{"schema":"kuatiar.outputs.v1","event":"badge","text":"HINT_OK","type":"hint"}"#,
        r#"{"schema":"kuatiar.outputs.v1","event":"badge","text":"NOTICE_OK","type":"notice"}"#,
        r#"{"schema":"kuatiar.outputs.v1","event":"badge","text":"INFO_OK","type":"info"}"#,
        r#"{"schema":"kuatiar.outputs.v1","event":"badge","text":"BAD_TYPE","type":"invalido"}"#,
    ]
    .join("\n");

    child
        .stdin
        .take()
        .expect("stdin handle")
        .write_all(input.as_bytes())
        .expect("write stdin");

    let output = child.wait_with_output().expect("wait for kuatiar");
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Valid SemanticType badges render through Badge::render
    assert!(stdout.contains("[ HINT_OK ]"), "stdout:\n{stdout}");
    assert!(stdout.contains("[ NOTICE_OK ]"), "stdout:\n{stdout}");
    assert!(stdout.contains("[ INFO_OK ]"), "stdout:\n{stdout}");

    // Invalid SemanticType on a JSON envelope must emit an error on stderr and stay out of stdout
    assert!(!stdout.contains("BAD_TYPE"), "stdout:\n{stdout}");
    assert!(
        stderr.contains("Invalid JSONL payload:"),
        "expected invalid semantic type error on stderr:\n{stderr}"
    );
}

#[test]
fn pipe_mode_drains_oversized_line_without_swallowing_next_event() {
    let bin = env!("CARGO_BIN_EXE_kuatiar");
    let mut child = Command::new(bin)
        .args(["--output", "plain", "--pipe"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn kuatiar --pipe");

    let oversized_no_newline = "A".repeat(70_000);
    let exact_boundary = format!("{}\n", "B".repeat(65_536));
    let follow_up = r#"{"schema":"kuatiar.outputs.v1","event":"status","type":"success","level":1,"message":"After oversized"}"#;

    let mut stdin = child.stdin.take().expect("stdin handle");
    stdin
        .write_all(oversized_no_newline.as_bytes())
        .expect("write oversized");
    stdin.write_all(b"\n").expect("write newline");
    stdin
        .write_all(exact_boundary.as_bytes())
        .expect("write boundary");
    stdin
        .write_all(follow_up.as_bytes())
        .expect("write follow_up");
    stdin.write_all(b"\n").expect("write trailing newline");
    drop(stdin);

    let output = child.wait_with_output().expect("wait for kuatiar");
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(stdout.contains("After oversized"), "stdout:\n{stdout}");
    assert!(!stdout.contains("AAAA"), "stdout:\n{stdout}");
    assert!(!stdout.contains("BBBB"), "stdout:\n{stdout}");
    assert_eq!(
        stderr.matches("Pipe event exceeded 64 KiB limit").count(),
        2,
        "stderr:\n{stderr}"
    );
}

#[test]
fn json_mode_and_pipe_mode_ignore_kuatiar_pager_always() {
    let bin = env!("CARGO_BIN_EXE_kuatiar");
    let output = Command::new(bin)
        .env("KUATIAR_PAGER", "always")
        .env("KUATIAR_PAGER_CMD", "false")
        .args(["--output", "json", "badge", "-t", "success", "OK"])
        .output()
        .expect("run kuatiar --output json");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: Value = serde_json::from_str(stdout.trim()).expect("valid JSON");
    assert_eq!(parsed["event"], "badge");
    assert_eq!(parsed["text"], "OK");
}
