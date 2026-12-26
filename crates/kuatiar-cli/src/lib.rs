//! @file lib.rs
//! @brief Minimal public library exports for the Kuatiar Rust terminal rendering engine.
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
    contrast_foreground, is_light_hex, parse_style_expr, rgb_to_hex, strip_ansi, visible_width,
    wrap_visible, PagerMode, PagerWriter, TerminalBackground,
};
pub use theme::{SymbolSet, Theme, ThemeError, MAX_THEME_BYTES};
pub use widgets::{
    Alert, AlertKind, Badge, Code, Flow, List, PercentPlacement, Progress, PropertyList, Quote,
    RawData, Status, Table, TableStyleConfig, Text,
};
