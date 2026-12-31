//! @file widgets/code.rs
//! @brief Syntax-labeled fenced `Code` block widget aligned 1:1 with `CodeDTO`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::CodeDTO;

use crate::engine::{Reporter, Widget};
use crate::primitives::{
    Box, BoxSource, BoxStyle, CellStyle, Row, RowSource, RowStyle, Span, SpanRole,
};
use crate::terminal::{visible_width, wrap_visible};
use crate::theme::symbols::{BLOCK_GUTTER_SEP, BLOCK_LEFT_BAR};

#[derive(Debug, Clone)]
pub struct Code<'a> {
    pub code: &'a str,
    pub language: Option<&'a str>,
    pub line_numbers: bool,
    pub level: usize,
    pub width: Option<usize>,
}

impl<'a> Code<'a> {
    #[must_use]
    pub fn new(code: &'a str) -> Self {
        Self {
            code,
            language: None,
            line_numbers: false,
            level: 1,
            width: None,
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a CodeDTO) -> Self {
        Self::from_parts(
            &dto.code,
            dto.language.as_deref(),
            dto.line_numbers,
            dto.level,
        )
    }

    #[must_use]
    pub fn from_parts(
        code: &'a str,
        language: Option<&'a str>,
        line_numbers: bool,
        level: usize,
    ) -> Self {
        Self {
            code,
            language,
            line_numbers,
            level,
            width: None,
        }
    }

    #[must_use]
    pub const fn with_language(mut self, language: Option<&'a str>) -> Self {
        self.language = language;
        self
    }

    #[must_use]
    pub const fn with_line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    #[must_use]
    pub const fn with_level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }

    #[must_use]
    pub const fn with_width(mut self, width: Option<usize>) -> Self {
        self.width = width;
        self
    }

    #[must_use]
    pub fn to_dto(&self) -> CodeDTO {
        CodeDTO::new(self.code, self.language.map(ToString::to_string))
            .with_level(self.level)
            .with_line_numbers(self.line_numbers)
    }
}

impl Widget for Code<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }

        let fallback_width = reporter.terminal_width(self.level);
        let lang_opt = self.language.map(str::trim).filter(|s| !s.is_empty());
        let style = BoxStyle {
            width: self.width,
            pad_left: 2,
            pad_right: 0,
            pad_top: usize::from(lang_opt.is_none()),
            pad_bottom: 1,
            bg_token: Some("bg_alt".to_string()),
            left_bar_char: Some(BLOCK_LEFT_BAR.to_string()),
            left_bar_token: Some("border".to_string()),
            row: RowStyle {
                indent: self.level,
                ..Default::default()
            },
            ..Default::default()
        };

        let inner_w = style.inner_width(fallback_width);
        let code_area_w = inner_w.saturating_sub(2).max(1);
        let theme = reporter.theme();
        let expanded_code = self.code.replace('\t', "    ");
        let raw_lines: Vec<&str> = expanded_code.trim_end_matches('\n').split('\n').collect();
        let num_width = raw_lines.len().max(1).to_string().len();

        let mut rows = Vec::with_capacity(style.pad_top + raw_lines.len() + style.pad_bottom + 2);
        rows.extend(std::iter::repeat_n(Row::default(), style.pad_top));

        if let Some(lang) = lang_opt {
            let tag_text = format!(" {lang} ");
            let tag_bg = theme.tint_color("bg_alt", "#000000", 0.15);
            let tag_style = CellStyle {
                fg: Some("muted".to_string()),
                bg: Some(tag_bg),
                ..Default::default()
            };
            rows.push(Row::new(
                RowSource::Text(&tag_text, tag_style),
                RowStyle::new(
                    0,
                    crate::primitives::TextAlign::Right,
                    Some(inner_w),
                    CellStyle::default(),
                ),
            ));
        }

        for (idx, code_line) in raw_lines.iter().enumerate() {
            if self.line_numbers {
                let gutter_str =
                    format!("{:>width$} {BLOCK_GUTTER_SEP} ", idx + 1, width = num_width);
                let gutter_w = visible_width(&gutter_str);
                let code_w = code_area_w.saturating_sub(gutter_w).max(1);
                let blank_gutter = " ".repeat(gutter_w);
                for (wrap_idx, segment) in wrap_visible(code_line, code_w).into_iter().enumerate() {
                    let prefix = if wrap_idx == 0 {
                        gutter_str.as_str()
                    } else {
                        blank_gutter.as_str()
                    };
                    let spans = [
                        Span::new(prefix, SpanRole::Token("muted".into())),
                        Span::new(segment, SpanRole::Plain),
                    ];
                    rows.push(Row::new(
                        RowSource::Spans(&spans, theme),
                        RowStyle::default(),
                    ));
                }
            } else {
                for segment in wrap_visible(code_line, code_area_w) {
                    rows.push(Row::new(
                        RowSource::Text(&segment, CellStyle::default()),
                        RowStyle::default(),
                    ));
                }
            }
        }

        rows.extend(std::iter::repeat_n(Row::default(), style.pad_bottom));

        Box::new(BoxSource::Rows(rows), style).render_to(reporter, fallback_width);
    }
}
