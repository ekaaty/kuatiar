//! @file terminal/pager.rs
//! @brief Threshold-triggered external pager writer (`less -FRX`) implementing `std::io::Write`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;
use std::io::{self, IsTerminal, Write};
use std::process::{Child, Command, Stdio};

use terminal_size::{terminal_size, Height};

const MAX_PENDING_BYTES: usize = 262_144;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PagerMode {
    #[default]
    Never,
    Auto,
    Always,
}

impl PagerMode {
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auto" => Self::Auto,
            "always" | "true" | "1" | "yes" => Self::Always,
            _ => Self::Never,
        }
    }

    #[must_use]
    pub fn from_env() -> Self {
        Self::parse(&env::var("KUATIAR_PAGER").unwrap_or_default())
    }
}

pub struct PagerWriter {
    row_threshold: usize,
    newlines_seen: usize,
    pending: Vec<u8>,
    child: Option<Child>,
    passthrough_stdout: bool,
}

impl PagerWriter {
    #[must_use]
    pub fn new(mode: PagerMode) -> Self {
        let is_tty = io::stdout().is_terminal();
        if mode == PagerMode::Never || !is_tty {
            return Self {
                row_threshold: 0,
                newlines_seen: 0,
                pending: Vec::new(),
                child: None,
                passthrough_stdout: true,
            };
        }

        let rows = terminal_size()
            .map(|(_, Height(h))| h as usize)
            .filter(|&h| h > 2)
            .unwrap_or(24);

        let mut writer = Self {
            row_threshold: rows.saturating_sub(2),
            newlines_seen: 0,
            pending: Vec::new(),
            child: None,
            passthrough_stdout: false,
        };

        if mode == PagerMode::Always {
            writer.promote_to_pager();
        }
        writer
    }

    fn promote_to_pager(&mut self) {
        if self.child.is_some() || self.passthrough_stdout {
            return;
        }
        let Some(mut child) = spawn_pager_process() else {
            self.passthrough_stdout = true;
            let _ = io::stdout().write_all(&self.pending);
            self.pending.clear();
            return;
        };

        if let Some(stdin) = child.stdin.as_mut() {
            if !self.pending.is_empty() {
                let _ = stdin.write_all(&self.pending);
                self.pending.clear();
            }
        }
        self.child = Some(child);
    }
}

impl Write for PagerWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.passthrough_stdout {
            return io::stdout().write(buf);
        }

        if let Some(child) = self.child.as_mut() {
            let broken_pipe = match child.stdin.as_mut() {
                Some(stdin) => stdin.write_all(buf).is_err(),
                None => false,
            };
            if broken_pipe {
                // User quit the pager early ('q'); reap child and discard remaining output
                if let Some(mut dead_child) = self.child.take() {
                    drop(dead_child.stdin.take());
                    let _ = dead_child.wait();
                }
                self.passthrough_stdout = false;
            }
            return Ok(buf.len());
        }

        self.newlines_seen += buf.iter().filter(|&&b| b == b'\n').count();
        self.pending.extend_from_slice(buf);

        if self.newlines_seen >= self.row_threshold || self.pending.len() >= MAX_PENDING_BYTES {
            self.promote_to_pager();
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.passthrough_stdout {
            return io::stdout().flush();
        }
        if let Some(child) = self.child.as_mut() {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.flush();
            }
        }
        Ok(())
    }
}

impl Drop for PagerWriter {
    fn drop(&mut self) {
        if !self.pending.is_empty() {
            let mut out = io::stdout();
            let _ = out.write_all(&self.pending);
            let _ = out.flush();
            self.pending.clear();
        }
        if let Some(mut child) = self.child.take() {
            drop(child.stdin.take());
            let _ = child.wait();
        }
    }
}

fn spawn_pager_process() -> Option<Child> {
    let raw_cmd = env::var("KUATIAR_PAGER_CMD")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| env::var("PAGER").ok().filter(|s| !s.trim().is_empty()))
        .unwrap_or_else(|| "less -FRX".to_string());

    let mut parts = raw_cmd.split_whitespace();
    let program = parts.next()?;
    // Reject relative paths, path traversal, or shell metacharacters in pager binary
    if program.contains("..")
        || program.contains(';')
        || program.contains('|')
        || program.contains('&')
        || program.contains('`')
        || program.contains('$')
        || (program.contains('/') && !program.starts_with('/'))
    {
        return None;
    }

    let mut cmd = Command::new(program);
    cmd.args(parts).stdin(Stdio::piped());
    if program == "less" && raw_cmd == "less" {
        cmd.args(["-FRX"]);
    }
    cmd.spawn().ok()
}
