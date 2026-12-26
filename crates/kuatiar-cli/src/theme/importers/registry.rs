//! @file theme/importers/registry.rs
//! @brief `ThemeImporter` trait and merge pipeline into `~/.local/share/kuatiar/themes/`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use crate::theme::importers::plasma::PlasmaThemeImporter;
use crate::theme::store::save_user_theme;
use crate::theme::{SymbolSet, Theme, ThemeError};

pub trait ThemeImporter {
    fn source_name(&self) -> &'static str;
    fn list_available(&self) -> Vec<(String, String)>;
    fn import_by_name(&self, name: &str) -> Result<Theme, ThemeError>;
}

#[must_use]
pub fn list_importable() -> Vec<(String, String)> {
    let mut out = HashMap::new();
    let plasma = PlasmaThemeImporter;
    for (name, path) in plasma.list_available() {
        out.entry(name).or_insert(path);
    }
    out.into_iter().collect()
}

pub fn import_and_save(name: &str, active_symbols: &SymbolSet) -> Result<Theme, ThemeError> {
    let importers: [&dyn ThemeImporter; 1] = [&PlasmaThemeImporter];

    for importer in importers {
        if let Ok(mut imported) = importer.import_by_name(name) {
            imported.symbols = active_symbols.clone();
            let _ = save_user_theme(&imported)?;
            return Ok(imported);
        }
    }

    Err(ThemeError::NotFound(name.to_string()))
}
