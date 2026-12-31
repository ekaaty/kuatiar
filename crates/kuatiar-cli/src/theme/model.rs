//! @file theme/model.rs
//! @brief Unified `Theme` model (`colors`, `styles`, `symbols`), tinting, and adaptive contrast.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::Path;

use kuatiar_protocols::SemanticType;
use owo_colors::Style;
use thiserror::Error;

use crate::config::KuatiarConfig;
use crate::terminal::{is_light_hex, parse_hex_rgb, parse_style_expr, TerminalBackground};
use crate::theme::defaults::{DEFAULT_PALETTE, MAX_THEME_BYTES, STYLE_DEFAULTS};
use crate::theme::store;
use crate::theme::symbols::SymbolSet;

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
    pub colors: HashMap<String, String>,
    pub styles: HashMap<String, String>,
    pub symbols: SymbolSet,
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
            symbols: SymbolSet::default(),
        }
    }

    #[must_use]
    pub fn get<'a>(&'a self, token: &str, fallback: &'a str) -> &'a str {
        self.colors
            .get(token)
            .or_else(|| self.colors.get(fallback))
            .map_or(fallback, String::as_str)
    }

    #[must_use]
    pub fn color_for_type(&self, semantic_type: SemanticType) -> &str {
        self.get(semantic_type.as_str(), "#fcfcfc")
    }

    #[must_use]
    pub fn style_for_type(&self, semantic_type: SemanticType) -> Style {
        self.resolve_style(semantic_type.as_str())
    }

    #[must_use]
    pub fn parse_semantic_type(raw: &str, fallback: SemanticType) -> SemanticType {
        SemanticType::from_name(raw).unwrap_or(fallback)
    }

    /// Ensures the `default` foreground color remains legible against the host terminal background.
    pub fn adapt_to_terminal(&mut self, bg: TerminalBackground) {
        let fg = self.get("default", "#fcfcfc");
        match bg {
            TerminalBackground::Dark if !is_light_hex(fg) => {
                self.colors
                    .insert("default".to_string(), "#fcfcfc".to_string());
            }
            TerminalBackground::Light if is_light_hex(fg) => {
                self.colors
                    .insert("default".to_string(), "#232629".to_string());
            }
            _ => {}
        }
    }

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

    #[must_use]
    pub fn from_ini_str(content: &str, source_name: &str) -> Self {
        let mut section = String::new();
        let mut raw: HashMap<String, String> = HashMap::new();
        let mut symbol_entries: HashMap<String, String> = HashMap::new();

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
                let key = k.trim();
                if let Some(clean_val) = sanitize_ini_value(v) {
                    if section == "Symbols" || section == "Kuatiar:Symbols" {
                        symbol_entries.insert(key.to_string(), clean_val);
                    } else {
                        raw.insert(format!("{section}.{key}"), clean_val);
                    }
                }
            }
        }

        let mut base = Self::builtin_default();
        base.name = raw
            .get("General.Name")
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| sanitize_ini_value(source_name).unwrap_or_else(|| "custom".into()));

        for (full_key, val) in &raw {
            if let Some(tok) = full_key.strip_prefix("Colors.") {
                base.colors.insert(tok.to_string(), val.clone());
            } else if let Some(tok) = full_key.strip_prefix("Styles.") {
                base.styles.insert(tok.to_string(), val.clone());
            }
        }

        base.symbols.apply_ini_map(&symbol_entries);
        base
    }

    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ThemeError> {
        let p = path.as_ref();
        let content = read_bounded_file(p, MAX_THEME_BYTES)?;
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("custom");
        Ok(Self::from_ini_str(&content, stem))
    }

    #[must_use]
    pub fn to_ini_string(&self) -> String {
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
        self.symbols.write_ini_section(&mut out);
        out
    }

    #[must_use]
    pub fn default_theme() -> Self {
        let cfg = KuatiarConfig::load();
        let mut theme = store::resolve_theme(&cfg.active_theme, &SymbolSet::default())
            .unwrap_or_else(|_| Self::builtin_default());
        theme.adapt_to_terminal(TerminalBackground::detect());
        theme
    }
}

pub(crate) fn read_bounded_file(path: &Path, max_bytes: usize) -> Result<String, ThemeError> {
    let pre_meta = fs::metadata(path).map_err(|source| ThemeError::Io {
        path: path.display().to_string(),
        source,
    })?;
    if !pre_meta.file_type().is_file() {
        return Err(ThemeError::Io {
            path: path.display().to_string(),
            source: std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "theme path is not a regular file",
            ),
        });
    }

    let file = fs::File::open(path).map_err(|source| ThemeError::Io {
        path: path.display().to_string(),
        source,
    })?;
    let opened_meta = file.metadata().map_err(|source| ThemeError::Io {
        path: path.display().to_string(),
        source,
    })?;
    if !opened_meta.file_type().is_file() {
        return Err(ThemeError::Io {
            path: path.display().to_string(),
            source: std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "theme path is not a regular file",
            ),
        });
    }

    let mut buf = Vec::new();
    let bytes_read = file
        .take((max_bytes as u64) + 1)
        .read_to_end(&mut buf)
        .map_err(|source| ThemeError::Io {
            path: path.display().to_string(),
            source,
        })?;
    if bytes_read > max_bytes {
        return Err(ThemeError::Oversized(path.display().to_string()));
    }
    String::from_utf8(buf).map_err(|err| ThemeError::Io {
        path: path.display().to_string(),
        source: std::io::Error::new(std::io::ErrorKind::InvalidData, err),
    })
}

pub(crate) fn sanitize_ini_value(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.len() > MAX_INI_VALUE_LEN || trimmed.chars().any(char::is_control) {
        return None;
    }
    Some(trimmed.to_string())
}
