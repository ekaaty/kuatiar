//! @file tests/theme_and_style.rs
//! @brief Tests for `Theme`, `SemanticToken` resolution, ANSI width/wrapping, and grid primitives.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::fs;

use kuatiar_cli::{
    contrast_foreground, rgb_to_hex, strip_ansi, visible_width, wrap_visible, Cell, CellStyle,
    Line, LineSource, LineStyle, Span, SpanRole, SpanStyle, Surface, SurfaceSource, SurfaceStyle,
    TextAlign, Theme, ThemeError, MAX_THEME_BYTES,
};
use kuatiar_protocols::SemanticToken;
use tempfile::tempdir;

#[test]
fn theme_defaults_tint_and_security() {
    let def = Theme::builtin_default();
    assert_eq!(def.name, "Default");
    assert_eq!(def.get("title_0", ""), "#3daee9");
    assert_eq!(def.get("bg_normal", ""), "#232629");
    assert_eq!(def.get("bg_alt", ""), "#31363b");
    assert_eq!(def.get("nonexistent", "#123456"), "#123456");

    assert_eq!(def.tint_background("info", 0.0), "#232629");
    assert_eq!(def.tint_background("info", 1.0), "#1d99f3");
    let tinted = def.tint_background("info", 0.16);
    assert!(tinted.starts_with('#') && tinted.len() == 7);
    assert_ne!(tinted, "#232629");

    assert_eq!(contrast_foreground("#ffffff"), "#181a1c");
    assert_eq!(contrast_foreground("#27ae60"), "#181a1c");
    assert_eq!(contrast_foreground("#000000"), "#ffffff");
    assert_eq!(rgb_to_hex("10, 200, 30").as_deref(), Some("#0ac81e"));

    let err = kuatiar_cli::colorscheme::resolve_scheme("../secret").unwrap_err();
    assert!(matches!(err, ThemeError::InvalidName(_)));

    let dir = tempdir().expect("temp dir");
    let oversized = dir.path().join("oversized.colors");
    fs::write(&oversized, vec![b'a'; MAX_THEME_BYTES + 1]).expect("write oversized");
    assert!(matches!(
        Theme::from_file(&oversized).unwrap_err(),
        ThemeError::Oversized(_)
    ));

    let custom_path = dir.path().join("Custom.colors");
    fs::write(
        &custom_path,
        "[General]\nName=CustomScheme\n[Colors:View]\nForegroundPositive=10,200,30\nBackgroundNormal=16,18,20\n[Kuatiar:Styles]\nsuccess=italic\n",
    )
    .expect("write theme");
    let loaded = Theme::from_file(&custom_path).expect("load custom .colors");
    assert_eq!(loaded.name, "CustomScheme");
    assert_eq!(loaded.get("success", ""), "#0ac81e");
    assert_eq!(loaded.get("bg_normal", ""), "#101214");
}

#[test]
fn semantic_token_mapping_on_theme_cell_and_span() {
    let theme = Theme::builtin_default();
    assert_eq!(theme.color_for_token(SemanticToken::Success), "#27ae60");
    assert_eq!(theme.color_for_token(SemanticToken::Title0), "#3daee9");
    assert_eq!(
        theme.style_for_token(SemanticToken::Error),
        theme.resolve_style("error")
    );

    let cell_style = CellStyle::from_token(SemanticToken::Warning, false);
    assert_eq!(cell_style.fg.as_deref(), Some("warning"));
    assert_eq!(cell_style.bg, None);

    let pill_cell = CellStyle::from_token(SemanticToken::Success, true);
    assert_eq!(pill_cell.bg.as_deref(), Some("success"));
    assert!(pill_cell.bold);

    let span_style = SpanStyle::from_token(SemanticToken::Info);
    assert_eq!(span_style.role, SpanRole::Token("info".to_string()));
    let span = Span::from_token("Ready", SemanticToken::Success);
    assert_eq!(span.style.role, SpanRole::Token("success".to_string()));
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
fn primitives_cell_span_line_and_surface() {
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

    let mut line = Line::new(
        LineSource::Text("OK", CellStyle::default()),
        LineStyle::new(1, TextAlign::Center, Some(6), CellStyle::default()),
    );
    assert_eq!(line.render(&theme, false), "    OK  ");
    line.change(LineStyle::new(
        0,
        TextAlign::Right,
        Some(5),
        CellStyle::default(),
    ));
    assert_eq!(line.render(&theme, false), "   OK");

    let mut surface = Surface::new(
        SurfaceSource::WrappedText("Grid", 20),
        SurfaceStyle {
            width: Some(12),
            pad_left: 1,
            pad_right: 1,
            ..Default::default()
        },
    );
    let rendered = surface.render(&theme, false, 20);
    assert_eq!(rendered.len(), 1);
    assert_eq!(visible_width(&rendered[0]), 14);
    surface.change(SurfaceStyle {
        width: Some(16),
        pad_left: 2,
        pad_right: 2,
        ..Default::default()
    });
    assert_eq!(visible_width(&surface.render(&theme, false, 20)[0]), 18);
}
