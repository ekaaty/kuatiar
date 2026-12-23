//! @file lib.rs
//! @brief Minimal public library exports for the Kuatiar Rust terminal rendering engine.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

pub mod colorscheme;
mod defaults;
mod options;
mod primitives;
mod protocol;
mod reporter;
mod style;
pub mod symbols;
mod theme;
mod widgets;

pub use primitives::{
    Cell, CellStyle, Line, LineSource, LineStyle, Span, SpanRole, SpanStyle, Surface,
    SurfaceSource, SurfaceStyle, TextAlign,
};
pub use protocol::{OutputDTO, OutputEnvelope, OutputMode, OUTPUT_SCHEMA, PROTOCOL_VERSION};
pub use reporter::{ConsoleReporter, Reporter, Widget};
pub use style::{
    contrast_foreground, parse_style_expr, rgb_to_hex, strip_ansi, visible_width, wrap_visible,
};
pub use theme::{Theme, ThemeError, MAX_THEME_BYTES};
pub use widgets::{
    Alert, AlertKind, Bar, BarDirection, BarOptions, BarStyle, Blockquote, CodeBox, CodeBoxOptions,
    Flux, JsonDump, List, ListItem, ListKind, ListMarker, PercentPlacement, Pill, Progress,
    ProgressOptions, Rule, Table, TableData, TableRow, TableStyleConfig, TextBox, TextBoxOptions,
    Title, TitleOptions,
};
