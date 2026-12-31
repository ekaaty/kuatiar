//! @file widgets/raw_data.rs
//! @brief Syntax-highlighted pretty JSON `RawData` widget aligned 1:1 with `RawDataDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::fmt::Write as _;
use std::io;
use std::sync::OnceLock;

use kuatiar_protocols::outputs::v1::RawDataDTO;
use owo_colors::OwoColorize;
use regex::Regex;
use serde::Serialize;

use crate::engine::{Reporter, Widget};

fn json_token_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?P<key>"(?:\\.|[^"\\])*")\s*:|(?P<str>"(?:\\.|[^"\\])*")|(?P<num>-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)|(?P<bool>\b(?:true|false)\b)|(?P<null>\bnull\b)"#,
        )
        .expect("valid JSON tokenizer regex")
    })
}

fn neutralize_c1_controls(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch == '\x7f' || ('\u{0080}'..='\u{009f}').contains(&ch) {
            let _ = write!(out, "\\u{:04x}", ch as u32);
        } else {
            out.push(ch);
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct RawData<'a, T: Serialize> {
    pub payload: &'a T,
    pub level: usize,
}

impl<'a, T: Serialize> RawData<'a, T> {
    #[must_use]
    pub fn new(payload: &'a T) -> Self {
        Self { payload, level: 2 }
    }

    #[must_use]
    pub const fn with_level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }

    pub fn try_render(&self, reporter: &mut (impl Reporter + ?Sized)) -> io::Result<()> {
        if reporter.is_json() {
            let val = serde_json::to_value(self.payload).map_err(io::Error::other)?;
            reporter.emit_output(RawDataDTO::new(val));
            return Ok(());
        }

        let indent = "  ".repeat(self.level);
        let raw = neutralize_c1_controls(
            &serde_json::to_string_pretty(self.payload).map_err(io::Error::other)?,
        );
        if !reporter.is_rich() {
            for line in raw.lines() {
                reporter.write_stdout(&format!("{indent}{line}"));
            }
            return Ok(());
        }

        let theme = reporter.theme();
        let key_style = theme.resolve_style("info").bold();
        let str_style = theme.resolve_style("success");
        let num_style = theme.resolve_style("warning");
        let bool_style = theme.resolve_style("title_0");
        let null_style = theme.resolve_style("gray").italic();

        let highlighted = json_token_regex().replace_all(&raw, |caps: &regex::Captures<'_>| {
            if let Some(m) = caps.name("key") {
                format!("{}:", m.as_str().style(key_style))
            } else if let Some(m) = caps.name("str") {
                m.as_str().style(str_style).to_string()
            } else if let Some(m) = caps.name("num") {
                m.as_str().style(num_style).to_string()
            } else if let Some(m) = caps.name("bool") {
                m.as_str().style(bool_style).to_string()
            } else if let Some(m) = caps.name("null") {
                m.as_str().style(null_style).to_string()
            } else {
                caps[0].to_string()
            }
        });

        for line in highlighted.lines() {
            reporter.write_stdout(&format!("{indent}{line}"));
        }
        Ok(())
    }
}

impl<T: Serialize> Widget for RawData<'_, T> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if let Err(err) = self.try_render(reporter) {
            crate::widgets::status::Status::new(
                kuatiar_protocols::outputs::v1::StatusType::Error,
                &format!("Failed to serialize JSON payload: {err}"),
                1,
            )
            .render(reporter);
        }
    }
}
