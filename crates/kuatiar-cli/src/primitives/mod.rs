//! @file mod.rs
//! @brief Atomic and molecular terminal grid primitives independent of any reporter backend.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod cell;
mod line;
mod span;
mod surface;

pub use cell::{Cell, CellStyle};
pub use line::{Line, LineSource, LineStyle, TextAlign};
pub use span::{Span, SpanRole, SpanStyle};
pub use surface::{Surface, SurfaceSource, SurfaceStyle};
