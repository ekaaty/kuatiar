//! @file engine/protocol.rs
//! @brief Zero-clone `kuatiar.outputs.v1` JSONL stream consumer (`ReportProtocol`).
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_protocols::outputs::v1::{
    AlertDTO, BadgeDTO, CodeDTO, FlowDTO, ListDTO, OutputDTO, OutputEnvelope, ProgressDTO,
    PropertyListDTO, QuoteDTO, RawDataDTO, StatusDTO, TableDTO, TextDTO,
};
use kuatiar_protocols::OUTPUT_SCHEMA;

use crate::engine::{Reporter, Widget};
use crate::theme::Theme;
use crate::widgets::{
    Alert, Badge, Code, Flow, List, Progress, PropertyList, Quote, RawData, Status, Table, Text,
};

pub struct ReportProtocol;

impl ReportProtocol {
    /// Parses and renders a single JSONL line from a `kuatiar.outputs.v1` stream.
    ///
    /// Returns `Ok(true)` if a valid envelope was processed, `Ok(false)` if the line
    /// was empty or `StateDTO`, or an error description if the schema/JSON was invalid.
    pub fn ingest_line<R: Reporter + ?Sized>(reporter: &mut R, line: &str) -> Result<bool, String> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Ok(false);
        }

        let envelope: OutputEnvelope =
            serde_json::from_str(trimmed).map_err(|err| format!("Invalid JSONL payload: {err}"))?;

        if envelope.schema != OUTPUT_SCHEMA {
            return Err(format!(
                "Unsupported pipe protocol schema: {}",
                envelope.schema
            ));
        }

        Self::render_envelope(reporter, &envelope);
        Ok(true)
    }

    /// Renders a `kuatiar.outputs.v1` `OutputEnvelope` onto `reporter`.
    pub fn render_envelope<R: Reporter + ?Sized>(reporter: &mut R, envelope: &OutputEnvelope) {
        if reporter.is_json() {
            reporter.emit_envelope(envelope);
            return;
        }
        Self::render_dto(reporter, &envelope.payload);
    }

    /// Dispatches a single `OutputDTO` variant to its aligned widget without cloning fields.
    pub fn render_dto<R: Reporter + ?Sized>(reporter: &mut R, dto: &OutputDTO) {
        match dto {
            OutputDTO::Text {
                text,
                role,
                level,
                token,
                uppercase,
            } => {
                Text::from_parts(text, *role, *level, *token, *uppercase).render(reporter);
            }
            OutputDTO::Quote {
                text,
                citation,
                level,
            } => {
                Quote::from_parts(text, citation.as_deref(), *level).render(reporter);
            }
            OutputDTO::Code {
                code,
                language,
                line_numbers,
                level,
            } => {
                Code::from_parts(code, language.as_deref(), *line_numbers, *level).render(reporter);
            }
            OutputDTO::Badge { text, icon, token } => {
                Badge::from_parts(text, icon.as_deref(), *token).render(reporter);
            }
            OutputDTO::Status {
                kind,
                message,
                level,
                stderr,
            } => {
                Status::from_parts(*kind, message, *level, *stderr).render(reporter);
            }
            OutputDTO::Alert {
                kind,
                title,
                text,
                compact,
                stderr,
            } => {
                let widget = Alert::from_parts(*kind, title.as_deref(), text, *compact, *stderr);
                if *stderr {
                    let mut forwarder = StderrForwarder(reporter);
                    widget.render(&mut forwarder);
                } else {
                    widget.render(reporter);
                }
            }
            OutputDTO::Progress {
                role,
                value,
                max,
                label,
                token,
                ..
            } => {
                Progress::from_parts(*role, *value, *max, label.as_deref(), *token)
                    .render(reporter);
            }
            OutputDTO::PropertyList { entries, level } => {
                PropertyList::new(entries, *level).render(reporter);
            }
            OutputDTO::List {
                ordered,
                items,
                level,
                symbol,
            } => {
                List::from_parts(*ordered, items, *level, symbol.as_deref()).render(reporter);
            }
            OutputDTO::Table {
                title,
                headers,
                rows,
            } => {
                Table::from_parts(title, headers, rows).render(reporter);
            }
            OutputDTO::Flow { label, nodes, .. } => {
                Flow::from_parts(label.as_deref(), nodes).render(reporter);
            }
            OutputDTO::RawData { payload } => {
                RawData::new(payload).render(reporter);
            }
            OutputDTO::State { .. } => {}
        }
    }

    pub fn emit_text<R: Reporter + ?Sized>(reporter: &mut R, dto: TextDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_quote<R: Reporter + ?Sized>(reporter: &mut R, dto: QuoteDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_code<R: Reporter + ?Sized>(reporter: &mut R, dto: CodeDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_badge<R: Reporter + ?Sized>(reporter: &mut R, dto: BadgeDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_status<R: Reporter + ?Sized>(reporter: &mut R, dto: StatusDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_alert<R: Reporter + ?Sized>(reporter: &mut R, dto: AlertDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_progress<R: Reporter + ?Sized>(reporter: &mut R, dto: ProgressDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_property_list<R: Reporter + ?Sized>(reporter: &mut R, dto: PropertyListDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_list<R: Reporter + ?Sized>(reporter: &mut R, dto: ListDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_table<R: Reporter + ?Sized>(reporter: &mut R, dto: TableDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_flow<R: Reporter + ?Sized>(reporter: &mut R, dto: FlowDTO) {
        reporter.emit_output(dto);
    }

    pub fn emit_raw_data<R: Reporter + ?Sized>(reporter: &mut R, dto: RawDataDTO) {
        reporter.emit_output(dto);
    }
}

struct StderrForwarder<'a, R: ?Sized>(&'a mut R);

impl<R: Reporter + ?Sized> Reporter for StderrForwarder<'_, R> {
    fn theme(&self) -> &Theme {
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

    fn write_stdout_raw(&mut self, text: &str) {
        self.0.write_stderr_raw(text);
    }

    fn write_stderr(&mut self, text: &str) {
        self.0.write_stderr(text);
    }

    fn write_stderr_raw(&mut self, text: &str) {
        self.0.write_stderr_raw(text);
    }

    fn flush(&mut self) {
        self.0.flush();
    }
}
