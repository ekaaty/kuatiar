//! @file widgets/progress/mod.rs
//! @brief Percentage and capacity `Progress` widget exports (`gauge`, `facade`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod facade;
mod gauge;

pub use facade::{PercentPlacement, Progress};
