//! @file pipe.rs
//! @brief Continuous `kuatiar.outputs.v1` JSONL stdin stream processor (`--pipe` mode).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io::{self, BufRead, Read};

use kuatiar_cli::{ReportEngine, ReportProtocol, Status};
use kuatiar_protocols::outputs::v1::StatusKind;

const MAX_PIPE_EVENT_BYTES: u64 = 65_536;

pub fn run_pipe(engine: &mut ReportEngine) {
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
            engine.render(&Status::new(
                StatusKind::Error,
                "Pipe event exceeded 64 KiB limit",
                1,
            ));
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

        match ReportProtocol::ingest_line(engine, trimmed) {
            Ok(_) => {}
            Err(err) if err.starts_with("Unsupported pipe protocol schema") => {
                engine.render(&Status::new(StatusKind::Error, &err, 1));
            }
            Err(_) => {
                engine.render(&Status::new(StatusKind::Info, trimmed, 1));
            }
        }
    }
}
