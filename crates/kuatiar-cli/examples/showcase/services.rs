//! @file examples/showcase/services.rs
//! @brief Systemd units, caution alert, diagnostic code block, and container table for `showcase`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_cli::{
    Alert, AlertType, Code, ReportEngine, Row, RowSource, RowStyle, Span, SpanRole, Table,
    TableStyleConfig, Text,
};
use kuatiar_protocols::outputs::v1::{ColAlign, ColumnSpec};
use kuatiar_protocols::SemanticType;

fn highlight_container_name(ui: &ReportEngine, full_name: &str) -> String {
    let parts: Vec<&str> = full_name.split('-').collect();
    if parts.len() == 3 {
        let spans = [
            Span::new(format!("{}-", parts[0]), SpanRole::Plain),
            Span::from_type(parts[1], SemanticType::Warning),
            Span::new(format!("-{}", parts[2]), SpanRole::Plain),
        ];
        return Row::new(RowSource::Spans(&spans, &ui.theme), RowStyle::default())
            .render(&ui.theme, ui.is_rich());
    }
    full_name.to_string()
}

fn highlight_container_status(ui: &ReportEngine, status: &str) -> String {
    if let Some((prefix, rest)) = status.split_once("healthy") {
        let spans = [
            Span::new(prefix, SpanRole::Plain),
            Span::from_type("healthy", SemanticType::Success),
            Span::new(rest, SpanRole::Plain),
        ];
        return Row::new(RowSource::Spans(&spans, &ui.theme), RowStyle::default())
            .render(&ui.theme, ui.is_rich());
    }
    status.to_string()
}

pub fn render(ui: &mut ReportEngine) {
    ui.render(&Text::title("Services Statuses", 1));

    let svc_headers = [
        ColumnSpec {
            label: "Unit".into(),
            align: ColAlign::Left,
        },
        ColumnSpec {
            label: "State".into(),
            align: ColAlign::Left,
        },
        ColumnSpec {
            label: "PID".into(),
            align: ColAlign::Right,
        },
        ColumnSpec {
            label: "Memory".into(),
            align: ColAlign::Right,
        },
        ColumnSpec {
            label: "CPU Time".into(),
            align: ColAlign::Right,
        },
    ];
    let svc_rows = vec![
        vec![
            "docker.service".into(),
            ui.bold("active (running)", "success"),
            "1184".into(),
            "642.0 MiB".into(),
            "01:42:18".into(),
        ],
        vec![
            "sshd.service".into(),
            ui.bold("active (running)", "success"),
            "-".into(),
            "1.8 MiB".into(),
            "00:03:51".into(),
        ],
        vec![
            "wireguard@wg0.service".into(),
            ui.bold("active (running)", "success"),
            "942".into(),
            "12.4 MiB".into(),
            "00:00:02".into(),
        ],
        vec![
            "cron.service".into(),
            ui.bold("failed (exit-code)", "error"),
            "—".into(),
            "0 B".into(),
            "00:00:00".into(),
        ],
    ];
    ui.render(
        &Table::new("Systemd Units", &svc_headers, &svc_rows).with_style(TableStyleConfig {
            title_level: 2,
            ..Default::default()
        }),
    );

    ui.render(
        &Alert::new(
            AlertType::Caution,
            "Unit `cron.service` is in failed state. Run diagnostic commands below:",
            true,
        )
        .with_level(2),
    );
    ui.render(&Text::body("", 0));
    ui.render(
        &Code::new("systemctl status cron.service --no-pager\njournalctl -u cron.service -n 20")
            .with_language(Some("shell"))
            .with_line_numbers(true)
            .with_level(2),
    );
    ui.render(&Text::body("", 0));

    ui.render(&Text::title("Running Containers", 1));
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

    let rows: Vec<Vec<String>> = raw_containers
        .iter()
        .map(|(name, id, image, status)| {
            vec![
                highlight_container_name(ui, name),
                ui.color(id, "debug"),
                ui.color(image, "cyan"),
                highlight_container_status(ui, status),
            ]
        })
        .collect();

    let headers = [
        ColumnSpec {
            label: "Names".into(),
            align: ColAlign::Left,
        },
        ColumnSpec {
            label: "Container ID".into(),
            align: ColAlign::Left,
        },
        ColumnSpec {
            label: "Image".into(),
            align: ColAlign::Left,
        },
        ColumnSpec {
            label: "Status".into(),
            align: ColAlign::Left,
        },
    ];
    ui.render(
        &Table::new("Docker Containers", &headers, &rows).with_style(TableStyleConfig {
            title_level: 2,
            ..Default::default()
        }),
    );
}
