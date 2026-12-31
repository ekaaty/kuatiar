//! @file tests/theme_primitives.rs
//! @brief Tests for Theme, SymbolSet, KuatiarConfig, PlasmaThemeImporter, terminal contrast, and grid primitives.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::fs;

use kuatiar_cli::theme::importers::plasma::PlasmaThemeImporter;
use kuatiar_cli::theme::store;
use kuatiar_cli::{
    contrast_foreground, is_ansi_color_name, is_light_hex, is_valid_color_spec, rgb_to_hex,
    strip_ansi, visible_width, wrap_visible, Box, BoxSource, BoxStyle, Cell, CellStyle,
    KuatiarConfig, Row, RowSource, RowStyle, Span, SpanRole, SpanStyle, SymbolSet,
    TerminalBackground, TextAlign, Theme, ThemeError, MAX_THEME_BYTES,
};
use kuatiar_protocols::SemanticType;
use tempfile::tempdir;

#[test]
fn theme_defaults_symbols_config_and_security() {
    let mut def = Theme::builtin_default();
    assert_eq!(def.name, "Default");
    assert_eq!(def.get("title_0", ""), "#3daee9");
    assert_eq!(def.get("bg_normal", ""), "#232629");
    assert_eq!(def.symbols.title_indicator(0), "❱❱❱");

    assert_eq!(def.tint_background("info", 0.0), "#232629");
    assert_eq!(def.tint_background("info", 1.0), "#1d99f3");

    assert_eq!(contrast_foreground("#ffffff"), "#181a1c");
    assert_eq!(contrast_foreground("#000000"), "#ffffff");
    assert!(is_light_hex("#eff0f1"));
    assert!(!is_light_hex("#232629"));
    assert_eq!(rgb_to_hex("10, 200, 30").as_deref(), Some("#0ac81e"));

    assert_eq!(
        TerminalBackground::from_colorfgbg("0;15"),
        Some(TerminalBackground::Light)
    );
    assert_eq!(
        TerminalBackground::from_colorfgbg("15;0"),
        Some(TerminalBackground::Dark)
    );

    // Light theme foreground adapts automatically when terminal is dark
    def.colors
        .insert("default".to_string(), "#181a1c".to_string());
    def.adapt_to_terminal(TerminalBackground::Dark);
    assert_eq!(def.get("default", ""), "#fcfcfc");

    let cfg = KuatiarConfig::from_ini_str("[Theme]\nActive=BreezeDark\n");
    assert_eq!(cfg.active_theme, "BreezeDark");

    let err = store::resolve_theme("../secret", &SymbolSet::default()).unwrap_err();
    assert!(matches!(err, ThemeError::InvalidName(_)));

    let dir = tempdir().expect("temp dir");
    let oversized = dir.path().join("oversized.theme");
    fs::write(&oversized, vec![b'a'; MAX_THEME_BYTES + 1]).expect("write oversized");
    assert!(matches!(
        Theme::from_file(&oversized).unwrap_err(),
        ThemeError::Oversized(_)
    ));

    #[cfg(unix)]
    {
        let fifo = dir.path().join("trap.theme");
        let status = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo");
        if status.success() {
            assert!(matches!(
                Theme::from_file(&fifo).unwrap_err(),
                ThemeError::Io { .. }
            ));
        }
    }

    // Unified Kuatiar theme with custom [Symbols] and safe fallback for notice/hint
    let custom_path = dir.path().join("Markdown.theme");
    fs::write(
        &custom_path,
        "[General]\nName=MarkdownTheme\n[Colors]\nsuccess=#0ac81e\n[Symbols]\ntitle_0=#\ntitle_1=##\n",
    )
    .expect("write theme");
    let loaded = Theme::from_file(&custom_path).expect("load unified .theme");
    assert_eq!(loaded.name, "MarkdownTheme");
    assert_eq!(loaded.get("success", ""), "#0ac81e");
    assert_eq!(loaded.get("notice", ""), "#1abc9c");
    assert_eq!(loaded.get("hint", ""), "#5c7cfa");
    assert_eq!(loaded.symbols.title_indicator(0), "#");
    assert_eq!(loaded.symbols.title_indicator(1), "##");

    // KDE Plasma importer parses color-schemes/*.colors cleanly
    let plasma = PlasmaThemeImporter::parse_plasma_colors(
        "[General]\nName=PlasmaTest\n[Colors:View]\nForegroundPositive=10,200,30\nBackgroundNormal=16,18,20\n",
        "PlasmaTest",
    );
    assert_eq!(plasma.name, "PlasmaTest");
    assert_eq!(plasma.get("success", ""), "#0ac81e");
    assert_eq!(plasma.get("bg_normal", ""), "#101214");
}

