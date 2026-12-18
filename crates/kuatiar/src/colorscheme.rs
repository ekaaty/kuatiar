//! @file colorscheme.rs
//! @brief Discovery and resolver for `.colors` (KDE/Kuatiar) and `.colorscheme` (Konsole) files.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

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
pub fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Some(cfg) = dirs::config_dir() {
        dirs.push(cfg.join("kuatiar").join("themes"));
    }
    if let Some(data) = dirs::data_local_dir() {
        dirs.push(data.join("color-schemes"));
        dirs.push(data.join("konsole"));
    }

    dirs.push(Path::new(BUILD_SYSCONFDIR).join("kuatiar").join("themes"));
    dirs.push(
        Path::new(BUILD_PREFIX)
            .join("share")
            .join("kuatiar")
            .join("themes"),
    );
    dirs.push(Path::new(BUILD_PREFIX).join("share").join("color-schemes"));
    dirs.push(Path::new(BUILD_PREFIX).join("share").join("konsole"));

    let xdg_data_dirs =
        env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
    for base in env::split_paths(&xdg_data_dirs) {
        if base.as_os_str().is_empty() {
            continue;
        }
        for sub in ["kuatiar/themes", "color-schemes", "konsole"] {
            let candidate = base.join(sub);
            if !dirs.contains(&candidate) {
                dirs.push(candidate);
            }
        }
    }

    dirs
}

#[must_use]
pub fn list_schemes() -> Vec<(String, String)> {
    let mut found: HashMap<String, String> = HashMap::new();
    found.insert("Default".to_string(), "built-in".to_string());

    for dir in search_dirs() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
                continue;
            };
            if matches!(ext, "colors" | "colorscheme") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    found
                        .entry(stem.to_string())
                        .or_insert_with(|| path.display().to_string());
                }
            }
        }
    }

    let mut list: Vec<(String, String)> = found.into_iter().collect();
    list.sort_by_key(|a| a.0.to_ascii_lowercase());
    list
}

pub fn resolve_scheme(name_or_path: &str) -> Result<Theme, ThemeError> {
    let trimmed = name_or_path.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        if let Some(p) = find_by_name("Default") {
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

    if let Some(found) = find_by_name(trimmed) {
        return Theme::from_file(found);
    }

    Err(ThemeError::NotFound(trimmed.to_string()))
}

fn find_by_name(name: &str) -> Option<PathBuf> {
    for dir in search_dirs() {
        for ext in ["colors", "colorscheme"] {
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
            if matches!(ext, "colors" | "colorscheme") {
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
