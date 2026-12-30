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
    pub(crate) stdout: std::boxed::Box<dyn Write>,
    pub(crate) stderr: std::boxed::Box<dyn Write>,
    pub(crate) stdout_is_tty: bool,
    pub(crate) no_color: Option<bool>,
    pub(crate) mode: OutputMode,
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
        let mode = OutputMode::from_env();
        let pager = PagerMode::from_env();
        let stdout: std::boxed::Box<dyn Write> =
            if mode != OutputMode::Json && pager != PagerMode::Never {
                std::boxed::Box::new(PagerWriter::new(pager))
            } else {
                std::boxed::Box::new(io::stdout())
            };

        Self {
            theme: Theme::default_theme(),
            stdout,
            stderr: std::boxed::Box::new(io::stderr()),
            stdout_is_tty: io::stdout().is_terminal(),
            no_color: None,
            mode,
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
        self.stdout = std::boxed::Box::new(stdout);
        self.stderr = std::boxed::Box::new(stderr);
        self.stdout_is_tty = false;
        self
    }

    #[must_use]
    pub fn with_pager(mut self, mode: PagerMode) -> Self {
        if mode != PagerMode::Never {
            self.stdout = std::boxed::Box::new(PagerWriter::new(mode));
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
}
