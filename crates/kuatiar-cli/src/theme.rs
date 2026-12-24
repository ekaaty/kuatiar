//! @file theme.rs
//! @brief Semantic theme representation, color mapping, dynamic tinting, and XDG `themerc` persistence.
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
use crate::style::{parse_hex_rgb, parse_style_expr, rgb_to_hex};

use kuatiar_protocols::SemanticToken;

const MAX_INI_VALUE_LEN: usize = 128;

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
        Self {
            name: "Default".to_string(),
            colors: DEFAULT_PALETTE
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect(),
            styles: STYLE_DEFAULTS
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect(),
        }
    }

    #[must_use]
    pub fn themerc_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("kuatiar").join("themerc"))
    }

    #[must_use]
    pub fn get<'a>(&'a self, token: &str, fallback: &'a str) -> &'a str {
        self.colors
            .get(token)
            .or_else(|| self.colors.get(fallback))
            .map_or(fallback, String::as_str)
    }

    /// Blends `base_token` with `overlay_token` using `alpha` (`0.0..=1.0`).
    #[must_use]
    pub fn tint_color(&self, base_token: &str, overlay_token: &str, alpha: f32) -> String {
        let base_hex = self.get(base_token, base_token);
        let overlay_hex = self.get(overlay_token, overlay_token);
        let Some((br, bg, bb)) = parse_hex_rgb(base_hex) else {
            return "#232629".to_string();
        };
        let Some((ar, ag, ab)) = parse_hex_rgb(overlay_hex) else {
            return base_hex.to_string();
        };
        let t = alpha.clamp(0.0, 1.0);
        let mix = |base: u8, overlay: u8| -> u8 {
            ((f32::from(base) * (1.0 - t)) + (f32::from(overlay) * t)).round() as u8
        };
        format!("#{:02x}{:02x}{:02x}", mix(br, ar), mix(bg, ag), mix(bb, ab))
    }

    /// Blends `bg_normal` (`Colors:View.BackgroundNormal`) with `token` using `alpha` (`0.0..=1.0`).
    #[must_use]
    pub fn tint_background(&self, token: &str, alpha: f32) -> String {
        self.tint_color("bg_normal", token, alpha)
    }

    #[must_use]
    pub fn resolve_style(&self, token_or_expr: &str) -> Style {
        let trimmed = token_or_expr.trim();
        if let Some(hex) = self.colors.get(trimmed) {
            let modifier = self.styles.get(trimmed).map_or("none", String::as_str);
            let combined = if modifier == "none" || modifier.is_empty() {
                hex.clone()
            } else {
                format!("{modifier} {hex}")
            };
            return parse_style_expr(&combined);
        }
        parse_style_expr(trimmed)
    }

    /// Resolves a closed protocol `SemanticToken` to its configured hex color in this theme.
    #[must_use]
    pub fn color_for_token(&self, token: SemanticToken) -> &str {
        self.get(token.as_str(), "#fcfcfc")
    }

    /// Resolves a closed protocol `SemanticToken` into an `owo_colors::Style` using theme rules.
    #[must_use]
    pub fn style_for_token(&self, token: SemanticToken) -> Style {
        self.resolve_style(token.as_str())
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
                if let Some(clean_val) = sanitize_ini_value(v) {
                    raw.insert(format!("{section}.{}", k.trim()), clean_val);
                }
            }
        }

        let mut base = Self::builtin_default();
        base.name = raw
            .get("General.Name")
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| sanitize_ini_value(source_name).unwrap_or_else(|| "custom".into()));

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

        let groups: [(&[&str], &str, &[&str]); 11] = [
            (
                &["Colors:View.ForegroundNormal", "Foreground.Color"],
                "default",
                &["default", "file", "white"],
            ),
            (
                &["Colors:View.BackgroundNormal", "Background.Color"],
                "bg_normal",
                &["bg_normal"],
            ),
            (
                &["Colors:View.BackgroundAlternate", "BackgroundIntense.Color"],
                "bg_alt",
                &["bg_alt"],
            ),
            (
                &["Colors:View.ForegroundInactive", "Color0Intense.Color"],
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
                &["Colors:View.ForegroundLink", "Color4.Color"],
                "info",
                &["link", "folder", "title_2", "info", "blue"],
            ),
            (
                &["Colors:View.DecorationFocus", "Color6.Color"],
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
                &["Colors:View.ForegroundPositive", "Color2.Color"],
                "success",
                &["success", "green"],
            ),
            (
                &["Colors:View.ForegroundNeutral", "Color3.Color"],
                "warning",
                &["object", "warning", "yellow"],
            ),
            (
                &["Colors:View.ForegroundNegative", "Color1.Color"],
                "error",
                &["error", "critical", "red"],
            ),
            (
                &["Colors:View.ForegroundVisited", "Color5.Color"],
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

    /// Parses a raw token string into a closed `SemanticToken`, returning `fallback` if unrecognized.
    #[must_use]
    pub fn parse_semantic_token(raw: &str, fallback: SemanticToken) -> SemanticToken {
        SemanticToken::from_name(raw).unwrap_or(fallback)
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

fn sanitize_ini_value(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.len() > MAX_INI_VALUE_LEN || trimmed.chars().any(char::is_control) {
        return None;
    }
    Some(trimmed.to_string())
}
