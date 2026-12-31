//! @file engine/runner.rs
//! @brief Terminal rendering execution engine (`ReportEngine`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io::Write;

use kuatiar_protocols::outputs::v1::{OutputDTO, OutputEnvelope};
use terminal_size::{terminal_size, Width};

use crate::engine::options::ReportOptions;
use crate::engine::{Reporter, Widget};
use crate::theme::Theme;

pub struct ReportEngine {
    pub theme: Theme,
    stdout: std::boxed::Box<dyn Write>,
    stderr: std::boxed::Box<dyn Write>,
    use_rich: bool,
    json_mode: bool,
    fixed_width: Option<usize>,
}

impl Default for ReportEngine {
    fn default() -> Self {
        Self::new(ReportOptions::default())
    }
}

impl ReportEngine {
    #[must_use]
    pub fn new(options: ReportOptions) -> Self {
        let (use_rich, json_mode) = options.resolve_flags();
        let (theme, stdout, stderr, fixed_width) = options.into_parts(json_mode);
        Self {
            theme,
            stdout,
            stderr,
            use_rich,
            json_mode,
            fixed_width,
        }
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn render<W: Widget + ?Sized>(&mut self, widget: &W) {
        Reporter::render(self, widget);
    }

    pub fn emit_envelope(&mut self, envelope: &OutputEnvelope) {
        Reporter::emit_envelope(self, envelope);
    }

    pub fn emit_output(&mut self, payload: impl Into<OutputDTO>) {
        Reporter::emit_output(self, payload);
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

    #[must_use]
    pub fn terminal_width(&self, level: usize) -> usize {
        Reporter::terminal_width(self, level)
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
}

impl Reporter for ReportEngine {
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
