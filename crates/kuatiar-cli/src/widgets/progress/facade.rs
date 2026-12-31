//! @file widgets/progress/facade.rs
//! @brief Unified `Progress` widget facade aligned 1:1 with `ProgressDTO` with live in-place updates.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{ProgressDTO, ProgressRole};
use kuatiar_protocols::SemanticType;

use crate::engine::{Reporter, Widget};
use crate::terminal::sanitize_plain_inline;
use crate::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PercentPlacement {
    Before,
    #[default]
    After,
    Hidden,
}

#[derive(Debug, Clone)]
pub struct Progress<'a> {
    pub role: ProgressRole,
    pub value: Option<f64>,
    pub max: f64,
    pub label: Option<&'a str>,
    pub semantic_type: SemanticType,
    pub color: Option<&'a str>,
    pub percent_placement: PercentPlacement,
    pub embedded: bool,
    pub live: bool,
    pub width: usize,
    pub soft_threshold: Option<f64>,
    pub hard_threshold: Option<f64>,
    pub thresholds: &'a [(f64, SemanticType)],
}

impl<'a> Progress<'a> {
    #[must_use]
    pub fn new(value: f64, max: f64, label: Option<&'a str>) -> Self {
        Self {
            role: ProgressRole::Progress,
            value: Some(value),
            max,
            label,
            semantic_type: SemanticType::Default,
            color: None,
            percent_placement: PercentPlacement::After,
            embedded: false,
            live: false,
            width: 24,
            soft_threshold: None,
            hard_threshold: None,
            thresholds: &[],
        }
    }

    #[must_use]
    pub fn indeterminate(label: Option<&'a str>) -> Self {
        Self {
            value: None,
            ..Self::new(0.0, 100.0, label)
        }
    }

    #[must_use]
    pub fn capacity(value: f64, max: f64, label: Option<&'a str>) -> Self {
        Self {
            role: ProgressRole::Capacity,
            semantic_type: SemanticType::Success,
            soft_threshold: Some(66.0),
            hard_threshold: Some(90.0),
            ..Self::new(value, max, label)
        }
    }

    #[must_use]
    pub fn from_dto(dto: &'a ProgressDTO) -> Self {
        Self::from_parts(
            dto.role,
            dto.value,
            dto.max,
            dto.label.as_deref(),
            dto.semantic_type,
            dto.color.as_deref(),
        )
    }

    #[must_use]
    pub fn from_parts(
        role: ProgressRole,
        value: Option<f64>,
        max: f64,
        label: Option<&'a str>,
        semantic_type: SemanticType,
        color: Option<&'a str>,
    ) -> Self {
        Self {
            role,
            value,
            max,
            label,
            semantic_type,
            color,
            percent_placement: PercentPlacement::After,
            embedded: false,
            live: false,
            width: 24,
            soft_threshold: None,
            hard_threshold: None,
            thresholds: &[],
        }
    }

    #[must_use]
    pub const fn with_type(mut self, semantic_type: SemanticType) -> Self {
        self.semantic_type = semantic_type;
        self
    }

    #[must_use]
    pub const fn with_color(mut self, color: &'a str) -> Self {
        self.color = Some(color);
        self
    }

    #[must_use]
    pub const fn with_width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    #[must_use]
    pub const fn with_placement(mut self, placement: PercentPlacement) -> Self {
        self.percent_placement = placement;
        self
    }

    #[must_use]
    pub const fn with_embedded(mut self, embedded: bool) -> Self {
        self.embedded = embedded;
        self
    }

    #[must_use]
    pub const fn with_live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    #[must_use]
    pub const fn with_thresholds(mut self, soft: Option<f64>, hard: Option<f64>) -> Self {
        self.soft_threshold = soft;
        self.hard_threshold = hard;
        self
    }

    #[must_use]
    pub const fn with_bands(mut self, thresholds: &'a [(f64, SemanticType)]) -> Self {
        self.thresholds = thresholds;
        self
    }

