//! @file bar.rs
//! @brief Horizontal and vertical `Bar` widget composed from `Rule` glyph runs.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use crate::primitives::{Cell, CellStyle, Line, LineSource, LineStyle};
use crate::reporter::{Reporter, Widget};
use crate::symbols::{
    BAR_HORIZ_BLOCKS, BAR_VERT_BLOCKS, BAR_VERT_STRONG, BAR_VERT_THIN, LINE_CHAR_SOLID_STRONG,
    LINE_CHAR_SOLID_THIN,
};
use crate::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarDirection {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarStyle {
    #[default]
    Strong,
    Thin,
    Fractional,
}

#[derive(Debug, Clone)]
pub struct BarOptions<'a> {
    pub direction: BarDirection,
    pub style: BarStyle,
    pub length: usize,
    pub fill_ratio: f64,
    pub fill_glyph: Option<&'a str>,
    pub track_glyph: Option<&'a str>,
    pub color_token: &'a str,
    pub track_token: &'a str,
    pub level: usize,
}

impl Default for BarOptions<'_> {
    fn default() -> Self {
        Self {
            direction: BarDirection::Horizontal,
            style: BarStyle::Strong,
            length: 24,
            fill_ratio: 1.0,
            fill_glyph: None,
            track_glyph: None,
            color_token: "highlight",
            track_token: "border",
            level: 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Bar<'a> {
    pub options: BarOptions<'a>,
}

impl<'a> Bar<'a> {
    #[must_use]
    pub fn new(options: BarOptions<'a>) -> Self {
        Self { options }
    }

    #[must_use]
    pub(crate) fn build_horizontal_line(&self) -> Line {
        let opts = &self.options;
        let ratio = opts.fill_ratio.clamp(0.0, 1.0);
        let len = opts.length.max(1);
        let (whole, partial) = bar_segments(ratio, len);

        let full_glyph = opts.fill_glyph.unwrap_or(match opts.style {
            BarStyle::Strong => LINE_CHAR_SOLID_STRONG,
            BarStyle::Thin => LINE_CHAR_SOLID_THIN,
            BarStyle::Fractional => BAR_HORIZ_BLOCKS[7],
        });
        let empty_glyph = opts.track_glyph.unwrap_or(match opts.style {
            BarStyle::Strong | BarStyle::Thin => LINE_CHAR_SOLID_THIN,
            BarStyle::Fractional => " ",
        });

        let fg_style = CellStyle::new(opts.color_token, false);
        let bg_style = CellStyle::new(opts.track_token, false);

        let mut line = Line::new(
            LineSource::RepeatedGlyph(full_glyph, whole, fg_style.clone()),
            LineStyle::default(),
        );
        let mut used = whole;

        if opts.style == BarStyle::Fractional {
            if let Some(idx) = partial {
                line.cells
                    .extend(Cell::glyph(BAR_HORIZ_BLOCKS[idx], fg_style));
                used += 1;
            }
        }

        let empty = Line::new(
            LineSource::RepeatedGlyph(empty_glyph, len.saturating_sub(used), bg_style),
            LineStyle::default(),
        );
        line.cells.extend(empty.cells);
        line
    }
}

impl Widget for Bar<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            let ratio = self.options.fill_ratio.clamp(0.0, 1.0);
            let tok = kuatiar_protocols::SemanticToken::from_name(self.options.color_token)
            .unwrap_or(kuatiar_protocols::SemanticToken::Highlight);
            reporter.emit_output(kuatiar_protocols::outputs::v1::ProgressDTO::new(
                Some(ratio * 100.0),
                                                                                  100.0,
                                                                                  None,
                                                                                  tok,
            ));
            return;
        }
        let rendered = match self.options.direction {
            BarDirection::Horizontal => self
                .build_horizontal_line()
                .render(reporter.theme(), reporter.is_rich()),
            BarDirection::Vertical => {
                render_vertical_bar(reporter.theme(), reporter.is_rich(), &self.options)
            }
        };
        let indent = "  ".repeat(self.options.level);
        for line in rendered.lines() {
            reporter.write_stdout(&format!("{indent}{line}"));
        }
    }
}

fn bar_segments(ratio: f64, len: usize) -> (usize, Option<usize>) {
    let exact = ratio * (len as f64);
    let whole = (exact.floor() as usize).min(len);
    let rem = exact - (whole as f64);
    let partial = (whole < len && rem > 0.0).then(|| ((rem * 8.0).floor() as usize).min(7));
    (whole, partial)
}

fn render_vertical_bar(theme: &Theme, use_rich: bool, opts: &BarOptions<'_>) -> String {
    let ratio = opts.fill_ratio.clamp(0.0, 1.0);
    let len = opts.length.max(1);
    let (whole, partial) = bar_segments(ratio, len);

    let full_glyph = opts.fill_glyph.unwrap_or(match opts.style {
        BarStyle::Strong => BAR_VERT_STRONG,
        BarStyle::Thin => BAR_VERT_THIN,
        BarStyle::Fractional => BAR_VERT_BLOCKS[7],
    });
    let fg_style = CellStyle::new(opts.color_token, false);

    let mut rows = Vec::with_capacity(len);
    let top_empty = len.saturating_sub(whole + usize::from(partial.is_some()));
    rows.extend(std::iter::repeat_n(" ".to_string(), top_empty));
    if let Some(idx) = partial {
        let glyph = if opts.style == BarStyle::Fractional {
            BAR_VERT_BLOCKS[idx]
        } else {
            BAR_VERT_THIN
        };
        rows.push(
            Line::new(
                LineSource::RepeatedGlyph(glyph, 1, fg_style.clone()),
                LineStyle::default(),
            )
            .render(theme, use_rich),
        );
    }
    for _ in 0..whole {
        rows.push(
            Line::new(
                LineSource::RepeatedGlyph(full_glyph, 1, fg_style.clone()),
                LineStyle::default(),
            )
            .render(theme, use_rich),
        );
    }
    rows.join("\n")
}
