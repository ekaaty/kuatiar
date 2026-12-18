//! @file protocol.rs
//! @brief JSONL semantic event emitter and output mode resolver (`KUATIAR_OUTPUT`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;

use serde_json::{json, Value};

use crate::reporter::ConsoleReporter;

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
    pub fn from_env() -> Self {
        match env::var("KUATIAR_OUTPUT")
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "rich" | "ansi" => Self::Rich,
            "plain" | "text" => Self::Plain,
            "json" | "jsonl" | "gui" => Self::Json,
            _ => Self::Auto,
        }
    }
}

impl ConsoleReporter {
    pub fn emit_event(&mut self, event: &str, payload: Value) {
        let mut obj = serde_json::Map::new();
        obj.insert("version".to_string(), json!(PROTOCOL_VERSION));
        obj.insert("event".to_string(), json!(event));
        if let Value::Object(fields) = payload {
            for (k, v) in fields {
                obj.insert(k, v);
            }
        }
        if let Ok(serialized) = serde_json::to_string(&Value::Object(obj)) {
            self.write_stdout(&serialized);
        }
    }
}
