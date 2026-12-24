//! @file tests/pipe_cli.rs
//! @brief End-to-end stdin/stdout/stderr tests for `kuatiar --pipe` consuming `kuatiar.outputs.v1`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

#[test]
fn pipe_mode_renders_valid_schema_handles_malformed_json_and_skips_state() {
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
        r#"{"schema":"kuatiar.outputs.v1","event":"status","kind":"success","level":1,"message":"All good"}"#,
        r#"{"schema":"kuatiar.outputs.v1","event":"state","vars":{"hidden":true}}"#,
        r#"{"schema":"kuatiar.outputs.v99","event":"status","kind":"info","message":"Wrong version"}"#,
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
        stdout.contains(r#"{"schema":"kuatiar.outputs.v1","event":"broken_json""#),
        "malformed JSONL should fall back gracefully without halting stream:\n{stdout}"
    );
    assert!(stdout.contains("Plain fallback line"), "stdout:\n{stdout}");
    assert!(
        !stdout.contains("hidden"),
        "state leaked to stdout:\n{stdout}"
    );

    assert!(
        stderr.contains("Unsupported pipe protocol schema: kuatiar.outputs.v99"),
        "stderr:\n{stderr}"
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
        r#"{"schema":"kuatiar.outputs.v1","id":"msg_1","event":"badge","text":"READY","token":"success"}"#,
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
