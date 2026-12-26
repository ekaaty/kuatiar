//! @file tests/widgets_progress.rs
//! @brief Tests for Progress variants (linear placement, capacity gauge, threshold bands, and live updates).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{plain_engine, rich_engine};
use kuatiar_cli::{PercentPlacement, Progress};
use kuatiar_protocols::SemanticToken;

#[test]
fn progress_linear_capacity_bands_and_live_updates() {
    let (mut ui, out, _) = plain_engine(60);

    ui.render(&Progress::capacity(50.0, 100.0, None).with_width(10));
    ui.render(&Progress::new(85.0, 100.0, Some("Disk")).with_thresholds(Some(70.0), Some(90.0)));
    ui.render(
        &Progress::new(50.0, 100.0, None)
            .with_width(12)
            .with_placement(PercentPlacement::Before)
            .with_embedded(true),
    );
    ui.render(
        &Progress::new(25.0, 100.0, None)
            .with_width(8)
            .with_placement(PercentPlacement::Hidden)
            .with_bands(&[(0.0, SemanticToken::Info), (50.0, SemanticToken::Warning)]),
    );

    let s = out.as_string();
    assert!(s.contains("━━━━━─────"));
    assert!(s.contains("Disk ━━━━━━━━━━━━━━━━━━━━────  85%"));
    assert!(s.contains(" 50% ━━━━━━──────"));

    let (mut live_ui, live_out, _) = rich_engine(60);
    live_ui.render(
        &Progress::new(40.0, 100.0, Some("Sync"))
            .with_width(10)
            .with_live(true),
    );
    live_ui.render(
        &Progress::new(100.0, 100.0, Some("Sync"))
            .with_width(10)
            .with_live(true),
    );
    let live_str = live_out.as_string();
    assert!(live_str.starts_with("\r\x1b[2K  Sync "));
    assert!(live_str.ends_with("100%\n"));
}
