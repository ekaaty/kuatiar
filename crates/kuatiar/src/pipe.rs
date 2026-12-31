//! @file pipe.rs
//! @brief Continuous `kuatiar.outputs.v1` JSONL stdin stream processor (`--pipe` mode).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io::{self, BufRead, Read};

use kuatiar_cli::{ReportEngine, ReportProtocol, Status, StatusType};

const MAX_PIPE_EVENT_BYTES: u64 = 65_536;

fn drain_until_newline(reader: &mut impl BufRead) {
    while let Ok(avail) = reader.fill_buf() {
        if avail.is_empty() {
            break;
        }
        if let Some(pos) = avail.iter().position(|&b| b == b'\n') {
            reader.consume(pos + 1);
            break;
        }
        let len = avail.len();
        reader.consume(len);
    }
}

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
                StatusType::Error,
                "Pipe event exceeded 64 KiB limit",
                1,
            ));
            if !buf.ends_with(b"\n") {
                drain_until_newline(&mut locked);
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
            Err(err) if trimmed.starts_with('{') => {
                engine.render(&Status::new(StatusType::Error, &err, 1));
            }
            Err(_) => {
                engine.render(&Status::new(StatusType::Info, trimmed, 1));
            }
        }
    }
}
