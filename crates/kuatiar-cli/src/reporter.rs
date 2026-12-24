//! @file reporter.rs
//! @brief Generic `Reporter` and `Widget` contracts plus `ConsoleReporter` terminal implementation.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;
use std::io::{self, IsTerminal, Write};

use serde::Serialize;
use terminal_size::{terminal_size, Width};

use crate::primitives::{CellStyle, Line, LineSource, LineStyle};
use crate::protocol::OutputMode;
use crate::theme::Theme;
use crate::widgets::{
    Alert, AlertKind, Bar, BarOptions, BarStyle, Blockquote, CodeBox, CodeBoxOptions, Flux,
    JsonDump, ListItem, ListMarker, Pill, Progress, ProgressOptions, Rule, Table, TableData,
    TableStyleConfig, TextBox, TextBoxOptions, Title, TitleOptions,
};

use kuatiar_protocols::outputs::v1::{OutputDTO, OutputEnvelope};

pub trait Widget {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized));
}

pub trait Reporter {
    fn theme(&self) -> &Theme;
    fn is_rich(&self) -> bool;
    fn is_json(&self) -> bool;
    fn terminal_width(&self, level: usize) -> usize;
    fn write_stdout(&mut self, text: &str);
    fn write_stdout_raw(&mut self, text: &str);
    fn write_stderr(&mut self, text: &str);
    fn write_stderr_raw(&mut self, text: &str);
    fn flush(&mut self) {}

    fn render<W: Widget + ?Sized>(&mut self, widget: &W) {
        widget.render(self);
    }

    fn color(&self, text: &str, token: &str) -> String {
        Line::new(
            LineSource::Text(text, CellStyle::new(token, false)),
            LineStyle::default(),
        )
        .render(self.theme(), self.is_rich())
    }

    fn bold(&self, text: &str, token: &str) -> String {
        let mut style = CellStyle::new(token, false);
        style.bold = true;
        Line::new(LineSource::Text(text, style), LineStyle::default())
            .render(self.theme(), self.is_rich())
    }

    fn format_message(&self, msg: &str, level: usize, color_token: &str) -> String {
        let cleaned = color_token.trim();
        let line_style = LineStyle {
            indent: level,
            ..Default::default()
        };
        if !self.is_rich() || cleaned.is_empty() || cleaned.eq_ignore_ascii_case("none") {
            let indent = "  ".repeat(level);
            return format!("{indent}{msg}");
        }

        let cell_style = CellStyle::new(cleaned, false);
        let styled_lines: Vec<String> = msg
            .split('\n')
            .enumerate()
            .map(|(i, line)| {
                let st = if i == 0 {
                    line_style.clone()
                } else {
                    LineStyle::default()
                };
                Line::new(LineSource::Text(line, cell_style.clone()), st).render(self.theme(), true)
            })
            .collect();

        styled_lines.join("\n")
    }

    /// Serializes a versioned `kuatiar.outputs.v1` `OutputEnvelope` as a single JSONL line.
    fn emit_envelope(&mut self, envelope: &OutputEnvelope) {
        if let Ok(serialized) = serde_json::to_string(envelope) {
            self.write_stdout(&serialized);
        }
    }

    /// Wraps an `OutputDTO` in a default `OutputEnvelope` and emits it as JSONL.
    fn emit_output(&mut self, payload: impl Into<OutputDTO>) {
        self.emit_envelope(&OutputEnvelope::new(payload));
    }
}

pub struct ConsoleReporter {
    pub theme: Theme,
    pub(crate) stdout: Box<dyn Write>,
    pub(crate) stderr: Box<dyn Write>,
    pub(crate) use_rich: bool,
    pub(crate) json_mode: bool,
    pub(crate) fixed_width: Option<usize>,
}

impl Default for ConsoleReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl ConsoleReporter {
    #[must_use]
    pub fn new() -> Self {
        let mode = OutputMode::from_env();
        let no_color = env::var_os("NO_COLOR").is_some();
        let is_tty = io::stdout().is_terminal();

        let (use_rich, json_mode) = match mode {
            OutputMode::Json => (false, true),
            OutputMode::Plain => (false, false),
            OutputMode::Rich => (true, false),
            OutputMode::Auto => (!no_color && is_tty, false),
        };

        Self {
            theme: Theme::default_theme(),
            stdout: Box::new(io::stdout()),
            stderr: Box::new(io::stderr()),
            use_rich,
            json_mode,
            fixed_width: None,
        }
    }

    #[must_use]
    pub fn is_rich(&self) -> bool {
        self.use_rich
    }

    #[must_use]
    pub fn is_json(&self) -> bool {
        self.json_mode
    }

    #[must_use]
    pub fn color(&self, text: &str, token: &str) -> String {
        Reporter::color(self, text, token)
    }

    #[must_use]
    pub fn bold(&self, text: &str, token: &str) -> String {
        Reporter::bold(self, text, token)
    }

    #[must_use]
    pub fn format_message(&self, msg: &str, level: usize, color_token: &str) -> String {
        Reporter::format_message(self, msg, level, color_token)
    }

    pub fn write_stdout(&mut self, text: &str) {
        Reporter::write_stdout(self, text);
    }

    pub fn write_stdout_raw(&mut self, text: &str) {
        Reporter::write_stdout_raw(self, text);
    }

