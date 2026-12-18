//! @file kuatiar_test.rs
//! @brief Autonomous headless unit tests for ConsoleReporter, Theme, and widgets.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::fs;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use kuatiar::{ConsoleReporter, TableData, TableRow, Theme, ThemeError, MAX_THEME_BYTES};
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

#[test]
fn test_builtin_default_theme() {
    let def = Theme::builtin_default();
    assert_eq!(def.name, "Default");
    assert_eq!(def.get("title_0", ""), "#3daee9");
}

#[test]
fn test_theme_path_traversal_blocked() {
    let err = kuatiar::colorscheme::resolve_scheme("../secret").unwrap_err();
    assert!(matches!(err, ThemeError::InvalidName(_)));
}

#[test]
fn test_theme_max_bytes_limit() {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("oversized.colors");
    fs::write(&path, vec![b'a'; MAX_THEME_BYTES + 1]).expect("write oversized");

    let err = Theme::from_file(&path).unwrap_err();
    assert!(matches!(err, ThemeError::Oversized(_)));
}

#[test]
fn test_theme_from_custom_colors_file() {
    let dir = tempdir().expect("temp dir");
    let path = dir.path().join("Custom.colors");
    fs::write(
        &path,
        "[General]\nName=CustomScheme\n[Colors:View]\nForegroundPositive=10,200,30\n[Kuatiar:Styles]\nsuccess=italic\n",
    )
    .expect("write theme");

    let loaded = Theme::from_file(&path).expect("load custom .colors");
    assert_eq!(loaded.name, "CustomScheme");
    assert_eq!(loaded.get("success", ""), "#0ac81e");
}

#[test]
fn test_status_routing_stdout_and_stderr() {
    let out_buf = SharedBuffer::default();
    let err_buf = SharedBuffer::default();

    let mut ui = ConsoleReporter::new()
        .with_writers(out_buf.clone(), err_buf.clone())
        .with_rich(false)
        .with_width(60);

    ui.status("info", "informational message", 1);
    ui.status("error", "failure message", 1);

    assert!(out_buf.as_string().contains("▪ informational message"));
    assert!(err_buf.as_string().contains("✖ failure message"));
}

#[test]
fn test_headless_rendering_hierarchy_and_widgets() {
    let out_buf = SharedBuffer::default();
    let err_buf = SharedBuffer::default();

    let mut ui = ConsoleReporter::new()
        .with_writers(out_buf.clone(), err_buf)
        .with_rich(false)
        .with_width(50);

    ui.title("System Check", 0);
    ui.item("Step one", 1, false, None);
    ui.item("Sub-step", 1, true, None);
    ui.flux_diagram(&["Init", "Verify", "Done"], "Pipeline:");
    ui.table(&TableData {
        title: "Summary".to_string(),
        headers: vec!["Component".to_string(), "State".to_string()],
        rows: vec![TableRow::new("Kernel", "OK")],
    });

    let output = out_buf.as_string();
    for expected in [
        "❱❱❱ SYSTEM CHECK",
        "▫ Step one",
        "• Sub-step",
        "[ Init ] ➔ [ Verify ] ➔ [ Done ]",
        "Kernel",
    ] {
        assert!(
            output.contains(expected),
            "missing {expected:?} in:\n{output}"
        );
    }
}
