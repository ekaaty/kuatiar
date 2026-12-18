//! @file theme.rs
//! @brief Semantic theme representation, color mapping, and XDG `themerc` persistence.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use owo_colors::Style;
use thiserror::Error;

pub use crate::defaults::MAX_THEME_BYTES;
use crate::defaults::{DEFAULT_PALETTE, STYLE_DEFAULTS};
use crate::style::{parse_style_expr, rgb_to_hex};

#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("theme {0:?} exceeds maximum size of {MAX_THEME_BYTES} bytes")]
    Oversized(String),
    #[error("invalid theme name {0:?}")]
    InvalidName(String),
    #[error("theme {0:?} not found")]
    NotFound(String),
    #[error("I/O error reading/writing theme {path:?}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    colors: HashMap<String, String>,
    styles: HashMap<String, String>,
}

impl Theme {
    #[must_use]
    pub fn builtin_default() -> Self {
        let colors = DEFAULT_PALETTE
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        let styles = STYLE_DEFAULTS
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        Self {
            name: "Default".to_string(),
            colors,
            styles,
        }
    }

    #[must_use]
    pub fn themerc_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("kuatiar").join("themerc"))
    }

    #[must_use]
    pub fn get<'a>(&'a self, token: &str, fallback: &'a str) -> &'a str {
        if let Some(c) = self.colors.get(token) {
            return c.as_str();
        }
        if let Some(c) = self.colors.get(fallback) {
            return c.as_str();
        }
        fallback
    }

    #[must_use]
    pub fn resolve_style(&self, token_or_expr: &str) -> Style {
        let trimmed = token_or_expr.trim();
        if let Some(hex) = self.colors.get(trimmed) {
            let modifier = self
                .styles
                .get(trimmed)
                .map(String::as_str)
                .unwrap_or("none");
            let combined = if modifier == "none" || modifier.is_empty() {
                hex.clone()
            } else {
                format!("{modifier} {hex}")
            };
            return parse_style_expr(&combined);
        }
        parse_style_expr(trimmed)
    }

    pub fn from_ini_str(content: &str, source_name: &str) -> Self {
        let mut section = String::new();
        let mut raw: HashMap<String, String> = HashMap::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
                continue;
            }
            if let Some(hdr) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                section = hdr.to_string();
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                raw.insert(format!("{section}.{}", k.trim()), v.trim().to_string());
            }
        }

        let name = raw
            .get("General.Name")
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| source_name.to_string());

        let mut base = Self::builtin_default();
        base.name = name;

        if raw.keys().any(|k| k.starts_with("Colors.")) {
            for (full_key, val) in &raw {
                if let Some(tok) = full_key.strip_prefix("Colors.") {
                    base.colors.insert(tok.to_string(), val.clone());
                } else if let Some(tok) = full_key.strip_prefix("Styles.") {
                    base.styles.insert(tok.to_string(), val.clone());
                }
            }
            return base;
        }

        let pick = |keys: &[&str], token: &str| -> String {
            for k in keys {
                if let Some(v) = raw.get(*k) {
                    if let Some(hex) = rgb_to_hex(v) {
                        return hex;
                    }
                }
            }
            base.colors[token].clone()
        };

        let fg = pick(
            &["Colors:View.ForegroundNormal", "Foreground.Color"],
            "default",
        );
        let gray = pick(
            &["Colors:View.ForegroundInactive", "Color0Intense.Color"],
            "gray",
        );
        let border = pick(
            &[
                "Colors:Window.ForegroundInactive",
                "Colors:View.ForegroundInactive",
            ],
            "border",
        );
        let link = pick(&["Colors:View.ForegroundLink", "Color4.Color"], "info");
        let focus = pick(&["Colors:View.DecorationFocus", "Color6.Color"], "title_0");
        let pos = pick(
            &["Colors:View.ForegroundPositive", "Color2.Color"],
            "success",
        );
        let neu = pick(
            &["Colors:View.ForegroundNeutral", "Color3.Color"],
            "warning",
        );
        let neg = pick(&["Colors:View.ForegroundNegative", "Color1.Color"], "error");
        let vis = pick(&["Colors:View.ForegroundVisited", "Color5.Color"], "debug");

        for (k, v) in [
            ("default", fg.clone()),
            ("gray", gray.clone()),
            ("muted", gray.clone()),
            ("border", border),
            ("highlight", focus.clone()),
            ("link", link.clone()),
            ("folder", link.clone()),
            ("file", fg.clone()),
            ("object", neu.clone()),
            ("title_0", focus.clone()),
            ("title_1", focus.clone()),
            ("title_2", link.clone()),
            ("title_3", focus.clone()),
            ("title_4", focus.clone()),
            ("title_5", gray),
            ("info", link.clone()),
            ("success", pos.clone()),
            ("warning", neu.clone()),
            ("error", neg.clone()),
            ("critical", neg.clone()),
            ("debug", vis.clone()),
            ("red", neg),
            ("green", pos),
            ("yellow", neu),
            ("blue", link),
            ("magenta", vis),
            ("cyan", focus),
            ("white", fg),
        ] {
            base.colors.insert(k.to_string(), v);
        }

        for (full_key, val) in &raw {
            if let Some(tok) = full_key.strip_prefix("Kuatiar:Styles.") {
                base.styles.insert(tok.to_string(), val.clone());
            }
        }

        base
    }

    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ThemeError> {
        let p = path.as_ref();
        let meta = fs::metadata(p).map_err(|source| ThemeError::Io {
            path: p.display().to_string(),
            source,
        })?;
        if meta.len() > MAX_THEME_BYTES as u64 {
            return Err(ThemeError::Oversized(p.display().to_string()));
        }
        let content = fs::read_to_string(p).map_err(|source| ThemeError::Io {
            path: p.display().to_string(),
            source,
        })?;
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("custom");
        Ok(Self::from_ini_str(&content, stem))
    }

    pub fn save_to_themerc(&self) -> Result<PathBuf, ThemeError> {
        let dest =
            Self::themerc_path().ok_or_else(|| ThemeError::NotFound("XDG_CONFIG_HOME".into()))?;
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|source| ThemeError::Io {
                path: parent.display().to_string(),
                source,
            })?;
        }
        let mut out = format!(
            "# Generated by kuatiar\n[General]\nName={}\n\n[Colors]\n",
            self.name
        );
        let mut ckeys: Vec<&String> = self.colors.keys().collect();
        ckeys.sort();
        for k in ckeys {
            out.push_str(&format!("{k}={}\n", self.colors[k]));
        }
        out.push_str("\n[Styles]\n");
        let mut skeys: Vec<&String> = self.styles.keys().collect();
        skeys.sort();
        for k in skeys {
            out.push_str(&format!("{k}={}\n", self.styles[k]));
        }
        fs::write(&dest, out).map_err(|source| ThemeError::Io {
            path: dest.display().to_string(),
            source,
        })?;
        Ok(dest)
    }

    #[must_use]
    pub fn default_theme() -> Self {
        if let Some(rc) = Self::themerc_path() {
            if let Ok(t) = Self::from_file(rc) {
                return t;
            }
        }
        Self::builtin_default()
    }
}
