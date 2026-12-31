//! @file tests/widgets_progress.rs
//! @brief Tests for Progress variants (linear placement, capacity gauge, threshold bands, and live updates).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{plain_engine, rich_engine};
use kuatiar_cli::{strip_ansi, PercentPlacement, Progress};
use kuatiar_protocols::SemanticType;

#[test]
fn progress_linear_capacity_bands_and_live_updates() {
    let (mut ui, out, _) = plain_engine(60);

    ui.render(&Progress::capacity(50.0, 100.0, None).with_width(10));
    ui.render(&Progress::capacity(40.0, 100.0, Some("Root Volume")).with_width(10));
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
            .with_bands(&[(0.0, SemanticType::Info), (50.0, SemanticType::Warning)]),
    );
    ui.render(&Progress::new(50.0, 100.0, Some("\x1b]2;evil\x07SafeLabel")).with_width(8));

    let s = out.as_string();
    assert!(s.contains("  ━━━━━─────\n"));
    assert!(s.contains("  Root Volume ━━━━──────\n"));
    assert!(s.contains("Disk ━━━━━━━━━━━━━━━━━━━━────  85%"));
    assert!(s.contains(" 50% ━━━━━━──────"));
    assert!(s.contains("SafeLabel"));
    assert!(!s.contains('\x1b'));
    assert!(!s.contains('\x07'));

    let (mut rich_ui, rich_out, _) = rich_engine(60);
    rich_ui.render(&Progress::capacity(40.0, 100.0, Some("Cache")).with_width(10));
    let rich_cap = rich_out.as_string();
    assert!(rich_cap.contains('\x1b'));
    assert_eq!(strip_ansi(&rich_cap), "  Cache ━━━━──────\n");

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
