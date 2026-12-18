//! @file kuatiar-test.rs
//! @brief Autonomous test runner that formats `cargo test` execution using Kuatiar.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::Instant;

use kuatiar::{ConsoleReporter, TableData, TableRow, TableStyleConfig, Theme};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let plain = args.iter().any(|a| a == "--plain");
    let extra_args: Vec<&String> = args.iter().filter(|a| *a != "--plain").collect();

    let theme = Theme::default_theme();
    let mut ui = ConsoleReporter::new()
        .with_theme(theme.clone())
        .with_rich(!plain);

    ui.title("Kuatiar Rust Test Suite", 0);
    ui.status(
        "info",
        &format!("Running cargo test with theme '{}'...", theme.name),
        1,
    );

    let start = Instant::now();
    let mut cmd = Command::new("cargo");
    cmd.arg("test")
        .args(&extra_args)
        .arg("--")
        .arg("--nocapture")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(err) => {
            ui.status("critical", &format!("Failed to spawn cargo: {err}"), 1);
            std::process::exit(1);
        }
    };

    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut ignored = 0usize;

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("test ") {
                if let Some((name, outcome)) = rest.rsplit_once(" ... ") {
                    match outcome {
                        "ok" => {
                            passed += 1;
                            ui.status("success", &format!("PASS  {name}"), 2);
                        }
                        "FAILED" => {
                            failed += 1;
                            ui.status("error", &format!("FAIL  {name}"), 2);
                        }
                        "ignored" => {
                            ignored += 1;
                            ui.status("warning", &format!("SKIP  {name}"), 2);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    let status = match child.wait() {
        Ok(s) => s,
        Err(err) => {
            ui.status("critical", &format!("Failed waiting for cargo: {err}"), 1);
            std::process::exit(1);
        }
    };

    let elapsed = start.elapsed();

    let summary = TableData {
        title: "Test Execution Summary".to_string(),
        headers: vec!["Metric".to_string(), "Value".to_string()],
        rows: vec![
            TableRow::new("Passed", passed.to_string()),
            TableRow::new("Failed", failed.to_string()),
            TableRow::new("Ignored", ignored.to_string()),
            TableRow::new("Duration", format!("{:.2?}", elapsed)),
            TableRow::new(
                "Exit Status",
                if status.success() {
                    "SUCCESS"
                } else {
                    "FAILED"
                },
            ),
        ],
    };

    let style = TableStyleConfig {
        title_level: 1,
        title_color: "title_1".to_string(),
        header_color: "blue".to_string(),
        header_line: "thin".to_string(),
        border_color: "border".to_string(),
        top_border: "strong".to_string(),
        bottom_border: "strong".to_string(),
    };
    ui.table_with_style(&summary, &style);

    if !status.success() {
        ui.status(
            "error",
            "Test suite failed. Check compiler or stderr output.",
            1,
        );
        std::process::exit(status.code().unwrap_or(1));
    }

    ui.status("success", "All Rust unit and integration tests passed.", 1);
}
