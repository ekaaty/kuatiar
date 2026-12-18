//! @file showcase.rs
//! @brief Interactive and headless visual demonstration for kuatiar.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;
use std::process;

use kuatiar::symbols::MISC_FLAG;
use kuatiar::{ConsoleReporter, TableData, TableRow, TableStyleConfig, Theme};
use serde::Serialize;

#[derive(Serialize)]
struct ShowcaseMeta<'a> {
    library: &'a str,
    version: &'a str,
    theme: &'a str,
    rich_enabled: bool,
}

fn run_showcase(use_rich: bool) {
    let theme = Theme::default_theme();

    let mut ui = ConsoleReporter::new()
        .with_theme(theme.clone())
        .with_rich(use_rich);

    // 1. Section Titles Hierarchy
    ui.title("Kuatiar Visual Engine Showcase", 0);
    ui.title("Subsystem Initialization", 1);
    ui.title("Local Module Context", 2);

    // 2. Progression Items & Nested Bullets
    ui.item("Loading semantic theme palette (default)", 3, false, None);
    ui.item(
        "Resolving terminal dimensions and indentation",
        3,
        true,
        None,
    );
    ui.item(
        "Checking optional ANSI TrueColor backend availability",
        4,
        true,
        None,
    );
    ui.item("Custom glyph item marker", 3, false, Some(MISC_FLAG));

    // 3. Semantic Status Messages
    ui.title("Semantic Status Engine", 1);
    ui.status("info", "Connected to local workspace context.", 2);
    ui.status("notice", "Configuration file loaded from XDG directory.", 2);
    ui.status("success", "All static checks and unit tests passed.", 2);
    ui.status(
        "warning",
        "Optional dependency cache is older than 7 days.",
        2,
    );
    ui.status("debug", "Active theme tokens: 31 loaded.", 2);
    ui.status("error", "Simulated recoverable I/O warning on stderr.", 2);
    ui.status("critical", "Simulated fatal boundary alert on stderr.", 2);

    // 4. Structured Summary Table
    let backend = if use_rich {
        "owo-colors TrueColor Console"
    } else {
        "Plain-Text Fallback"
    };

    let payload = TableData {
        title: "Repository Health Summary".to_string(),
        headers: vec!["Component".to_string(), "Current Status".to_string()],
        rows: vec![
            TableRow::new("Active Theme", &theme.name),
            TableRow::new("License Compliance", "SPDX Apache-2.0"),
            TableRow::new("Rust Standard", "Edition 2021 / rustfmt / clippy"),
            TableRow::new("Rendering Backend", backend),
        ],
    };

    let style = TableStyleConfig {
        title_level: 2,
        title_color: "title_1".to_string(),
        header_color: "title_0".to_string(),
        header_line: "thin".to_string(),
        border_color: "border".to_string(),
        top_border: "strong".to_string(),
        bottom_border: "strong".to_string(),
    };
    ui.table_with_style(&payload, &style);

    // 5. Horizontal Workflow Pipeline
    ui.flux_diagram(
        &["Discover", "Validate", "Build", "Audit", "Publish"],
        "Release Pipeline:",
    );

    // 6. Structured JSON Output
    ui.title("JSON Payload Inspection", 1);
    let meta = ShowcaseMeta {
        library: "kuatiar",
        version: "1.0.0",
        theme: &theme.name,
        rich_enabled: use_rich,
    };
    if ui.json_dump(&meta).is_err() {
        process::exit(1);
    }
}

fn main() {
    let plain = env::args().any(|arg| arg == "--plain");
    run_showcase(!plain);
}
