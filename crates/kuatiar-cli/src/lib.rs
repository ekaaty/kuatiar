//! @file lib.rs
//! @brief Public library exports for the Kuatiar terminal rendering engine.
//!
//! Non-terminal frontends (such as `kuatiar-qml`) must depend solely on `kuatiar-protocols`
//! rather than `kuatiar-cli` so presentation semantics remain decoupled from terminal I/O.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

pub mod config;
mod engine;
mod primitives;
pub mod terminal;
pub mod theme;
mod widgets;

pub use config::KuatiarConfig;
pub use engine::{
    OutputDTO, OutputEnvelope, OutputMode, ReportEngine, ReportOptions, ReportProtocol, Reporter,
    Widget, OUTPUT_SCHEMA, PROTOCOL_VERSION,
};
pub use primitives::{
    Box, BoxSource, BoxStyle, Cell, CellStyle, Row, RowSource, RowStyle, Span, SpanRole, SpanStyle,
    TextAlign,
};
pub use terminal::{
    contrast_foreground, is_ansi_color_name, is_light_hex, is_valid_color_spec, rgb_to_hex,
    strip_ansi, visible_width, wrap_visible, AnsiColor, PagerMode, PagerWriter, TerminalBackground,
};
pub use theme::{SymbolSet, Theme, ThemeError, MAX_THEME_BYTES};
pub use widgets::{
    Alert, AlertType, Badge, Code, Flow, List, PercentPlacement, Progress, PropertyList, Quote,
    RawData, Status, StatusType, Table, TableStyleConfig, Text,
};
