//! @file protocol.rs
//! @brief JSONL semantic event emitter, `kuatiar.outputs.v1` consumer, and output mode resolver.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;

pub use kuatiar_protocols::outputs::v1::{
    ColAlign, ColumnSpec, FlowNode, ListEntry, OutputDTO, OutputEnvelope, PropertyEntry,
    StatusKind, TextRole,
};
pub use kuatiar_protocols::{OUTPUT_SCHEMA, PROTOCOL_VERSION};
use kuatiar_protocols::SemanticToken;
use serde_json::Value;

use crate::primitives::{Line, LineSource, LineStyle, Span, SpanRole, TextAlign};
use crate::reporter::{ConsoleReporter, Reporter, Widget};
use crate::style::{strip_ansi, visible_width};
use crate::symbols::FLUX_ARROW;
use crate::widgets::{
    Alert, AlertKind, Blockquote, CodeBox, CodeBoxOptions, JsonDump, ListItem, ListMarker, Pill,
    Progress, ProgressOptions, Rule, TableData, TableRow, TableStyleConfig, TitleOptions,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Auto,
    Rich,
    Plain,
    Json,
}

impl OutputMode {
    #[must_use]
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "rich" | "ansi" => Self::Rich,
            "plain" | "text" => Self::Plain,
            "json" | "jsonl" | "gui" => Self::Json,
            _ => Self::Auto,
        }
    }

    #[must_use]
    pub fn from_env() -> Self {
        Self::parse(&env::var("KUATIAR_OUTPUT").unwrap_or_default())
    }
}

impl ConsoleReporter {
    pub fn emit_event(&mut self, event: &str, payload: Value) {
        Reporter::emit_event(self, event, payload);
    }

    pub fn emit_envelope(&mut self, envelope: &OutputEnvelope) {
        Reporter::emit_envelope(self, envelope);
    }

    pub fn emit_output(&mut self, payload: impl Into<OutputDTO>) {
        Reporter::emit_output(self, payload);
    }

    /// Renders a `kuatiar.outputs.v1` `OutputEnvelope` onto this reporter.
    ///
    /// When the reporter is itself configured in JSON mode, the envelope is
    /// forwarded verbatim on stdout. Otherwise, its payload is rendered using
    /// the corresponding terminal primitive or widget.
    pub fn render_envelope(&mut self, envelope: &OutputEnvelope) {
        if self.is_json() {
            self.emit_envelope(envelope);
            return;
        }
        self.render_output_dto(&envelope.payload);
    }

    /// Renders a single `OutputDTO` variant onto this terminal reporter without cloning fields.
    pub fn render_output_dto(&mut self, dto: &OutputDTO) {
        match dto {
            OutputDTO::Text {
                text,
                role,
                level,
                token,
                uppercase,
            } => self.render_text_parts(text, *role, *level, *token, *uppercase),
            OutputDTO::Quote {
                text,
                citation,
                level,
            } => self.render_quote_parts(text, citation.as_deref(), *level),
            OutputDTO::Code {
                code,
                language,
                line_numbers,
                level,
            } => self.render_code_parts(code, language.as_deref(), *line_numbers, *level),
            OutputDTO::Badge { text, icon, token } => {
                Pill::new(text, icon.as_deref(), token.as_str()).render(self);
            }
            OutputDTO::Status {
                kind,
                message,
                level,
                stderr,
            } => self.render_status_parts(*kind, message, *level, *stderr),
            OutputDTO::Alert {
                kind,
                title,
                text,
                compact,
                stderr,
            } => self.render_alert_parts(*kind, title.as_deref(), text, *compact, *stderr),
            OutputDTO::Progress {
                value,
                max,
                label,
                token,
                ..
            } => self.render_progress_parts(*value, *max, label.as_deref(), *token),
            OutputDTO::PropertyList { entries, level } => {
                self.render_property_list_parts(entries, *level);
            }
            OutputDTO::List {
                ordered,
                items,
                level,
                symbol,
            } => self.render_list_parts(*ordered, items, *level, symbol.as_deref()),
            OutputDTO::Table {
                title,
                headers,
                rows,
            } => self.render_table_parts(title, headers, rows),
            OutputDTO::Flow { label, nodes, .. } => {
                self.render_flow_parts(label.as_deref(), nodes);
            }
            OutputDTO::RawData { payload } => {
                let _ = JsonDump::new(payload).try_render(self);
            }
            OutputDTO::State { .. } => {
                // Reactive session metadata is consumed by stateful frontends (e.g., QML)
                // and produces no visual terminal output.
            }
        }
    }

