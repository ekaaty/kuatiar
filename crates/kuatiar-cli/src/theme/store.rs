//! @file theme/store.rs
//! @brief Discovery and persistence of unified Kuatiar themes (`~/.local/share/kuatiar/themes/`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::theme::importers;
use crate::theme::symbols::SymbolSet;
use crate::theme::{Theme, ThemeError};

const BUILD_PREFIX: &str = match option_env!("KUATIAR_PREFIX") {
    Some(v) => v,
    None => "/usr/local",
};
const BUILD_SYSCONFDIR: &str = match option_env!("KUATIAR_SYSCONFDIR") {
    Some(v) => v,
    None => "/usr/local/etc",
};

#[must_use]
pub fn user_themes_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join("kuatiar").join("themes"))
}

#[must_use]
pub fn native_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(user_dir) = user_themes_dir() {
        dirs.push(user_dir);
    }
    dirs.push(Path::new(BUILD_SYSCONFDIR).join("kuatiar").join("themes"));
    dirs.push(
        Path::new(BUILD_PREFIX)
            .join("share")
            .join("kuatiar")
            .join("themes"),
    );

    let xdg_data_dirs =
        env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
    for base in env::split_paths(&xdg_data_dirs) {
        if !base.as_os_str().is_empty() {
            let candidate = base.join("kuatiar").join("themes");
            if !dirs.contains(&candidate) {
                dirs.push(candidate);
            }
        }
    }
    dirs
}

#[must_use]
pub fn list_themes() -> Vec<(String, String)> {
    let mut found: HashMap<String, String> = HashMap::new();
    found.insert("Default".to_string(), "built-in".to_string());

    for dir in native_search_dirs() {
        collect_themes_in_dir(&dir, &["theme", "colors"], &mut found);
    }
    for (name, src) in importers::list_importable() {
        found.entry(name).or_insert(src);
    }

    let mut list: Vec<(String, String)> = found.into_iter().collect();
    list.sort_by_key(|a| a.0.to_ascii_lowercase());
    list
}

/// Resolves a theme by name or file path.
///
/// If found in native Kuatiar theme directories, loads it directly.
/// Otherwise attempts to import it via registered `ThemeImporter`s (such as KDE Plasma),
/// merging the currently active `SymbolSet` and saving the unified `.theme` file to
/// `~/.local/share/kuatiar/themes/`.
pub fn resolve_theme(name_or_path: &str, active_symbols: &SymbolSet) -> Result<Theme, ThemeError> {
    let trimmed = name_or_path.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        if let Some(p) = find_native("Default") {
            return Theme::from_file(p);
        }
        return Ok(Theme::builtin_default());
    }

    let direct = Path::new(trimmed);
    if direct.is_file() {
        return Theme::from_file(direct);
    }

    if trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
        return Err(ThemeError::InvalidName(trimmed.to_string()));
    }

    if let Some(native_path) = find_native(trimmed) {
        return Theme::from_file(native_path);
    }

    importers::import_and_save(trimmed, active_symbols)
}

pub fn save_user_theme(theme: &Theme) -> Result<PathBuf, ThemeError> {
    let dir = user_themes_dir().ok_or_else(|| ThemeError::NotFound("XDG_DATA_HOME".into()))?;
    fs::create_dir_all(&dir).map_err(|source| ThemeError::Io {
        path: dir.display().to_string(),
        source,
    })?;
    let safe_stem: String = theme
        .name
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
        .collect();
    let stem = if safe_stem.trim().is_empty() {
        "custom"
    } else {
        safe_stem.trim()
    };
    let dest = dir.join(format!("{stem}.theme"));
    fs::write(&dest, theme.to_ini_string()).map_err(|source| ThemeError::Io {
        path: dest.display().to_string(),
        source,
    })?;
    Ok(dest)
}

fn find_native(name: &str) -> Option<PathBuf> {
    for dir in native_search_dirs() {
        for ext in ["theme", "colors"] {
            let exact = dir.join(format!("{name}.{ext}"));
            if exact.is_file() {
                return Some(exact);
            }
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
                continue;
            };
            if matches!(ext, "theme" | "colors") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    if stem.eq_ignore_ascii_case(name) {
                        return Some(path);
                    }
                }
            }
        }
    }
    None
}

pub(crate) fn collect_themes_in_dir(dir: &Path, exts: &[&str], out: &mut HashMap<String, String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
            continue;
        };
        if exts.contains(&ext) {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                out.entry(stem.to_string())
                    .or_insert_with(|| path.display().to_string());
            }
        }
    }
}
