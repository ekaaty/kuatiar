//! @file theme/importers/plasma.rs
//! @brief KDE Plasma `.colors` theme importer (`color-schemes/`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::terminal::rgb_to_hex;
use crate::theme::importers::ThemeImporter;
use crate::theme::store::collect_themes_in_dir;
use crate::theme::{sanitize_ini_value, Theme, ThemeError, MAX_THEME_BYTES};

const BUILD_PREFIX: &str = match option_env!("KUATIAR_PREFIX") {
    Some(v) => v,
    None => "/usr/local",
};

pub struct PlasmaThemeImporter;

impl PlasmaThemeImporter {
    #[must_use]
    pub fn search_dirs() -> Vec<PathBuf> {
        let mut dirs = Vec::new();
        if let Some(data) = dirs::data_local_dir() {
            dirs.push(data.join("color-schemes"));
        }
        dirs.push(Path::new(BUILD_PREFIX).join("share").join("color-schemes"));

        let xdg_data_dirs =
            env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
        for base in env::split_paths(&xdg_data_dirs) {
            if !base.as_os_str().is_empty() {
                let candidate = base.join("color-schemes");
                if !dirs.contains(&candidate) {
                    dirs.push(candidate);
                }
            }
        }
        dirs
    }

    fn find_file(name: &str) -> Option<PathBuf> {
        for dir in Self::search_dirs() {
            let exact = dir.join(format!("{name}.colors"));
            if exact.is_file() {
                return Some(exact);
            }
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("colors") {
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

    #[must_use]
    pub fn parse_plasma_colors(content: &str, source_name: &str) -> Theme {
        let mut section = String::new();
        let mut raw: HashMap<String, String> = HashMap::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
                continue;
            }
            if let Some(hdr) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                section = hdr.trim().to_string();
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                if let Some(clean_val) = sanitize_ini_value(v) {
                    raw.insert(format!("{section}.{}", k.trim()), clean_val);
                }
            }
        }

        let mut base = Theme::builtin_default();
        base.name = raw
            .get("General.Name")
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| sanitize_ini_value(source_name).unwrap_or_else(|| "plasma".into()));

        let groups: [(&[&str], &str, &[&str]); 11] = [
            (
                &["Colors:View.ForegroundNormal"],
                "default",
                &["default", "file", "white"],
            ),
            (
                &["Colors:View.BackgroundNormal"],
                "bg_normal",
                &["bg_normal"],
            ),
            (&["Colors:View.BackgroundAlternate"], "bg_alt", &["bg_alt"]),
            (
                &["Colors:View.ForegroundInactive"],
                "gray",
                &["gray", "muted", "title_5"],
            ),
            (
                &[
                    "Colors:Window.ForegroundInactive",
                    "Colors:View.ForegroundInactive",
                ],
                "border",
                &["border"],
            ),
            (
                &["Colors:View.ForegroundLink"],
                "info",
                &["link", "folder", "title_2", "info", "blue"],
            ),
            (
                &["Colors:View.DecorationFocus"],
                "title_0",
                &[
                    "highlight",
                    "title_0",
                    "title_1",
                    "title_3",
                    "title_4",
                    "cyan",
                ],
            ),
            (
                &["Colors:View.ForegroundPositive"],
                "success",
                &["success", "green"],
            ),
            (
                &["Colors:View.ForegroundNeutral"],
                "warning",
                &["object", "warning", "yellow"],
            ),
            (
                &["Colors:View.ForegroundNegative"],
                "error",
                &["error", "critical", "red"],
            ),
            (
                &["Colors:View.ForegroundVisited"],
                "debug",
                &["debug", "magenta"],
            ),
        ];

        for (keys, fallback_tok, targets) in groups {
            let resolved = keys
                .iter()
                .find_map(|k| raw.get(*k).and_then(|v| rgb_to_hex(v)))
                .unwrap_or_else(|| base.colors[fallback_tok].clone());
            for target in targets {
                base.colors.insert((*target).to_string(), resolved.clone());
            }
        }

        base
    }
}

impl ThemeImporter for PlasmaThemeImporter {
    fn source_name(&self) -> &'static str {
        "KDE Plasma"
    }

    fn list_available(&self) -> Vec<(String, String)> {
        let mut found = HashMap::new();
        for dir in Self::search_dirs() {
            collect_themes_in_dir(&dir, &["colors"], &mut found);
        }
        found.into_iter().collect()
    }

    fn import_by_name(&self, name: &str) -> Result<Theme, ThemeError> {
        let path = Self::find_file(name).ok_or_else(|| ThemeError::NotFound(name.to_string()))?;
        let meta = fs::metadata(&path).map_err(|source| ThemeError::Io {
            path: path.display().to_string(),
            source,
        })?;
        if meta.len() > MAX_THEME_BYTES as u64 {
            return Err(ThemeError::Oversized(path.display().to_string()));
        }
        let content = fs::read_to_string(&path).map_err(|source| ThemeError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
        Ok(Self::parse_plasma_colors(&content, stem))
    }
}
