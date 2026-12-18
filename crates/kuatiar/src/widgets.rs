//! @file widgets.rs
//! @brief Higher-level terminal widgets (`flux_diagram` and JSON syntax highlighting).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::io;
use std::sync::OnceLock;

use owo_colors::OwoColorize;
use regex::Regex;
use serde::Serialize;

use crate::reporter::ConsoleReporter;

const FLUX_ARROW: &str = "➔";

fn json_token_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?P<key>"(?:\\.|[^"\\])*")\s*:|(?P<str>"(?:\\.|[^"\\])*")|(?P<num>-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)|(?P<bool>\b(?:true|false)\b)|(?P<null>\bnull\b)"#,
        )
        .expect("valid JSON tokenizer regex")
    })
}

impl ConsoleReporter {
    pub fn flux_diagram(&mut self, steps: &[impl AsRef<str>], label: &str) {
        let step_list: Vec<&str> = steps.iter().map(AsRef::as_ref).collect();
        if self.is_json() {
            self.emit_event(
                "flux",
                serde_json::json!({
                    "label": label,
                    "steps": step_list,
                }),
            );
            return;
        }

        if !self.is_rich() {
            let plain_steps: Vec<String> = step_list.iter().map(|s| format!("[ {s} ]")).collect();
            let sep = format!(" {FLUX_ARROW} ");
            if !label.trim().is_empty() {
                self.status("info", label.trim(), 1);
            }
            self.write_stdout(&format!("    {}\n", plain_steps.join(&sep)));
            return;
        }

        let bg_color = self.theme.get("title_0", "cyan");
        let fg_color = Self::contrasting_fg(bg_color);
        let badge_style = crate::style::parse_style_expr(&format!("bold {fg_color} on {bg_color}"));
        let arrow_style = self.theme.resolve_style("success");

        let formatted_steps: Vec<String> = step_list
            .iter()
            .map(|step| format!("  {step}  ").style(badge_style).to_string())
            .collect();

        let arrow = format!(" {} ", FLUX_ARROW.style(arrow_style));
        if !label.trim().is_empty() {
            self.status("info", label.trim(), 1);
        }
        self.write_stdout(&format!("\n    {}\n", formatted_steps.join(&arrow)));
    }

    pub fn json_dump<T: Serialize>(&mut self, payload: &T) -> io::Result<()> {
        if self.is_json() {
            let val = serde_json::to_value(payload).map_err(io::Error::other)?;
            self.emit_event("json", val);
            return Ok(());
        }

        let raw = serde_json::to_string_pretty(payload).map_err(io::Error::other)?;
        if !self.is_rich() {
            for line in raw.lines() {
                self.write_stdout(&format!("    {line}"));
            }
            return Ok(());
        }

        let key_style = self.theme.resolve_style("info").bold();
        let str_style = self.theme.resolve_style("success");
        let num_style = self.theme.resolve_style("warning");
        let bool_style = self.theme.resolve_style("title_0");
        let null_style = self.theme.resolve_style("gray").italic();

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
            self.write_stdout(&format!("    {line}"));
        }
        Ok(())
    }

    fn contrasting_fg(bg: &str) -> &'static str {
        let Some(hex) = bg.strip_prefix('#') else {
            return "#000000";
        };
        if hex.len() != 6 {
            return "#000000";
        }
        let Ok(r) = u8::from_str_radix(&hex[0..2], 16) else {
            return "#000000";
        };
        let Ok(g) = u8::from_str_radix(&hex[2..4], 16) else {
            return "#000000";
        };
        let Ok(b) = u8::from_str_radix(&hex[4..6], 16) else {
            return "#000000";
        };
        let luma = (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
        if luma >= 128 {
            "#000000"
        } else {
            "#ffffff"
        }
    }
}
