//! @file tests/common/mod.rs
//! @brief Shared headless test buffers and engine builders for `kuatiar-cli` integration tests.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

#![allow(dead_code)]

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use kuatiar_cli::{ReportEngine, ReportOptions};

#[derive(Clone, Default)]
pub struct SharedBuffer(Arc<Mutex<Vec<u8>>>);

impl SharedBuffer {
    pub fn as_string(&self) -> String {
        let guard = self.0.lock().expect("buffer lock");
        String::from_utf8_lossy(&guard).into_owned()
    }
}

impl Write for SharedBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut guard = self.0.lock().expect("buffer lock");
        guard.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn plain_engine(width: usize) -> (ReportEngine, SharedBuffer, SharedBuffer) {
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let engine = ReportEngine::new(
        ReportOptions::new()
            .with_writers(out.clone(), err.clone())
            .with_rich(false)
            .with_width(width),
    );
    (engine, out, err)
}

pub fn rich_engine(width: usize) -> (ReportEngine, SharedBuffer, SharedBuffer) {
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let engine = ReportEngine::new(
        ReportOptions::new()
            .with_writers(out.clone(), err.clone())
            .with_rich(true)
            .with_width(width),
    );
    (engine, out, err)
}

pub fn json_engine(width: usize) -> (ReportEngine, SharedBuffer, SharedBuffer) {
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let engine = ReportEngine::new(
        ReportOptions::new()
            .with_writers(out.clone(), err.clone())
            .with_json(true)
            .with_width(width),
    );
    (engine, out, err)
}