    fn render_text_parts(
        &mut self,
        text: &str,
        role: TextRole,
        level: isize,
        token: Option<SemanticToken>,
        uppercase: bool,
    ) {
        let tok_str = token.map(SemanticToken::as_str);
        match role {
            TextRole::Title => {
                self.title_with_options(
                    text,
                    level,
                    TitleOptions {
                        color_token: tok_str,
                        uppercase,
                        ..Default::default()
                    },
                );
            }
            TextRole::Subtitle => {
                self.title_with_options(
                    text,
                    level,
                    TitleOptions {
                        no_rule_after: true,
                        color_token: tok_str,
                        uppercase,
                        ..Default::default()
                    },
                );
            }
            TextRole::Rule => {
                Rule::new(level, tok_str, None, None).render(self);
            }
            TextRole::Body | TextRole::Caption => {
                let indent = level.max(0) as usize;
                let default_tok = if role == TextRole::Caption {
                    "muted"
                } else {
                    "default"
                };
                let body = if uppercase {
                    text.to_uppercase()
                } else {
                    text.to_string()
                };
                let formatted = self.format_message(&body, indent, tok_str.unwrap_or(default_tok));
                self.write_stdout(&formatted);
            }
        }
    }

    fn render_quote_parts(&mut self, text: &str, citation: Option<&str>, level: usize) {
        Blockquote::new(text, level).render(self);
        if let Some(cit) = citation.map(str::trim).filter(|s| !s.is_empty()) {
            let formatted = self.format_message(&format!("— {cit}"), level + 1, "muted");
            self.write_stdout(&formatted);
        }
    }

    fn render_code_parts(
        &mut self,
        code: &str,
        language: Option<&str>,
        line_numbers: bool,
        level: usize,
    ) {
        CodeBox::new(
            code,
            CodeBoxOptions {
                language,
                line_numbers,
                level,
                width: None,
            },
        )
        .render(self);
    }

    fn render_status_parts(
        &mut self,
        kind: StatusKind,
        message: &str,
        level: usize,
        stderr: bool,
    ) {
        let mut item = ListItem::new(message, level, ListMarker::Status(status_kind_name(kind)));
        item.to_stderr = stderr;
        self.render(&item);
    }

    fn render_alert_parts(
        &mut self,
        kind: AlertKind,
        title: Option<&str>,
        text: &str,
        compact: bool,
        stderr: bool,
    ) {
        let composed = match title.map(str::trim).filter(|s| !s.is_empty()) {
            Some(t) => format!("{t}: {text}"),
            None => text.to_string(),
        };
        if stderr {
            let mut forwarder = StderrForwarder(self);
            Alert::new(kind, &composed, compact).render(&mut forwarder);
        } else {
            Alert::new(kind, &composed, compact).render(self);
        }
    }

    fn render_progress_parts(
        &mut self,
        value: Option<f64>,
        max: f64,
        label: Option<&str>,
        token: SemanticToken,
    ) {
        Progress::new(
            value.unwrap_or(0.0),
                      ProgressOptions {
                          max,
                          label,
                          color_token: token.as_str(),
                      ..Default::default()
                      },
        )
        .render(self);
    }

    fn render_property_list_parts(&mut self, entries: &[PropertyEntry], level: usize) {
        for entry in entries {
            let mut key_span = Span::from_token(format!("{}: ", entry.key), SemanticToken::Warning);
            key_span.style.cell.bold = true;
            let val_span = match entry.token {
                Some(tok) => Span::from_token(&entry.value, tok),
                None => Span::new(&entry.value, SpanRole::Plain),
            };
            let line = Line::new(
                LineSource::Spans(&[key_span, val_span], self.theme()),
                                 LineStyle::new(level, TextAlign::Left, None, Default::default()),
            )
            .render(self.theme(), self.is_rich());
            self.write_stdout(&line);
        }
    }

