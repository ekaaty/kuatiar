//! @file widgets/rule.rs
//! @brief Horizontal separator `Rule` widget across indentation levels and stroke styles.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{TextDTO, TextRole};
use kuatiar_protocols::SemanticToken;

use crate::reporter::{Reporter, Widget};
use crate::symbols::{
    LINE_CHAR_DASHED_STRONG, LINE_CHAR_DASHED_THIN, LINE_CHAR_DOTTED_STRONG, LINE_CHAR_DOTTED_THIN,
    LINE_CHAR_SOLID_STRONG, LINE_CHAR_SOLID_THIN, LINE_CHAR_UNDER_STRONG, LINE_CHAR_UNDER_THIN,
};

#[derive(Debug, Clone)]
pub struct Rule<'a> {
    pub level: isize,
    pub color_token: Option<&'a str>,
    pub line_type: Option<&'a str>,
    pub style: Option<&'a str>,
}

impl<'a> Rule<'a> {
    #[must_use]
    pub fn new(
        level: isize,
        color_token: Option<&'a str>,
        line_type: Option<&'a str>,
        style: Option<&'a str>,
    ) -> Self {
        Self {
            level,
            color_token,
            line_type,
            style,
        }
    }
}

impl Widget for Rule<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            let mut dto = TextDTO::new("", TextRole::Rule).with_level(self.level);
            if let Some(tok) = self.color_token.and_then(SemanticToken::from_name) {
                dto = dto.with_token(tok);
            }
            reporter.emit_output(dto);
            return;
        }
        if self.level < 0 {
            return;
        }
        let ulevel = self.level as usize;
        let default_key = format!("title_{ulevel}");
        let resolved_color = self
            .color_token
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| reporter.theme().get(&default_key, "default"));

        let glyph = resolve_line_glyph(ulevel, self.line_type, self.style);
        let rendered_line = format!(" {}", glyph.repeat(reporter.terminal_width(ulevel)));
        let formatted = reporter.format_message(&rendered_line, ulevel, resolved_color);
        reporter.write_stdout(&formatted);
    }
}

fn resolve_line_glyph(ulevel: usize, line_type: Option<&str>, style: Option<&str>) -> &'static str {
    let resolved_type = line_type
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| match ulevel {
            0 => "under".to_string(),
            1 => "solid".to_string(),
            2 => "dashed".to_string(),
            _ => "dotted".to_string(),
        });

    let resolved_style = style
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if ulevel == 0 || ulevel == 1 {
                "strong".to_string()
            } else {
                "thin".to_string()
            }
        });

    match (resolved_type.as_str(), resolved_style.as_str()) {
        ("under", "strong") => LINE_CHAR_UNDER_STRONG,
        ("under", "thin") => LINE_CHAR_UNDER_THIN,
        ("dashed", "strong") => LINE_CHAR_DASHED_STRONG,
        ("dashed", "thin") => LINE_CHAR_DASHED_THIN,
        ("dotted", "strong") => LINE_CHAR_DOTTED_STRONG,
        ("dotted", "thin") => LINE_CHAR_DOTTED_THIN,
        ("solid", "strong") => LINE_CHAR_SOLID_STRONG,
        _ => LINE_CHAR_SOLID_THIN,
    }
}
