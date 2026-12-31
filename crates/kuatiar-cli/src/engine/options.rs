//! @file engine/options.rs
//! @brief Output mode resolution and builder configuration (`ReportOptions`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;
use std::io::{self, IsTerminal, Write};

use crate::terminal::{PagerMode, PagerWriter};
use crate::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputMode {
    #[default]
    Auto,
    Rich,
    Plain,
    Json,
}

impl OutputMode {
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "rich" | "ansi" => Self::Rich,
            "plain" | "text" => Self::Plain,
            "json" | "jsonl" | "gui" => Self::Json,
            _ => Self::Auto,
        }
    }

    #[must_use]
    pub fn from_env() -> Self {
        Self::parse(&env::var("KUATIAR_OUTPUT").unwrap_or_default())
    }
}

pub struct ReportOptions {
    pub(crate) theme: Theme,
    custom_stdout: Option<std::boxed::Box<dyn Write>>,
    stderr: std::boxed::Box<dyn Write>,
    pub(crate) stdout_is_tty: bool,
    pub(crate) no_color: Option<bool>,
    pub(crate) mode: OutputMode,
    pager: PagerMode,
    pub(crate) fixed_width: Option<usize>,
}

impl Default for ReportOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl ReportOptions {
    #[must_use]
    pub fn new() -> Self {
        Self {
            theme: Theme::default_theme(),
            custom_stdout: None,
            stderr: std::boxed::Box::new(io::stderr()),
            stdout_is_tty: io::stdout().is_terminal(),
            no_color: None,
            mode: OutputMode::from_env(),
            pager: PagerMode::from_env(),
            fixed_width: None,
        }
    }

    #[must_use]
    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }

    #[must_use]
    pub fn with_writers<O, E>(mut self, stdout: O, stderr: E) -> Self
    where
        O: Write + 'static,
        E: Write + 'static,
    {
        self.custom_stdout = Some(std::boxed::Box::new(stdout));
        self.stderr = std::boxed::Box::new(stderr);
        self.stdout_is_tty = false;
        self
    }

    #[must_use]
    pub fn with_pager(mut self, mode: PagerMode) -> Self {
        self.pager = mode;
        if mode != PagerMode::Never {
            self.custom_stdout = None;
        }
        self
    }

    #[must_use]
    pub fn with_mode(mut self, mode: OutputMode) -> Self {
        self.mode = mode;
        self
    }

    #[must_use]
    pub fn with_rich(mut self, enabled: bool) -> Self {
        self.mode = if enabled {
            OutputMode::Rich
        } else {
            OutputMode::Plain
        };
        self
    }

    #[must_use]
    pub const fn with_stdout_tty(mut self, is_tty: bool) -> Self {
        self.stdout_is_tty = is_tty;
        self
    }

    #[must_use]
    pub const fn with_no_color(mut self, no_color: bool) -> Self {
        self.no_color = Some(no_color);
        self
    }

    #[must_use]
    pub fn with_json(mut self, enabled: bool) -> Self {
        if enabled {
            self.mode = OutputMode::Json;
        } else if self.mode == OutputMode::Json {
            self.mode = OutputMode::Auto;
        }
        self
    }

    #[must_use]
    pub fn with_width(mut self, columns: usize) -> Self {
        self.fixed_width = Some(columns);
        self
    }

    #[must_use]
    pub(crate) fn resolve_flags(&self) -> (bool, bool) {
        let no_color = self
            .no_color
            .unwrap_or_else(|| env::var_os("NO_COLOR").is_some());
        match self.mode {
            OutputMode::Json => (false, true),
            OutputMode::Plain => (false, false),
            OutputMode::Rich => (true, false),
            OutputMode::Auto => (!no_color && self.stdout_is_tty, false),
        }
    }

    #[allow(clippy::type_complexity)]
    pub(crate) fn into_parts(
        self,
        json_mode: bool,
    ) -> (
        Theme,
        std::boxed::Box<dyn Write>,
        std::boxed::Box<dyn Write>,
        Option<usize>,
    ) {
        let stdout = match self.custom_stdout {
            Some(writer) => writer,
            None if !json_mode && self.pager != PagerMode::Never => {
                std::boxed::Box::new(PagerWriter::new(self.pager))
            }
            None => std::boxed::Box::new(io::stdout()),
        };
        (self.theme, stdout, self.stderr, self.fixed_width)
    }
}
