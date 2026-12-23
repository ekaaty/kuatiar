//! @file widgets/codebox.rs
//! @brief Syntax-labeled fenced code block container (`CodeBox`) composed atop `Surface`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::CodeDTO;

use crate::primitives::{
    CellStyle, Line, LineSource, LineStyle, Span, SpanRole, Surface, SurfaceSource, SurfaceStyle,
};
use crate::reporter::{Reporter, Widget};
use crate::style::{visible_width, wrap_visible};
use crate::symbols::{BLOCK_GUTTER_SEP, BLOCK_LEFT_BAR};

#[derive(Debug, Clone, Default)]
pub struct CodeBoxOptions<'a> {
    pub language: Option<&'a str>,
    pub line_numbers: bool,
    pub level: usize,
    pub width: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct CodeBox<'a> {
    pub code: &'a str,
    pub options: CodeBoxOptions<'a>,
}

impl<'a> CodeBox<'a> {
    #[must_use]
    pub fn new(code: &'a str, options: CodeBoxOptions<'a>) -> Self {
        Self { code, options }
    }
}

impl Widget for CodeBox<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        let opts = &self.options;
        if reporter.is_json() {
            reporter.emit_output(
                CodeDTO::new(self.code, opts.language.map(ToString::to_string))
                .with_level(opts.level)
                .with_line_numbers(opts.line_numbers),
            );
            return;
        }

        let fallback_width = reporter.terminal_width(opts.level);
        let lang_opt = opts.language.map(str::trim).filter(|s| !s.is_empty());
        let style = SurfaceStyle {
            width: opts.width,
            pad_left: 2,
            pad_right: 0,
            pad_top: usize::from(lang_opt.is_none()),
            pad_bottom: 1,
            bg_token: Some("bg_alt".to_string()),
            left_bar_char: Some(BLOCK_LEFT_BAR.to_string()),
            left_bar_token: Some("border".to_string()),
            line: LineStyle {
                indent: opts.level,
                ..Default::default()
            },
            ..Default::default()
        };

        let inner_w = style.inner_width(fallback_width);
        let code_area_w = inner_w.saturating_sub(2).max(1);
        let theme = reporter.theme();
        let raw_lines: Vec<&str> = self.code.trim_end_matches('\n').split('\n').collect();
        let num_width = raw_lines.len().max(1).to_string().len();

        let mut lines = Vec::with_capacity(style.pad_top + raw_lines.len() + style.pad_bottom + 2);
        lines.extend(std::iter::repeat_n(Line::default(), style.pad_top));

        if let Some(lang) = lang_opt {
            let tag_text = format!(" {lang} ");
            let tag_bg = theme.tint_color("bg_alt", "#000000", 0.15);
            let tag_style = CellStyle {
                fg: Some("muted".to_string()),
                bg: Some(tag_bg),
                ..Default::default()
            };
            let tag_w = visible_width(&tag_text);
            let left_fill = " ".repeat(inner_w.saturating_sub(tag_w));
            let mut cells = Line::new(
                LineSource::Text(&left_fill, CellStyle::default()),
                                      LineStyle::default(),
            )
            .cells;
            cells.extend(
                Line::new(LineSource::Text(&tag_text, tag_style), LineStyle::default()).cells,
            );
            lines.push(Line::new(LineSource::Cells(cells), LineStyle::default()));
        }

        for (idx, code_line) in raw_lines.iter().enumerate() {
            if opts.line_numbers {
                let gutter_str =
                format!("{:>width$} {BLOCK_GUTTER_SEP} ", idx + 1, width = num_width);
                let gutter_w = gutter_str.chars().count();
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
                    lines.push(Line::new(
                        LineSource::Spans(&spans, theme),
                                         LineStyle::default(),
                    ));
                }
            } else {
                for segment in wrap_visible(code_line, code_area_w) {
                    lines.push(Line::new(
                        LineSource::Text(&segment, CellStyle::default()),
                                         LineStyle::default(),
                    ));
                }
            }
        }

        lines.extend(std::iter::repeat_n(Line::default(), style.pad_bottom));

        Surface::new(SurfaceSource::Lines(lines), style).render_to(reporter, fallback_width);
    }
}
