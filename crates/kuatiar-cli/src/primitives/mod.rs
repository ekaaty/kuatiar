//! @file primitives/mod.rs
//! @brief Atomic and molecular terminal grid primitives (`Cell`, `Span`, `Row`, `Box`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod cell;
mod rbox;
mod row;
mod span;

pub use cell::{Cell, CellStyle};
pub use rbox::{Box, BoxSource, BoxStyle};
pub use row::{Row, RowSource, RowStyle, TextAlign};
pub use span::{Span, SpanRole, SpanStyle};
