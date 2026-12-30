//! @file examples/showcase/main.rs
//! @brief Visual showcase demonstrating all 12 Kuatiar widgets across Rich, Plain, and JSON modes.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod pipeline;
mod services;
mod system;

use std::env;

use kuatiar_cli::{OutputMode, ReportEngine, ReportOptions};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mode = if args.iter().any(|arg| arg == "--json") {
        OutputMode::Json
    } else if args.iter().any(|arg| arg == "--plain") {
        OutputMode::Plain
    } else {
        OutputMode::Rich
    };

    let mut ui = ReportEngine::new(ReportOptions::new().with_mode(mode));

    system::render(&mut ui);
    services::render(&mut ui);
    pipeline::render(&mut ui);
}
