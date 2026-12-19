//! @file options.rs
//! @brief Builder configuration methods and title options for `ConsoleReporter`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io::Write;

use crate::reporter::ConsoleReporter;
use crate::theme::Theme;

#[derive(Debug, Clone, Default)]
pub struct TitleOptions<'a> {
    pub up_line: Option<&'a str>,
    pub sub_line: Option<&'a str>,
    pub no_sub_line: bool,
    pub color_token: Option<&'a str>,
}

impl ConsoleReporter {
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
        self.stdout = Box::new(stdout);
        self.stderr = Box::new(stderr);
        self
    }

    #[must_use]
    pub fn with_rich(mut self, enabled: bool) -> Self {
        self.use_rich = enabled;
        self
    }

    #[must_use]
    pub fn with_width(mut self, columns: usize) -> Self {
        self.fixed_width = Some(columns);
        self
    }

    #[must_use]
    pub fn with_json(mut self, enabled: bool) -> Self {
        self.json_mode = enabled;
        if enabled {
            self.use_rich = false;
        }
        self
    }
}