    pub fn write_stderr(&mut self, text: &str) {
        Reporter::write_stderr(self, text);
    }

    pub fn write_stderr_raw(&mut self, text: &str) {
        Reporter::write_stderr_raw(self, text);
    }

    pub fn flush(&mut self) {
        Reporter::flush(self);
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    #[must_use]
    pub fn terminal_width(&self, level: usize) -> usize {
        Reporter::terminal_width(self, level)
    }

    pub fn render<W: Widget + ?Sized>(&mut self, widget: &W) {
        Reporter::render(self, widget);
    }

    pub fn line(
        &mut self,
        level: isize,
        color_token: Option<&str>,
        line_type: Option<&str>,
        style: Option<&str>,
    ) {
        self.render(&Rule::new(level, color_token, line_type, style));
    }

    pub fn title(&mut self, text: &str, level: isize) {
        self.render(&Title::new(text, level, TitleOptions::default()));
    }

    pub fn title_with_options(&mut self, text: &str, level: isize, opts: TitleOptions<'_>) {
        self.render(&Title::new(text, level, opts));
    }

    pub fn item(&mut self, msg: &str, level: usize, nested: bool, custom_symbol: Option<&str>) {
        self.render(&ListItem::new(
            msg,
            level,
            ListMarker::Bullet {
                nested,
                custom: custom_symbol,
            },
        ));
    }

    pub fn status(&mut self, level_type: &str, msg: &str, indent_level: usize) {
        self.render(&ListItem::new(
            msg,
            indent_level,
            ListMarker::Status(level_type),
        ));
    }

    pub fn label(&mut self, text: &str, bg_token: &str) {
        self.render(&Pill::new(text, None, bg_token));
    }

    pub fn badge(&mut self, icon: &str, text: &str, bg_token: &str) {
        self.render(&Pill::new(text, Some(icon), bg_token));
    }

    pub fn flux_diagram(&mut self, steps: &[impl AsRef<str>], label: &str) {
        self.render(&Flux::new(steps, label));
    }

    pub fn textbox(&mut self, content: &str) {
        self.render(&TextBox::new(content, TextBoxOptions::default()));
    }

    pub fn textbox_with_options(&mut self, content: &str, opts: &TextBoxOptions<'_>) {
        self.render(&TextBox::new(content, opts.clone()));
    }

    pub fn codebox(&mut self, code: &str, language: Option<&str>, line_numbers: bool) {
        self.render(&CodeBox::new(
            code,
            CodeBoxOptions {
                language,
                line_numbers,
                ..Default::default()
            },
        ));
    }

    pub fn codebox_with_options(&mut self, code: &str, opts: &CodeBoxOptions<'_>) {
        self.render(&CodeBox::new(code, opts.clone()));
    }

    pub fn blockquote(&mut self, text: &str, level: usize) {
        self.render(&Blockquote::new(text, level));
    }

    pub fn alert(&mut self, kind: AlertKind, text: &str, compact: bool) {
        self.render(&Alert::new(kind, text, compact));
    }

    pub fn bar(&mut self, length: usize, style: BarStyle, color_token: &str) {
        self.render(&Bar::new(BarOptions {
            length,
            style,
            color_token,
            ..Default::default()
        }));
    }

    pub fn bar_with_options(&mut self, opts: &BarOptions<'_>) {
        self.render(&Bar::new(opts.clone()));
    }

    pub fn progress(&mut self, value: f64, max: f64, label: Option<&str>) {
        self.render(&Progress::new(
            value,
            ProgressOptions {
                max,
                label,
                ..Default::default()
            },
        ));
    }

    pub fn progress_with_options(&mut self, value: f64, opts: &ProgressOptions<'_>) {
        self.render(&Progress::new(value, opts.clone()));
    }

    pub fn table(&mut self, data: &TableData) {
        self.render(&Table::new(data, TableStyleConfig::default()));
    }

    pub fn table_with_style(&mut self, data: &TableData, cfg: &TableStyleConfig) {
        self.render(&Table::new(data, cfg.clone()));
    }

    pub fn json_dump<T: Serialize>(&mut self, payload: &T) -> io::Result<()> {
        JsonDump::new(payload).try_render(self)
    }
}

impl Reporter for ConsoleReporter {
    fn theme(&self) -> &Theme {
        &self.theme
    }

    fn is_rich(&self) -> bool {
        self.use_rich
    }

    fn is_json(&self) -> bool {
        self.json_mode
    }

    fn terminal_width(&self, level: usize) -> usize {
        let columns = self.fixed_width.unwrap_or_else(|| {
            terminal_size()
                .map(|(Width(w), _)| w as usize)
                .filter(|&w| w > 0)
                .unwrap_or(80)
        });
        columns.saturating_sub(level * 2 + 4).max(10)
    }

    fn write_stdout(&mut self, text: &str) {
        let _ = writeln!(self.stdout, "{text}");
    }

    fn write_stdout_raw(&mut self, text: &str) {
        let _ = write!(self.stdout, "{text}");
    }

    fn write_stderr(&mut self, text: &str) {
        let _ = writeln!(self.stderr, "{text}");
    }

    fn write_stderr_raw(&mut self, text: &str) {
        let _ = write!(self.stderr, "{text}");
    }

    fn flush(&mut self) {
        let _ = self.stdout.flush();
        let _ = self.stderr.flush();
    }
}
