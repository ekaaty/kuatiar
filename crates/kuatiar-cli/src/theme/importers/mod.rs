//! @file theme/importers/mod.rs
//! @brief Theme importer contracts and registry exports.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

pub mod plasma;
mod registry;

pub use registry::{import_and_save, list_importable, ThemeImporter};
