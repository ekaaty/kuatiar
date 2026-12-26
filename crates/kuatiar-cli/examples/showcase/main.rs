//! @file examples/showcase/main.rs
//! @brief Modular server telemetry, pipeline, and widget showcase dashboard.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod pipeline;
mod services;
mod system;

use std::env;

use kuatiar_cli::{ReportEngine, ReportOptions, Theme};

fn run_dashboard(use_rich: bool) {
    let theme = Theme::default_theme();
    let mut ui = ReportEngine::new(ReportOptions::new().with_theme(theme).with_rich(use_rich));

    system::render(&mut ui);
    services::render(&mut ui);
    pipeline::render(&mut ui);
}

fn main() {
    let plain = env::args().any(|arg| arg == "--plain");
    run_dashboard(!plain);
}
