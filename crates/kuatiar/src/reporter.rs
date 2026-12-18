//! @file reporter.rs
//! @brief Core CLI rendering engine with TrueColor ANSI styling and plain-text fallback.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;
use std::io::{self, IsTerminal, Write};

use owo_colors::OwoColorize;
use serde_json::json;
use terminal_size::{terminal_size, Width};

use crate::protocol::OutputMode;

use crate::symbols::{
    bullet_for_level, title_indicator_for_level, LINE_CHAR_DASHED_STRONG, LINE_CHAR_DASHED_THIN,
    LINE_CHAR_DOTTED_STRONG, LINE_CHAR_DOTTED_THIN, LINE_CHAR_SOLID_STRONG, LINE_CHAR_SOLID_THIN,
    LINE_CHAR_UNDER_STRONG, LINE_CHAR_UNDER_THIN, MISC_NONE, STATUS_CRITICAL, STATUS_DEBUG,
    STATUS_ERROR, STATUS_GENERIC, STATUS_HINT, STATUS_SUCCESS, STATUS_WARNING,
};
use crate::theme::Theme;

#[derive(Debug, Clone, Default)]
pub struct TitleOptions<'a> {
    pub up_line: Option<&'a str>,
    pub sub_line: Option<&'a str>,
    pub no_sub_line: bool,
    pub color_token: Option<&'a str>,
}

pub struct ConsoleReporter {
    pub theme: Theme,
    stdout: Box<dyn Write>,
    stderr: Box<dyn Write>,
    use_rich: bool,
    json_mode: bool,
    fixed_width: Option<usize>,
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
    pub fn is_rich(&self) -> bool {
        self.use_rich
    }

    #[must_use]
    pub fn with_json(mut self, enabled: bool) -> Self {
        self.json_mode = enabled;
        if enabled {
            self.use_rich = false;
        }
        self
    }

    #[must_use]
    pub fn is_json(&self) -> bool {
        self.json_mode
    }

    #[must_use]
    pub fn tab(level: usize) -> String {
        "  ".repeat(level)
    }

