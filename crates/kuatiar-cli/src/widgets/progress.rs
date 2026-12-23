//! @file widgets/progress.rs
//! @brief Percentage `Progress` widget composed atop `Bar` with side/inside/hidden percentage and threshold bands.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::ProgressDTO;
use kuatiar_protocols::SemanticToken;

use crate::primitives::{CellStyle, Line, LineSource, LineStyle};
use crate::reporter::{Reporter, Widget};
use crate::style::contrast_foreground;
use crate::theme::Theme;
use crate::widgets::bar::{Bar, BarDirection, BarOptions, BarStyle};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PercentPlacement {
    #[default]
    Side,
    Inside,
    Hidden,
}

#[derive(Debug, Clone)]
pub struct ProgressOptions<'a> {
    pub max: f64,
    pub label: Option<&'a str>,
    pub percent_placement: PercentPlacement,
    pub embedded: bool,
    pub width: usize,
    pub color_token: &'a str,
    /// Percentage threshold (`0.0..=100.0`) at which the bar switches to `"warning"`.
    pub soft_threshold: Option<f64>,
    /// Percentage threshold (`0.0..=100.0`) at which the bar switches to `"error"`.
    pub hard_threshold: Option<f64>,
    /// Ordered `(percent, color_token)` bands (`0.0..=100.0`), overriding soft/hard thresholds when non-empty.
    pub thresholds: &'a [(f64, &'a str)],
}

impl Default for ProgressOptions<'_> {
    fn default() -> Self {
        Self {
            max: 100.0,
            label: None,
            percent_placement: PercentPlacement::Side,
            embedded: false,
            width: 24,
            color_token: "highlight",
            soft_threshold: None,
            hard_threshold: None,
            thresholds: &[],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Progress<'a> {
    pub value: f64,
    pub options: ProgressOptions<'a>,
}

impl<'a> Progress<'a> {
    #[must_use]
    pub fn new(value: f64, options: ProgressOptions<'a>) -> Self {
        Self { value, options }
    }
}

impl Widget for Progress<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        let opts = &self.options;
        let safe_max = if opts.max <= 0.0 { 100.0 } else { opts.max };
        let ratio = (self.value / safe_max).clamp(0.0, 1.0);
        let pct = (ratio * 100.0).round() as u32;
        let active_token = resolve_progress_token(f64::from(pct), opts);

        if reporter.is_json() {
            let sem_token =
            SemanticToken::from_name(active_token).unwrap_or(SemanticToken::Highlight);
            reporter.emit_output(ProgressDTO::new(
                Some(self.value),
                                                  safe_max,
                                                  opts.label.map(ToString::to_string),
                                                  sem_token,
            ));
            return;
        }

        let bar_str = match opts.percent_placement {
            PercentPlacement::Inside => render_inside_percent_bar(
                reporter.theme(),
                                                                  reporter.is_rich(),
                                                                  opts.width,
                                                                  ratio,
                                                                  pct,
                                                                  active_token,
            ),
            PercentPlacement::Side | PercentPlacement::Hidden => Bar::new(BarOptions {
                direction: BarDirection::Horizontal,
                style: BarStyle::Fractional,
                length: opts.width,
                fill_ratio: ratio,
                color_token: active_token,
                track_token: "border",
                ..Default::default()
            })
            .build_horizontal_line()
            .render(reporter.theme(), reporter.is_rich()),
        };

        let pct_suffix = match opts.percent_placement {
            PercentPlacement::Side => format!(" {pct:>3}%"),
            PercentPlacement::Inside | PercentPlacement::Hidden => String::new(),
        };

        let label_prefix = opts
        .label
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s} "))
        .unwrap_or_default();

        let composed = format!("{label_prefix}[{bar_str}]{pct_suffix}");
        if opts.embedded {
            reporter.write_stdout(&composed);
        } else {
            reporter.write_stdout(&format!("  {composed}"));
        }
    }
}

fn render_inside_percent_bar(
    theme: &Theme,
    use_rich: bool,
    width: usize,
    ratio: f64,
    pct: u32,
    active_token: &str,
) -> String {
    let len = width.max(6);
    let mut bar_line = Bar::new(BarOptions {
        direction: BarDirection::Horizontal,
        style: BarStyle::Fractional,
        length: len,
        fill_ratio: ratio,
        fill_glyph: Some("█"),
                                track_glyph: Some("─"),
                                color_token: active_token,
                                track_token: "border",
                                level: 0,
    })
    .build_horizontal_line();

    let badge = format!(" {pct}% ");
    let badge_chars: Vec<char> = badge.chars().collect();
    let start = len.saturating_sub(badge_chars.len()) / 2;
    let filled_cells = ((ratio * (len as f64)).round() as usize).min(len);
    let fill_hex = theme.get(active_token, active_token);
    let fill_fg = contrast_foreground(fill_hex);

    for (offset, ch) in badge_chars.into_iter().enumerate() {
        let pos = start + offset;
        if pos >= bar_line.cells.len() {
            break;
        }
        bar_line.cells[pos].ch = ch;
        bar_line.cells[pos].width = 1;
        bar_line.cells[pos].style = if pos < filled_cells {
            CellStyle {
                fg: Some(fill_fg.to_string()),
                bg: Some(fill_hex.to_string()),
                bold: true,
                ..Default::default()
            }
        } else {
            CellStyle {
                fg: Some("default".to_string()),
                bold: true,
                ..Default::default()
            }
        };
    }

    Line::new(LineSource::Cells(bar_line.cells), LineStyle::default()).render(theme, use_rich)
}

fn resolve_progress_token<'a>(pct: f64, opts: &'a ProgressOptions<'a>) -> &'a str {
    if !opts.thresholds.is_empty() {
        let mut chosen = opts.color_token;
        for &(limit, tok) in opts.thresholds {
            if pct >= limit {
                chosen = tok;
            }
        }
        return chosen;
    }
    if let Some(hard) = opts.hard_threshold {
        if pct >= hard {
            return "error";
        }
    }
    if let Some(soft) = opts.soft_threshold {
        if pct >= soft {
            return "warning";
        }
    }
    opts.color_token
}