    fn render_list_parts(
        &mut self,
        ordered: bool,
        items: &[ListEntry],
        level: usize,
        symbol: Option<&str>,
    ) {
        for (idx, entry) in items.iter().enumerate() {
            let marker = if ordered {
                ListMarker::Ordered(idx + 1)
            } else {
                ListMarker::Bullet {
                    nested: entry.nested,
                    custom: symbol,
                }
            };
            let mut item = ListItem::new(&entry.text, level, marker);
            if let Some(tok) = entry.token {
                item.token = tok.as_str();
            }
            self.render(&item);
        }
    }

    fn render_table_parts(&mut self, title: &str, headers: &[ColumnSpec], rows: &[Vec<String>]) {
        let col_widths: Vec<usize> = headers
        .iter()
        .enumerate()
        .map(|(i, spec)| {
            let hdr_w = visible_width(&strip_ansi(&spec.label));
            rows.iter()
            .filter_map(|r| r.get(i))
            .map(|c| visible_width(&strip_ansi(c)))
            .fold(hdr_w, usize::max)
        })
        .collect();

        let rendered_headers: Vec<String> = headers
        .iter()
        .enumerate()
        .map(|(i, spec)| align_cell(&strip_ansi(&spec.label), col_widths[i], spec.align))
        .collect();

        let rendered_rows: Vec<TableRow> = rows
        .iter()
        .map(|r| {
            let cols = r.iter().enumerate().map(|(i, cell)| {
                let clean = strip_ansi(cell);
                match headers.get(i) {
                    Some(spec) if spec.align != ColAlign::Left => {
                        align_cell(&clean, col_widths.get(i).copied().unwrap_or(0), spec.align)
                    }
                    _ => clean,
                }
            });
            TableRow::from_cols(cols)
        })
        .collect();

        self.table_with_style(
            &TableData {
                title: title.to_string(),
                              headers: rendered_headers,
                              rows: rendered_rows,
            },
            &TableStyleConfig::default(),
        );
    }

    fn render_flow_parts(&mut self, label: Option<&str>, nodes: &[FlowNode]) {
        if nodes.is_empty() {
            return;
        }
        let is_rich = self.is_rich();
        let pills: Vec<String> = nodes
        .iter()
        .map(|node| {
            Pill::new(&node.label, None, node.token.as_str()).format_inline(self.theme(), is_rich)
        })
        .collect();

        let arrow = format!(" {} ", self.color(FLUX_ARROW, "success"));
        if let Some(lbl) = label.map(str::trim).filter(|s| !s.is_empty()) {
            ListItem::new(lbl, 1, ListMarker::Status("info")).render(self);
        }

        let leading_newline = if is_rich { "\n" } else { "" };
        self.write_stdout(&format!("{leading_newline}    {}\n", pills.join(&arrow)));
    }
}

const fn status_kind_name(kind: StatusKind) -> &'static str {
    match kind {
        StatusKind::Notice => "notice",
        StatusKind::Info => "info",
        StatusKind::Hint => "hint",
        StatusKind::Success => "success",
        StatusKind::Warning => "warning",
        StatusKind::Error => "error",
        StatusKind::Critical => "critical",
        StatusKind::Debug => "debug",
    }
}

fn align_cell(text: &str, width: usize, align: ColAlign) -> String {
    let w = visible_width(text);
    if w >= width {
        return text.to_string();
    }
    let pad = width - w;
    match align {
        ColAlign::Left => text.to_string(),
        ColAlign::Right => format!("{}{text}", " ".repeat(pad)),
        ColAlign::Center => {
            let left = pad / 2;
            let right = pad - left;
            format!("{}{text}{}", " ".repeat(left), " ".repeat(right))
        }
    }
}

struct StderrForwarder<'a>(&'a mut ConsoleReporter);

impl Reporter for StderrForwarder<'_> {
    fn theme(&self) -> &crate::theme::Theme {
        self.0.theme()
    }

    fn is_rich(&self) -> bool {
        self.0.is_rich()
    }

    fn is_json(&self) -> bool {
        self.0.is_json()
    }

    fn terminal_width(&self, level: usize) -> usize {
        self.0.terminal_width(level)
    }

    fn write_stdout(&mut self, text: &str) {
        self.0.write_stderr(text);
    }

    fn write_stderr(&mut self, text: &str) {
        self.0.write_stderr(text);
    }
}