    #[must_use]
    pub fn format_message(&self, msg: &str, level: usize, color_token: &str) -> String {
        let indent = Self::tab(level);
        let cleaned = color_token.trim();
        if !self.use_rich || cleaned.is_empty() || cleaned.eq_ignore_ascii_case("none") {
            return format!("{indent}{msg}");
        }

        let style = self.theme.resolve_style(cleaned);
        let styled_lines: Vec<String> = msg
            .split('\n')
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    line.style(style).to_string()
                }
            })
            .collect();

        format!("{indent}{}", styled_lines.join("\n"))
    }

    pub fn write_stdout(&mut self, text: &str) {
        let _ = writeln!(self.stdout, "{text}");
    }

    pub fn write_stderr(&mut self, text: &str) {
        let _ = writeln!(self.stderr, "{text}");
    }

    #[must_use]
    pub fn terminal_width(&self, level: usize) -> usize {
        let columns = self.fixed_width.unwrap_or_else(|| {
            terminal_size()
                .map(|(Width(w), _)| w as usize)
                .filter(|&w| w > 0)
                .unwrap_or(80)
        });
        columns.saturating_sub(level * 2 + 4).max(10)
    }

    pub fn line(
        &mut self,
        level: isize,
        color_token: Option<&str>,
        line_type: Option<&str>,
        style: Option<&str>,
    ) {
        if self.json_mode {
            self.emit_event("line", json!({ "level": level, "color": color_token, "line_type": line_type, "style": style }));
            return;
        }
        if level < 0 {
            return;
        }
        let ulevel = level as usize;

        let resolved_type = line_type
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| match ulevel {
                0 => "under".to_string(),
                1 => "solid".to_string(),
                2 => "dashed".to_string(),
                _ => "dotted".to_string(),
            });

        let resolved_style = style
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                if ulevel == 0 || ulevel == 1 {
                    "strong".to_string()
                } else {
                    "thin".to_string()
                }
            });

        let default_key = format!("title_{ulevel}");
        let resolved_color = color_token
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.theme.get(&default_key, "default"));

        let glyph = match (resolved_type.as_str(), resolved_style.as_str()) {
            ("under", "strong") => LINE_CHAR_UNDER_STRONG,
            ("under", "thin") => LINE_CHAR_UNDER_THIN,
            ("dashed", "strong") => LINE_CHAR_DASHED_STRONG,
            ("dashed", "thin") => LINE_CHAR_DASHED_THIN,
            ("dotted", "strong") => LINE_CHAR_DOTTED_STRONG,
            ("dotted", "thin") => LINE_CHAR_DOTTED_THIN,
            ("solid", "strong") => LINE_CHAR_SOLID_STRONG,
            _ => LINE_CHAR_SOLID_THIN,
        };

        let rendered_line = format!(" {}", glyph.repeat(self.terminal_width(ulevel)));
        let formatted = self.format_message(&rendered_line, ulevel, resolved_color);
        self.write_stdout(&formatted);
    }

    pub fn title(&mut self, text: &str, level: isize) {
        self.title_with_options(text, level, TitleOptions::default());
    }

    pub fn title_with_options(&mut self, text: &str, level: isize, opts: TitleOptions<'_>) {
        if self.json_mode {
            self.emit_event("title", json!({ "text": text, "level": level, "color": opts.color_token, "no_sub_line": opts.no_sub_line }));
            return;
        }

        let indicator = title_indicator_for_level(level);
        if let Some(up) = opts.up_line {
            self.line(level, opts.color_token, None, Some(up));
        }

        let display_level = if level < 0 { 1 } else { level as usize };
        let resolved_color = opts.color_token.unwrap_or(match level {
            0 => "title_0",
            1 => "title_1",
            2 => "title_2",
            3 => "title_3",
            4 => "title_4",
            5 => "title_5",
            _ => "default",
        });

        let header = self.format_message(
            &format!("{indicator} {}", text.to_uppercase()),
            display_level,
            resolved_color,
        );
        self.write_stdout(&format!("\n {header}"));

        if !opts.no_sub_line {
            self.line(level, opts.color_token, None, opts.sub_line);
        }
    }

    pub fn item(&mut self, msg: &str, level: usize, nested: bool, custom_symbol: Option<&str>) {
        if self.json_mode {
            self.emit_event("item", json!({ "message": msg, "level": level, "nested": nested, "symbol": custom_symbol }));
            return;
        }
        let target_level = if nested { level + 1 } else { level };
        let bullet = custom_symbol
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| bullet_for_level(target_level));

        let indent = Self::tab(target_level);
        if !self.use_rich {
            self.write_stdout(&format!("{indent}{bullet} {msg}"));
            return;
        }

        let base_style = self.theme.resolve_style("gray");
        let bullet_rendered = bullet.style(base_style.bold()).to_string();
        let msg_rendered = format!(" {msg}").style(base_style).to_string();
        self.write_stdout(&format!("{indent}{bullet_rendered}{msg_rendered}"));
    }

    pub fn status(&mut self, level_type: &str, msg: &str, indent_level: usize) {
        let normalized = level_type.trim().to_ascii_lowercase();
        let (symbol, token, is_error) = match normalized.as_str() {
            "completed" | "done" | "success" | "succ" => (STATUS_SUCCESS, "success", false),
            "warning" | "warn" => (STATUS_WARNING, "warning", false),
            "error" => (STATUS_ERROR, "error", true),
            "critical" | "crit" => (STATUS_CRITICAL, "critical", true),
            "debug" | "dbg" => (STATUS_DEBUG, "debug", false),
            "notice" | "noti" => (STATUS_GENERIC, "cyan", false),
            "info" => (STATUS_GENERIC, "info", false),
            "hint" => (STATUS_HINT, "info", false),
            "none" => (MISC_NONE, "info", false),
            _ => (STATUS_GENERIC, "gray", false),
        };
        if self.json_mode {
            self.emit_event("status", json!({ "kind": normalized, "message": msg, "level": indent_level, "stderr": is_error }));
            return;
        }
        let indent = Self::tab(indent_level);
        let formatted = if !self.use_rich {
            if symbol == MISC_NONE {
                format!("{indent} {msg}")
            } else {
                format!("{indent}{symbol} {msg}")
            }
        } else if symbol == MISC_NONE {
            format!("{indent} {msg}")
        } else {
            let base_style = self.theme.resolve_style(token);
            let sym_rendered = symbol.style(base_style.bold()).to_string();
            let msg_rendered = format!(" {msg}").style(base_style).to_string();
            format!("{indent}{sym_rendered}{msg_rendered}")
        };

        if is_error {
            self.write_stderr(&formatted);
        } else {
            self.write_stdout(&formatted);
        }
    }
}
