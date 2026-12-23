//! @file kuatiar_test.rs
//! @brief Comprehensive headless unit tests for primitives, widgets, themes, and output modes.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::fs;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use kuatiar_cli::{
    contrast_foreground, rgb_to_hex, strip_ansi, visible_width, wrap_visible, Alert, AlertKind,
    BarDirection, BarOptions, BarStyle, Cell, CellStyle, ConsoleReporter, Line, LineSource,
    LineStyle, List, ListKind, OutputMode, PercentPlacement, Progress, ProgressOptions, Rule, Span,
    SpanRole, Surface, SurfaceSource, SurfaceStyle, Table, TableData, TableRow, TableStyleConfig,
    TextAlign, TextBox, TextBoxOptions, Theme, ThemeError, TitleOptions, MAX_THEME_BYTES,
    PROTOCOL_VERSION,
};
use serde::Serialize;
use serde_json::Value;
use tempfile::tempdir;

#[derive(Clone, Default)]
struct SharedBuffer(Arc<Mutex<Vec<u8>>>);

impl SharedBuffer {
    fn as_string(&self) -> String {
        let guard = self.0.lock().expect("buffer lock");
        String::from_utf8_lossy(&guard).into_owned()
    }
}

impl Write for SharedBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut guard = self.0.lock().expect("buffer lock");
        guard.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn plain_reporter(width: usize) -> (ConsoleReporter, SharedBuffer, SharedBuffer) {
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let ui = ConsoleReporter::new()
        .with_writers(out.clone(), err.clone())
        .with_rich(false)
        .with_width(width);
    (ui, out, err)
}

fn rich_reporter(width: usize) -> (ConsoleReporter, SharedBuffer, SharedBuffer) {
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let ui = ConsoleReporter::new()
        .with_writers(out.clone(), err.clone())
        .with_rich(true)
        .with_width(width);
    (ui, out, err)
}

fn json_reporter(width: usize) -> (ConsoleReporter, SharedBuffer, SharedBuffer) {
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let ui = ConsoleReporter::new()
        .with_writers(out.clone(), err.clone())
        .with_json(true)
        .with_width(width);
    (ui, out, err)
}

#[test]
fn test_theme_defaults_tint_and_security() {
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
fn test_ansi_width_strip_and_wrapping() {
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
fn test_primitives_cell_span_line_and_surface() {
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

#[test]
fn test_titles_rules_lists_and_status_routing() {
    let (mut ui, out, err) = plain_reporter(50);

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
    ui.item("Top bullet", 1, false, None);
    ui.item("Nested bullet", 1, true, None);
    ui.item("Flagged item", 1, false, Some("⚑"));
    ui.render(&List::new(&["First", "Second"], ListKind::Ordered, 1, None));

    ui.status("info", "Info on stdout", 1);
    ui.status("success", "Success on stdout", 1);
    ui.status("warning", "Warning on stdout", 1);
    ui.status("error", "Error on stderr", 1);
    ui.status("critical", "Critical on stderr", 1);

    let stdout_str = out.as_string();
    let stderr_str = err.as_string();

    for expected in [
        "❱❱❱ ROOT SECTION",
        "❱ Unruled Heading",
        "▫ Top bullet",
        "• Nested bullet",
        "⚑ Flagged item",
        "1. First",
        "2. Second",
        "▪ Info on stdout",
        "✔ Success on stdout",
        "✱ Warning on stdout",
    ] {
        assert!(
            stdout_str.contains(expected),
            "missing {expected:?} in stdout:\n{stdout_str}"
        );
    }

    assert!(stderr_str.contains("✖ Error on stderr"));
    assert!(stderr_str.contains("▲ Critical on stderr"));
}

#[test]
fn test_surfaces_textbox_codebox_blockquote_and_alerts() {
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
    rich_ui.alert(
        AlertKind::Warning,
        "Check disk space before upgrade.",
        false,
    );
    rich_ui.alert(AlertKind::Tip, "Inline tip message.", true);

    let out = rich_out.as_string();
    assert!(out.contains("rust"));
    assert!(out.contains("1 │ ") && out.contains("fn main() {}"));
    assert!(out.contains("Quoted architectural note."));
    assert!(out.contains("WARNING"));
    assert!(out.contains("TIP"));

    // Verify rich ANSI styling is preserved inside Surface-backed Alert and CodeBox headers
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
    plain_ui.render(&Alert::new(AlertKind::Note, "Plain alert", true));
    let plain_str = plain_out.as_string();
    assert!(plain_str.contains("Plain box"));
    assert!(plain_str.contains("[NOTE] Plain alert"));
    assert!(!plain_str.contains('\x1b'));
}

#[test]
fn test_pills_flux_bars_and_progress_modes() {
    let (mut ui, out, _) = plain_reporter(60);

    ui.label("BETA", "info");
    ui.badge("✔", "READY", "success");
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
    assert!(s.contains("[ BETA ]"));
    assert!(s.contains("[ ✔ READY ]"));
    assert!(s.contains("[ Init ] ➔ [ Verify ] ➔ [ Done ]"));
    assert!(s.contains("█████     "));
    assert!(s.contains("Disk [████████████████████▌   ]  85%"));
    assert!(s.contains("50%"));
}

#[test]
fn test_table_rich_and_plain_ansi_sanitization() {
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

#[test]
fn test_json_mode_and_jsonl_protocol_events() {
    #[derive(Serialize)]
    struct Payload<'a> {
        component: &'a str,
        ok: bool,
    }

    assert_eq!(OutputMode::parse("RICH"), OutputMode::Rich);
    assert_eq!(OutputMode::parse("text"), OutputMode::Plain);
    assert_eq!(OutputMode::parse("jsonl"), OutputMode::Json);
    assert_eq!(OutputMode::parse("unknown"), OutputMode::Auto);

    let (mut ui, out, _) = json_reporter(80);
    ui.title("Build", 0);
    ui.status("error", "Boom", 1);
    ui.item("Task", 1, false, None);
    ui.label("TAG", "info");
    ui.badge("✔", "OK", "success");
    ui.flux_diagram(&["A", "B"], "Flow");
    ui.textbox("Box");
    ui.codebox("let x = 1;", Some("rust"), false);
    ui.blockquote("Quote", 1);
    ui.alert(AlertKind::Caution, "Danger", true);
    ui.bar(10, BarStyle::Strong, "info");
    ui.progress(40.0, 100.0, Some("Load"));
    ui.render(&Rule::new(1, None, None, None));
    ui.table(&TableData {
        title: "T".into(),
        headers: vec!["K".into()],
        rows: vec![TableRow::from_cols(["V"])],
    });
    ui.json_dump(&Payload {
        component: "core",
        ok: true,
    })
    .expect("json dump");

    let lines: Vec<Value> = out
        .as_string()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).expect("valid JSONL line"))
        .collect();

    assert_eq!(lines.len(), 15);
    for ev in &lines {
        assert_eq!(ev["version"], PROTOCOL_VERSION);
        assert!(ev["event"].is_string());
    }
    assert_eq!(lines[0]["event"], "title");
    assert_eq!(lines[1]["event"], "status");
    assert_eq!(lines[1]["stderr"], true);
    assert_eq!(lines[9]["event"], "alert");
    assert_eq!(lines[9]["kind"], "caution");
    assert_eq!(lines[14]["event"], "json");
    assert_eq!(lines[14]["component"], "core");
}
