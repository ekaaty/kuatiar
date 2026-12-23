//! @file protocol.rs
//! @brief JSONL semantic event emitter and output mode resolver (`KUATIAR_OUTPUT`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;

use serde_json::Value;

use crate::reporter::{ConsoleReporter, Reporter};

pub const PROTOCOL_VERSION: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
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

impl ConsoleReporter {
    pub fn emit_event(&mut self, event: &str, payload: Value) {
        Reporter::emit_event(self, event, payload);
    }
}
