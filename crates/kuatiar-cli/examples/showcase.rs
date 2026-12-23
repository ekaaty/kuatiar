//! @file showcase.rs
//! @brief Server telemetry, disk I/O, systemd units, and container status dashboard.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;
use std::process;

use kuatiar_cli::symbols::{
    ALERT_CAUTION_ICON, BLOCK_LEFT_BAR, FLUX_ARROW, LINE_CHAR_SOLID_STRONG, LINE_CHAR_SOLID_THIN,
};
use kuatiar_cli::wrap_visible;
use kuatiar_cli::{
    CellStyle, CodeBox, CodeBoxOptions, ConsoleReporter, Line, LineSource, LineStyle, ListItem,
    ListMarker, Pill, Span, SpanRole, Surface, SurfaceSource, SurfaceStyle, TableData, TableRow,
    TableStyleConfig, TextAlign, Theme, Widget,
};
use serde::Serialize;

#[derive(Serialize)]
struct HostSnapshot<'a> {
    hostname: &'a str,
    os: &'a str,
    architecture: &'a str,
    kernel: &'a str,
    uptime: &'a str,
    load: [f64; 3],
    memory_used_gib: f64,
    memory_total_gib: f64,
}

fn capacity_bar(ui: &ConsoleReporter, percent: usize, width: usize) -> String {
    let pct = percent.min(100);
    let filled = (pct * width) / 100;
    let empty = width.saturating_sub(filled);
    let token = if pct >= 90 {
        "error"
    } else if pct >= 70 {
        "warning"
    } else {
        "info"
    };

    if !ui.is_rich() {
        return format!("{}{}", "━".repeat(filled), "─".repeat(empty));
    }

    let mut line = Line::new(
        LineSource::RepeatedGlyph(LINE_CHAR_SOLID_STRONG, filled, CellStyle::new(token, false)),
        LineStyle::default(),
    );
    let track = Line::new(
        LineSource::RepeatedGlyph(LINE_CHAR_SOLID_THIN, empty, CellStyle::new("border", false)),
        LineStyle::default(),
    );
    line.cells.extend(track.cells);
    line.render(&ui.theme, true)
}

fn kv_line(ui: &ConsoleReporter, key: &str, value_spans: &[Span]) -> String {
    let mut k = Span::new(format!("{key}: "), SpanRole::Token("warning".into()));
    k.style.cell.bold = true;

    let mut all = Vec::with_capacity(1 + value_spans.len());
    all.push(k);
    all.extend_from_slice(value_spans);

    Line::new(
        LineSource::Spans(&all, &ui.theme),
        LineStyle::new(2, TextAlign::Left, None, CellStyle::default()),
    )
    .render(&ui.theme, ui.is_rich())
}

fn highlight_container_name(ui: &ConsoleReporter, full_name: &str) -> String {
    let parts: Vec<&str> = full_name.split('-').collect();
    if parts.len() == 3 {
        let spans = [
            Span::new(format!("{}-", parts[0]), SpanRole::Plain),
            Span::new(parts[1], SpanRole::Token("warning".into())),
            Span::new(format!("-{}", parts[2]), SpanRole::Plain),
        ];
        return Line::new(LineSource::Spans(&spans, &ui.theme), LineStyle::default())
            .render(&ui.theme, ui.is_rich());
    }
    full_name.to_string()
}

fn highlight_container_status(ui: &ConsoleReporter, status: &str) -> String {
    if let Some((prefix, rest)) = status.split_once("healthy") {
        let spans = [
            Span::new(prefix, SpanRole::Plain),
            Span::new("healthy", SpanRole::Token("success".into())),
            Span::new(rest, SpanRole::Plain),
        ];
        return Line::new(LineSource::Spans(&spans, &ui.theme), LineStyle::default())
            .render(&ui.theme, ui.is_rich());
    }
    status.to_string()
}

