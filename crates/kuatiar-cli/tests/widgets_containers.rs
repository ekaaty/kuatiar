//! @file tests/widgets_containers.rs
//! @brief Tests for Text, Code, Quote, and Table.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod common;

use common::{plain_engine, rich_engine};
use kuatiar_cli::{visible_width, BoxStyle, Code, Quote, RowStyle, Table, TableStyleConfig, Text};
use kuatiar_protocols::outputs::v1::{ColAlign, ColumnSpec};

#[test]
fn text_headings_rules_body_and_caption_render_hierarchy() {
    let (mut ui, out, _) = plain_engine(50);

    ui.render(&Text::title("Root Section", 0));
    ui.render(&Text::subtitle("Unruled Heading", 2));
    ui.render(&Text::rule(1, None).with_rule_styles(Some("dashed"), Some("thin")));
    ui.render(&Text::body("Primary body paragraph.", 1));
    ui.render(&Text::caption("Secondary microcopy hint.", 1));

    let stdout_str = out.as_string();
    assert!(stdout_str.contains("❱❱❱ ROOT SECTION"));
    assert!(stdout_str.contains("❱ Unruled Heading"));
    assert!(stdout_str.contains("╌"));
    assert!(stdout_str.contains("Primary body paragraph."));
    assert!(stdout_str.contains("Secondary microcopy hint."));
}

#[test]
fn boxed_text_code_and_quote_containers() {
    let (mut rich_ui, rich_out, _) = rich_engine(48);

    rich_ui.render(&Text::boxed(
        "Wrapped rectangular container content",
        BoxStyle {
            width: Some(30),
            bg_token: Some("info".to_string()),
            tint_alpha: Some(0.16),
            row: RowStyle {
                indent: 1,
                ..Default::default()
            },
            ..Default::default()
        },
    ));
    rich_ui.render(
        &Code::new("fn main() {}\nlet x = 1;")
            .with_language(Some("rust"))
            .with_line_numbers(true),
    );
    rich_ui.render(&Quote::new("Quoted architectural note.", 1).with_citation("Dijkstra"));

    let out = rich_out.as_string();
    assert!(out.contains("rust"));
    assert!(out.contains("1 │ ") && out.contains("fn main() {}"));
    assert!(out.contains("Quoted architectural note."));
    assert!(out.contains("— Dijkstra"));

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

    let (mut narrow_ui, narrow_out, _) = rich_engine(20);
    narrow_ui.render(
        &Code::new("x")
            .with_language(Some("typescript-react"))
            .with_width(Some(12)),
    );
    for line in narrow_out.as_string().lines() {
        assert_eq!(visible_width(line), 14);
    }

    let (mut plain_ui, plain_out, _) = plain_engine(48);
    plain_ui.render(&Text::boxed("Plain box", BoxStyle::default()));
    let plain_str = plain_out.as_string();
    assert!(plain_str.contains("Plain box"));
    assert!(!plain_str.contains('\x1b'));
}

#[test]
fn table_alignment_with_ansi_preserves_visible_column_widths() {
    let (mut ui, out, _) = rich_engine(60);
    let headers = [
        ColumnSpec {
            label: "Key".to_string(),
            align: ColAlign::Left,
        },
        ColumnSpec {
            label: "Count".to_string(),
            align: ColAlign::Right,
        },
        ColumnSpec {
            label: "State".to_string(),
            align: ColAlign::Center,
        },
    ];
    let rows = vec![
        vec![
            "alpha".to_string(),
            "7".to_string(),
            "\x1b[1;32mok\x1b[0m".to_string(),
        ],
        vec![
            "beta".to_string(),
            "1234".to_string(),
            "\x1b[1;31mfail\x1b[0m".to_string(),
        ],
    ];

    ui.render(&Table::new("Aligned", &headers, &rows));

    let data_lines: Vec<String> = out
        .as_string()
        .lines()
        .filter(|l| l.contains("alpha") || l.contains("beta"))
        .map(ToString::to_string)
        .collect();

    assert_eq!(data_lines.len(), 2);
    assert_eq!(visible_width(&data_lines[0]), visible_width(&data_lines[1]));
}

#[test]
fn table_rich_and_plain_ansi_sanitization() {
    let headers = [
        ColumnSpec {
            label: "Service".to_string(),
            align: ColAlign::Left,
        },
        ColumnSpec {
            label: "State".to_string(),
            align: ColAlign::Left,
        },
    ];
    let rows = vec![
        vec!["sshd".to_string(), "\x1b[1;32mactive\x1b[0m".to_string()],
        vec!["firewalld".to_string(), "active".to_string()],
    ];

    let (mut rich_ui, rich_out, _) = rich_engine(60);
    rich_ui
        .render(&Table::new("Services", &headers, &rows).with_style(TableStyleConfig::default()));
    let rich_lines: Vec<String> = rich_out
        .as_string()
        .lines()
        .filter(|l| l.contains("active"))
        .map(ToString::to_string)
        .collect();
    assert_eq!(rich_lines.len(), 2);
    assert_eq!(visible_width(&rich_lines[0]), visible_width(&rich_lines[1]));

    let (mut plain_ui, plain_out, _) = plain_engine(60);
    plain_ui.render(&Table::new("Services", &headers, &rows));
    let plain_str = plain_out.as_string();
    assert!(plain_str.contains("SERVICE"));
    assert!(plain_str.contains("active"));
    assert!(!plain_str.contains('\x1b'));
}
