//! @file pipe.rs
//! @brief Continuous `kuatiar.outputs.v1` JSONL stdin stream processor (`--pipe` mode).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io::{self, BufRead, Read};

use kuatiar_cli::{ConsoleReporter, OutputEnvelope, OUTPUT_SCHEMA};

const MAX_PIPE_EVENT_BYTES: u64 = 65_536;

pub fn run_pipe(reporter: &mut ConsoleReporter) {
    let stdin = io::stdin();
    let mut locked = stdin.lock();
    let mut buf = Vec::new();

    loop {
        buf.clear();
        let Ok(n) = (&mut locked)
        .take(MAX_PIPE_EVENT_BYTES + 1)
        .read_until(b'\n', &mut buf)
        else {
            break;
        };
        if n == 0 {
            break;
        }
        if buf.len() as u64 > MAX_PIPE_EVENT_BYTES {
            reporter.status("error", "Pipe event exceeded 64 KiB limit", 1);
            let mut discard = Vec::new();
            while let Ok(read) = locked.read_until(b'\n', &mut discard) {
                if read == 0 || discard.ends_with(b"\n") {
                    break;
                }
                discard.clear();
            }
            continue;
        }

        let line = String::from_utf8_lossy(&buf);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        match serde_json::from_str::<OutputEnvelope>(trimmed) {
            Ok(env) if env.schema == OUTPUT_SCHEMA => {
                reporter.render_envelope(&env);
            }
            Ok(env) => {
                reporter.status(
                    "error",
                    &format!("Unsupported pipe protocol schema: {}", env.schema),
                                1,
                );
            }
            Err(_) => {
                // Graceful plain-text fallback for non-JSON lines on stdin
                reporter.status("info", trimmed, 1);
            }
        }
    }
}