fn render_cron_alert(ui: &mut ConsoleReporter) {
    let fallback_width = ui.terminal_width(2);
    let style = SurfaceStyle {
        width: None,
        pad_left: 2,
        pad_right: 2,
        pad_top: 1,
        pad_bottom: 1,
        bg_token: Some("error".to_string()),
        tint_alpha: Some(0.16),
        left_bar_char: Some(BLOCK_LEFT_BAR.to_string()),
        left_bar_token: Some("error".to_string()),
        line: LineStyle {
            indent: 2,
            ..Default::default()
        },
    };

    let header_text = if ui.is_rich() {
        format!("{ALERT_CAUTION_ICON} CAUTION:")
    } else {
        "[CAUTION]".to_string()
    };
    let mut header = Span::new(header_text, SpanRole::Token("error".into()));
    header.style.cell.bold = true;

    let body = "Unit `cron.service` is in failed state. Run diagnostic commands below:";
    let prefix = format!("{} ", header.text);
    let inner_w = style.inner_width(fallback_width);

    let mut lines = vec![Line::default()];
    for (idx, raw) in wrap_visible(&format!("{prefix}{body}"), inner_w)
        .into_iter()
        .enumerate()
    {
        if idx == 0 {
            let rest = raw.strip_prefix(&prefix).unwrap_or("");
            let spans = [
                header.clone(),
                Span::new(format!(" {rest}"), SpanRole::Plain),
            ];
            lines.push(Line::new(
                LineSource::Spans(&spans, &ui.theme),
                LineStyle::default(),
            ));
        } else {
            lines.push(Line::new(
                LineSource::Text(&raw, CellStyle::default()),
                LineStyle::default(),
            ));
        }
    }
    lines.push(Line::default());

    let surface = Surface::new(SurfaceSource::Lines(lines), style);
    for rendered in surface.render(&ui.theme, ui.is_rich(), fallback_width) {
        ui.write_stdout(&rendered);
    }
}

fn render_application_pipeline(ui: &mut ConsoleReporter) {
    let stages = [
        ("Lint", "success"),
        ("Unit Tests", "success"),
        ("Security Audit", "success"),
        ("Building", "warning"),
        ("Deploy", "gray"),
    ];

    let is_rich = ui.is_rich();
    let pills: Vec<String> = stages
        .iter()
        .map(|(label, token)| Pill::new(label, None, token).format_inline(&ui.theme, is_rich))
        .collect();

    let arrow = format!(" {} ", ui.color(FLUX_ARROW, "success"));
    ListItem::new("Application Pipeline:", 1, ListMarker::Status("info")).render(ui);

    let leading_newline = if is_rich { "\n" } else { "" };
    ui.write_stdout(&format!("{leading_newline}    {}\n", pills.join(&arrow)));
}