    #[must_use]
    pub fn format_inline(&self, theme: &Theme, use_rich: bool) -> String {
        let (_, ratio, pct) = self.normalized_metrics();
        let active_color = self.resolve_color_key(f64::from(pct));
        let bar_str = crate::widgets::progress::gauge::render_gauge(
            theme,
            use_rich,
            self.width,
            ratio,
            &active_color,
        );

        let label_prefix = self
            .label
            .map(str::trim_start)
            .map(sanitize_plain_inline)
            .filter(|s| !s.is_empty())
            .map(|s| format!("{s} "))
            .unwrap_or_default();

        if self.role == ProgressRole::Capacity {
            return format!("{label_prefix}{bar_str}");
        }

        let pct_str = if self.value.is_some() {
            format!("{pct:>3}%")
        } else {
            " ---".to_string()
        };

        match self.percent_placement {
            PercentPlacement::Before => format!("{label_prefix}{pct_str} {bar_str}"),
            PercentPlacement::After => format!("{label_prefix}{bar_str} {pct_str}"),
            PercentPlacement::Hidden => format!("{label_prefix}{bar_str}"),
        }
    }

    #[must_use]
    pub fn to_dto(&self) -> ProgressDTO {
        let (safe_max, _, pct) = self.normalized_metrics();
        let active_type = self
            .value
            .map_or(self.semantic_type, |_| self.resolve_type(f64::from(pct)));
        let mut dto = ProgressDTO::with_role(
            self.role,
            self.value,
            safe_max,
            self.label.map(ToString::to_string),
            active_type,
        );
        if let Some(c) = self.color.map(str::trim).filter(|s| !s.is_empty()) {
            dto = dto.with_color(c);
        }
        dto
    }

    fn normalized_metrics(&self) -> (f64, f64, u32) {
        let safe_max = if self.max.is_finite() && self.max > 0.0 {
            self.max
        } else {
            100.0
        };
        let ratio = match self.value {
            Some(v) if v.is_finite() => (v / safe_max).clamp(0.0, 1.0),
            _ => 0.0,
        };
        let pct = ((ratio * 100.0).round() as u32).min(100);
        (safe_max, ratio, pct)
    }

    fn resolve_type(&self, pct: f64) -> SemanticType {
        if !self.thresholds.is_empty() {
            let mut chosen = self.semantic_type;
            for &(limit, sem) in self.thresholds {
                if pct >= limit {
                    chosen = sem;
                }
            }
            return chosen;
        }
        if let Some(hard) = self.hard_threshold {
            if pct >= hard {
                return SemanticType::Error;
            }
        }
        if let Some(soft) = self.soft_threshold {
            if pct >= soft {
                return SemanticType::Warning;
            }
        }
        self.semantic_type
    }

    fn resolve_color_key(&self, pct: f64) -> String {
        if let Some(c) = self.color.map(str::trim).filter(|s| !s.is_empty()) {
            return c.to_string();
        }
        let resolved = self.resolve_type(pct);
        if resolved == SemanticType::Default {
            "highlight".to_string()
        } else {
            resolved.as_str().to_string()
        }
    }
}

impl Widget for Progress<'_> {
    fn render(&self, reporter: &mut (impl Reporter + ?Sized)) {
        if reporter.is_json() {
            reporter.emit_output(self.to_dto());
            return;
        }

        let (_, _, pct) = self.normalized_metrics();
        let composed = self.format_inline(reporter.theme(), reporter.is_rich());
        let line = if self.embedded {
            composed
        } else {
            format!("  {composed}")
        };

        if self.live && reporter.is_rich() {
            let finished = self.value.is_some() && pct >= 100;
            if finished {
                reporter.write_stdout(&format!("\r\x1b[2K{line}"));
            } else {
                reporter.write_stdout_raw(&format!("\r\x1b[2K{line}"));
            }
            reporter.flush();
        } else {
            reporter.write_stdout(&line);
        }
    }
}
