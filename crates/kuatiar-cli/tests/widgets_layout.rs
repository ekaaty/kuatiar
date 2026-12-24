//! @file tests/widgets_layout.rs
//! @brief Tests for `Title`, `Rule`, `TextBox`, `CodeBox`, `Blockquote`, `Bar`, `Progress`, `Flux`, and `Table`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{plain_reporter, rich_reporter};
use kuatiar_cli::{
    visible_width, BarDirection, BarOptions, BarStyle, PercentPlacement, Progress, ProgressOptions,
    Table, TableData, TableRow, TableStyleConfig, TextBox, TextBoxOptions, TitleOptions,
};

#[test]
fn titles_and_rules_render_hierarchy() {
    let (mut ui, out, _) = plain_reporter(50);

    ui.title("Root Section", 0);
    ui.title_with_options(
        "Unruled Heading",
        2,
        TitleOptions {
            no_rule_after: true,
            uppercase: false,
            ..Default::default()
        },
    );
    ui.line(1, None, Some("dashed"), Some("thin"));

    let stdout_str = out.as_string();
    assert!(stdout_str.contains("❱❱❱ ROOT SECTION"));
    assert!(stdout_str.contains("❱ Unruled Heading"));
    assert!(stdout_str.contains("╌"));
}

#[test]
fn surfaces_textbox_codebox_and_blockquote() {
    let (mut rich_ui, rich_out, _) = rich_reporter(48);

    rich_ui.textbox_with_options(
        "Wrapped rectangular container content",
        &TextBoxOptions {
            level: 1,
            width: Some(30),
            bg_token: Some("info"),
            tint_alpha: Some(0.16),
            ..Default::default()
        },
    );
    rich_ui.codebox("fn main() {}\nlet x = 1;", Some("rust"), true);
    rich_ui.blockquote("Quoted architectural note.", 1);

    let out = rich_out.as_string();
    assert!(out.contains("rust"));
    assert!(out.contains("1 │ ") && out.contains("fn main() {}"));
    assert!(out.contains("Quoted architectural note."));

    let rust_line = out
        .lines()
        .find(|l| l.contains("rust"))
        .expect("rust header");
    assert!(rust_line.contains("\x1b["));

    for line in out
        .lines()
        .filter(|l| l.contains("Wrapped") || l.contains("rectangular"))
    {
        assert_eq!(visible_width(line), 32);
    }

    let (mut plain_ui, plain_out, _) = plain_reporter(48);
    plain_ui.render(&TextBox::new("Plain box", TextBoxOptions::default()));
    let plain_str = plain_out.as_string();
    assert!(plain_str.contains("Plain box"));
    assert!(!plain_str.contains('\x1b'));
}

#[test]
fn flux_bars_and_progress_modes() {
    let (mut ui, out, _) = plain_reporter(60);

    ui.flux_diagram(&["Init", "Verify", "Done"], "Pipeline:");

    ui.bar_with_options(&BarOptions {
        direction: BarDirection::Horizontal,
        style: BarStyle::Fractional,
        length: 10,
        fill_ratio: 0.5,
        ..Default::default()
    });
    ui.bar_with_options(&BarOptions {
        direction: BarDirection::Vertical,
        style: BarStyle::Strong,
        length: 3,
        fill_ratio: 0.67,
        ..Default::default()
    });

    ui.progress_with_options(
        85.0,
        &ProgressOptions {
            max: 100.0,
            label: Some("Disk"),
            soft_threshold: Some(70.0),
            hard_threshold: Some(90.0),
            ..Default::default()
        },
    );
    ui.render(&Progress::new(
        50.0,
        ProgressOptions {
            width: 12,
            percent_placement: PercentPlacement::Inside,
            embedded: true,
            ..Default::default()
        },
    ));
    ui.render(&Progress::new(
        25.0,
        ProgressOptions {
            width: 8,
            percent_placement: PercentPlacement::Hidden,
            thresholds: &[(0.0, "info"), (50.0, "warning")],
            ..Default::default()
        },
    ));

    let s = out.as_string();
    assert!(s.contains("[ Init ] ➔ [ Verify ] ➔ [ Done ]"));
    assert!(s.contains("█████     "));
    assert!(s.contains("Disk [████████████████████▌   ]  85%"));
    assert!(s.contains("50%"));
}

#[test]
fn table_rich_and_plain_ansi_sanitization() {
    let data = TableData {
        title: "Services".to_string(),
        headers: vec!["Service".to_string(), "State".to_string()],
        rows: vec![
            TableRow::new("sshd", "\x1b[1;32mactive\x1b[0m"),
            TableRow::new("firewalld", "active"),
        ],
    };

    let (mut rich_ui, rich_out, _) = rich_reporter(60);
    rich_ui.render(&Table::new(&data, TableStyleConfig::default()));
    let rich_lines: Vec<String> = rich_out
        .as_string()
        .lines()
        .filter(|l| l.contains("active"))
        .map(ToString::to_string)
        .collect();
    assert_eq!(rich_lines.len(), 2);
    assert_eq!(visible_width(&rich_lines[0]), visible_width(&rich_lines[1]));

    let (mut plain_ui, plain_out, _) = plain_reporter(60);
    plain_ui.table(&data);
    let plain_str = plain_out.as_string();
    assert!(plain_str.contains("SERVICE"));
    assert!(plain_str.contains("active"));
    assert!(!plain_str.contains('\x1b'));
}