fn run_dashboard(use_rich: bool) {
    let theme = Theme::default_theme();
    let mut ui = ConsoleReporter::new()
        .with_theme(theme.clone())
        .with_rich(use_rich);

    // 1. System Info
    ui.title("System Info", 1);

    let sys_entries: [(&str, Vec<Span>); 11] = [
        (
            "Static Hostname",
            vec![Span::new("srv-node01.example.internal", SpanRole::Bold)],
        ),
        (
            "Operat. System",
            vec![Span::new("Debian GNU/Linux 13 (trixie)", SpanRole::Plain)],
        ),
        ("Architecture", vec![Span::new("x86_64", SpanRole::Plain)]),
        (
            "Kernel",
            vec![Span::new("Linux 6.12.122+deb13-amd64", SpanRole::Plain)],
        ),
        (
            "Processor",
            vec![
                Span::new("AMD EPYC 7763 ", SpanRole::Plain),
                Span::new("(8 vCPU)", SpanRole::Token("success".into())),
            ],
        ),
        (
            "Logged User",
            vec![
                Span::new("sysadmin ", SpanRole::Plain),
                Span::new("pts/0", SpanRole::Token("info".into())),
                Span::new(" 2026-12-22 08:15 ", SpanRole::Plain),
                Span::new(
                    "(2001:db8:85a3::8a2e:370:7334)",
                    SpanRole::Token("muted".into()),
                ),
            ],
        ),
        (
            "Uptime",
            vec![Span::new(
                "4 weeks, 2 days, 14 hours, 22 minutes",
                SpanRole::Plain,
            )],
        ),
        (
            "Load",
            vec![
                Span::new("0.42", SpanRole::Token("success".into())),
                Span::new(" (1m), ", SpanRole::Token("muted".into())),
                Span::new("0.31", SpanRole::Token("success".into())),
                Span::new(" (5m), ", SpanRole::Token("muted".into())),
                Span::new("0.27", SpanRole::Token("success".into())),
                Span::new(" (15m)", SpanRole::Token("muted".into())),
            ],
        ),
        (
            "Processes",
            vec![
                Span::new("142", SpanRole::Token("success".into())),
                Span::new(" (root), ", SpanRole::Token("muted".into())),
                Span::new("96", SpanRole::Token("success".into())),
                Span::new(" (user), ", SpanRole::Token("muted".into())),
                Span::new("238", SpanRole::Token("success".into())),
                Span::new(" (total)", SpanRole::Token("muted".into())),
            ],
        ),
        (
            "Memory",
            vec![
                Span::new("7.4Gi", SpanRole::Token("success".into())),
                Span::new(" used, ", SpanRole::Token("muted".into())),
                Span::new("24Gi", SpanRole::Token("success".into())),
                Span::new(" avail, ", SpanRole::Token("muted".into())),
                Span::new("32Gi", SpanRole::Token("success".into())),
                Span::new(" total", SpanRole::Token("muted".into())),
            ],
        ),
        (
            "Tuned Profile",
            vec![Span::new(
                "throughput-performance",
                SpanRole::Token("info".into()),
            )],
        ),
    ];

    for (idx, (key, spans)) in sys_entries.iter().enumerate() {
        if idx == 5 {
            ui.write_stdout("");
        }
        ui.write_stdout(&kv_line(&ui, key, spans));
    }

    // 2. Disks Statistics
    ui.title("Disks Statistics", 1);

    let disk_usage = TableData {
        title: "Disk Usage".to_string(),
        headers: vec![
            "Mount".to_string(),
            "Capacity".to_string(),
            "Used".to_string(),
            "Size (Used / Total)".to_string(),
        ],
        rows: vec![
            TableRow::from_cols([
                "/",
                &capacity_bar(&ui, 72, 26),
                &ui.bold("72%", "warning"),
                "36G / 50G",
            ]),
            TableRow::from_cols([
                "/boot/efi",
                &capacity_bar(&ui, 8, 26),
                &ui.color(" 8%", "info"),
                "41M / 512M",
            ]),
            TableRow::from_cols([
                "/var/lib/docker",
                &capacity_bar(&ui, 35, 26),
                &ui.color("35%", "info"),
                "175G / 500G",
            ]),
        ],
    };
    ui.table_with_style(
        &disk_usage,
        &TableStyleConfig {
            title_level: 2,
            ..Default::default()
        },
    );

    let disk_io = TableData {
        title: "Disk I/O Consume".to_string(),
        headers: vec![
            "Device".to_string(),
            "tps".to_string(),
            "kB_read/s".to_string(),
            "kB_w+d/s".to_string(),
            "kB_read".to_string(),
            "kB_w+d".to_string(),
        ],
        rows: vec![
            TableRow::from_cols([
                "nvme0n1",
                "48.12",
                "1940.50",
                "312.40",
                "6128490100",
                "984120450",
            ]),
            TableRow::from_cols(["nvme0n1p1", "0.04", "1.12", "0.05", "18420", "9420"]),
            TableRow::from_cols([
                "nvme1n1",
                "12.65",
                "420.18",
                "615.90",
                "1490231800",
                "2184901200",
            ]),
        ],
    };
    ui.table_with_style(
        &disk_io,
        &TableStyleConfig {
            title_level: 2,
            ..Default::default()
        },
    );

    // 3. Services Statuses
    ui.title("Services Statuses", 1);

    let services = TableData {
        title: "Systemd Units".to_string(),
        headers: vec![
            "Unit".to_string(),
            "State".to_string(),
            "PID".to_string(),
            "Memory".to_string(),
            "CPU Time".to_string(),
        ],
        rows: vec![
            TableRow::from_cols([
                "docker.service",
                &ui.bold("active (running)", "success"),
                "1184",
                "642.0 MiB",
                "01:42:18",
            ]),
            TableRow::from_cols([
                "sshd.service",
                &ui.bold("active (running)", "success"),
                "942",
                "12.4 MiB",
                "00:03:51",
            ]),
            TableRow::from_cols([
                "wg-quick@wg0.service",
                &ui.bold("active (exited)", "success"),
                "—",
                "1.8 MiB",
                "00:00:02",
            ]),
            TableRow::from_cols([
                "cron.service",
                &ui.bold("failed (exit-code)", "error"),
                "—",
                "0 B",
                "00:00:00",
            ]),
        ],
    };
    ui.table_with_style(
        &services,
        &TableStyleConfig {
            title_level: 2,
            ..Default::default()
        },
    );

    render_cron_alert(&mut ui);
    ui.write_stdout("");
    ui.render(&CodeBox::new(
        "systemctl status cron.service --no-pager\njournalctl -u cron.service --since \"1 hour ago\" --no-pager",
        CodeBoxOptions {
            language: Some("shell"),
            line_numbers: false,
            level: 2,
            width: None,
        },
    ));

    // 4. Running Containers
    ui.title("Running Containers", 1);

    let raw_containers = [
        (
            "selfheal-monitor-1",
            "f9d48b23e1d9",
            "infra7/selfheal:0.2",
            "Up 5 days (healthy)",
        ),
        (
            "traefik-proxy-1",
            "7e2aba385823",
            "traefik:v2.11",
            "Up 5 days (healthy)",
        ),
        (
            "cups-cupsd-1",
            "17851447edd4",
            "infra7/cups:latest",
            "Up 4 weeks (healthy)",
        ),
        (
            "nextcloud-web-1",
            "3005e2235f06",
            "nginx:1.31-alpine-slim",
            "Up 4 weeks (healthy)",
        ),
        (
            "nextcloud-cron-1",
            "7df596e549f2",
            "infra7/nextcloud:35",
            "Up 4 weeks (healthy)",
        ),
        (
            "nextcloud-memcached-1",
            "9a32fe1d231c",
            "memcached:1.6-alpine",
            "Up 4 weeks (healthy)",
        ),
        (
            "nextcloud-server-1",
            "42bbfcaa3ea8",
            "infra7/nextcloud:35",
            "Up 4 weeks (healthy)",
        ),
        (
            "postgresql-server-1",
            "6533023de003",
            "infra7/postgres:16",
            "Up 4 weeks (healthy)",
        ),
        (
            "collabora-code-1",
            "aef2b7ed5fee",
            "collabora/code",
            "Up 4 weeks (healthy)",
        ),
        (
            "sftpgo-server-1",
            "b9397a7d16c4",
            "drakkan/sftpgo:2.7.x-alpine-slim",
            "Up 4 weeks (healthy)",
        ),
    ];

    let container_rows: Vec<TableRow> = raw_containers
        .iter()
        .map(|(name, id, image, status)| {
            TableRow::from_cols([
                highlight_container_name(&ui, name),
                ui.color(id, "debug"),
                ui.color(image, "cyan"),
                highlight_container_status(&ui, status),
            ])
        })
        .collect();

    let containers = TableData {
        title: "Docker Containers".to_string(),
        headers: vec![
            "Names".to_string(),
            "Container ID".to_string(),
            "Image".to_string(),
            "Status".to_string(),
        ],
        rows: container_rows,
    };
    ui.table_with_style(
        &containers,
        &TableStyleConfig {
            title_level: 2,
            ..Default::default()
        },
    );

    // 5. Application Pipeline & Machine Snapshot
    ui.title("Application Pipeline", 1);
    render_application_pipeline(&mut ui);

    let snapshot = HostSnapshot {
        hostname: "srv-node01.example.internal",
        os: "Debian GNU/Linux 13 (trixie)",
        architecture: "x86_64",
        kernel: "Linux 6.12.122+deb13-amd64",
        uptime: "4w 2d 14h 22m",
        load: [0.42, 0.31, 0.27],
        memory_used_gib: 7.4,
        memory_total_gib: 32.0,
    };
    if ui.json_dump(&snapshot).is_err() {
        process::exit(1);
    }
    ui.write_stdout("");
}

fn main() {
    let plain = env::args().any(|arg| arg == "--plain");
    run_dashboard(!plain);
}