#[test]
fn semantic_type_and_ansi_color_separation() {
    let theme = Theme::builtin_default();
    assert_eq!(theme.color_for_type(SemanticType::Notice), "#1abc9c");
    assert_eq!(theme.color_for_type(SemanticType::Info), "#1d99f3");
    assert_eq!(theme.color_for_type(SemanticType::Hint), "#5c7cfa");
    assert_eq!(theme.styles.get("notice").map(String::as_str), Some("none"));
    assert_eq!(theme.styles.get("hint").map(String::as_str), Some("none"));
    assert_eq!(theme.color_for_type(SemanticType::Success), "#27ae60");
    assert_eq!(
        theme.style_for_type(SemanticType::Error),
        theme.resolve_style("error")
    );

    // Theme palette must not shadow terminal ANSI colors
    assert!(!theme.colors.contains_key("red"));
    assert!(!theme.colors.contains_key("blue"));
    assert!(is_ansi_color_name("red"));
    assert!(is_ansi_color_name("bright_blue"));
    assert!(is_valid_color_spec("title_0"));
    assert!(is_valid_color_spec("highlight"));
    assert!(is_valid_color_spec("red"));
    assert!(is_valid_color_spec("#ff8800"));
    assert!(!is_valid_color_spec("not_a_color"));

    let cell_style = CellStyle::from_type(SemanticType::Warning, false);
    assert_eq!(cell_style.fg.as_deref(), Some("warning"));

    let pill_cell = CellStyle::from_type(SemanticType::Success, true);
    assert_eq!(pill_cell.bg.as_deref(), Some("success"));
    assert!(pill_cell.bold);

    let span_style = SpanStyle::from_type(SemanticType::Info);
    assert_eq!(span_style.role, SpanRole::Token("info".to_string()));
    let span = Span::from_type("Ready", SemanticType::Success);
    assert_eq!(span.render(&theme, false), "Ready");
}

#[test]
fn ansi_width_strip_and_wrapping() {
    let esc = '\x1b';
    let bel = '\x07';
    let uri = "file:///docs";
    let osc_st = format!("{esc}]8;;{uri}{esc}\\Docs{esc}]8;;{esc}\\");
    let osc_bel = format!("{esc}]8;;{uri}{bel}Docs{esc}]8;;{bel}");

    assert_eq!(strip_ansi("\x1b[1;32mactive\x1b[0m"), "active");
    assert_eq!(strip_ansi(&osc_st), "Docs");
    assert_eq!(strip_ansi(&osc_bel), "Docs");

    assert_eq!(visible_width("\x1b[1;32mactive\x1b[0m"), 6);
    assert_eq!(visible_width(&osc_st), 4);
    assert_eq!(visible_width(&osc_bel), 4);
    assert_eq!(visible_width("✔ OK"), 4);
    assert_eq!(visible_width("漢字"), 4);
    assert_eq!(visible_width("a\u{009b}b"), 2);

    let styled = "\x1b[1;32mabcdefghij\x1b[0m";
    let wrapped = wrap_visible(styled, 4);
    assert_eq!(wrapped.len(), 3);
    assert_eq!(visible_width(&wrapped[0]), 4);
    assert_eq!(visible_width(&wrapped[1]), 4);
    assert_eq!(visible_width(&wrapped[2]), 2);
    assert!(wrapped[0].ends_with("\x1b[0m"));
    assert!(wrapped[1].starts_with("\x1b[1;32m"));
}

#[test]
fn primitives_cell_span_row_and_box() {
    let theme = Theme::builtin_default();

    let mut cell = Cell::new('A', CellStyle::new("info", false));
    assert_eq!(cell.width, 1);
    cell.change(CellStyle::new("success", false));
    assert_eq!(cell.style.fg.as_deref(), Some("success"));

    let mut span = Span::new("Ctrl+C", SpanRole::Kbd);
    assert_eq!(span.render(&theme, false), "[Ctrl+C]");
    assert_eq!(span.visible_width(&theme, true), 8);
    span.change(SpanRole::Code);
    assert_eq!(span.render(&theme, false), "`Ctrl+C`");

    let link_span = Span::new("Docs", SpanRole::Link("file:///docs".into()));
    let rich_link = link_span.render(&theme, true);
    assert!(rich_link.contains("\x1b]8;;file:///docs\x1b\\"));
    assert_eq!(visible_width(&rich_link), 4);

    let mut row = Row::new(
        RowSource::Text("OK", CellStyle::default()),
        RowStyle::new(1, TextAlign::Center, Some(6), CellStyle::default()),
    );
    assert_eq!(row.render(&theme, false), "    OK  ");
    row.change(RowStyle::new(
        0,
        TextAlign::Right,
        Some(5),
        CellStyle::default(),
    ));
    assert_eq!(row.render(&theme, false), "   OK");

    let mut container = Box::new(
        BoxSource::WrappedText("Grid", 20),
        BoxStyle {
            width: Some(12),
            pad_left: 1,
            pad_right: 1,
            ..Default::default()
        },
    );
    let rendered = container.render(&theme, false, 20);
    assert_eq!(rendered.len(), 1);
    assert_eq!(visible_width(&rendered[0]), 14);
    container.change(BoxStyle {
        width: Some(16),
        pad_left: 2,
        pad_right: 2,
        ..Default::default()
    });
    assert_eq!(visible_width(&container.render(&theme, false, 20)[0]), 18);
}
