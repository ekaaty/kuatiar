//! @file examples/showcase/system.rs
//! @brief Host properties, notice status, raw JSON snapshot, quote, and disk tables for `showcase`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use kuatiar_cli::{
    Progress, PropertyList, Quote, RawData, ReportEngine, Status, Table, TableStyleConfig, Text,
};
use kuatiar_protocols::outputs::v1::{ColAlign, ColumnSpec, PropertyEntry, StatusType};
use kuatiar_protocols::SemanticType;
use serde::Serialize;

#[derive(Serialize)]
struct HostSnapshot<'a> {
    hostname: &'a str,
    os: &'a str,
    processor: &'a str,
    kernel: &'a str,
    load: [f64; 3],
    memory_used_gib: f64,
    memory_total_gib: f64,
}

pub fn render(ui: &mut ReportEngine) {
    ui.render(&Text::title("System Info", 1));

    let host_props = [
        PropertyEntry {
            key: "Static Hostname".into(),
            value: "srv-node01.example.internal".into(),
            semantic_type: Some(SemanticType::Default),
        },
        PropertyEntry {
            key: "Operat. System".into(),
            value: "Debian GNU/Linux 13 (trixie)".into(),
            semantic_type: None,
        },
        PropertyEntry {
            key: "Architecture".into(),
            value: "x86_64".into(),
            semantic_type: None,
        },
        PropertyEntry {
            key: "Kernel".into(),
            value: "Linux 6.12.122+deb13-amd64".into(),
            semantic_type: None,
        },
        PropertyEntry {
            key: "Processor".into(),
            value: "AMD EPYC 7763 (8 vCPU)".into(),
            semantic_type: Some(SemanticType::Success),
        },
        PropertyEntry {
            key: "Load".into(),
            value: "0.42 (1m), 0.31 (5m), 0.27 (15m)".into(),
            semantic_type: Some(SemanticType::Success),
        },
        PropertyEntry {
            key: "Memory".into(),
            value: "7.4GiB used, 24.6GiB avail, 32GiB total".into(),
            semantic_type: Some(SemanticType::Success),
        },
    ];
    ui.render(&PropertyList::new(&host_props, 2));

    ui.render(&Text::title("Raw Data", 2));
    let snapshot = HostSnapshot {
        hostname: "srv-node01.example.internal",
        os: "Debian GNU/Linux 13 (trixie)",
        processor: "AMD EPYC 7763 (8 vCPU)",
        kernel: "Linux 6.12.122+deb13-amd64",
        load: [0.42, 0.31, 0.27],
        memory_used_gib: 7.4,
        memory_total_gib: 32.0,
    };
    ui.render(&RawData::new(&snapshot).with_level(3));
    ui.render(&Text::rule(2, None));
    ui.render(&Status::new(
        StatusType::Notice,
        "Telemetry sampled from systemd-hostnamed and /proc/meminfo",
        3,
    ));
    ui.render(&Text::body("", 0));

    ui.render(
        &Quote::new(
            "Baseline latency remains within SLA across all NUMA nodes.",
            3,
        )
        .with_citation("SRE Weekly Digest"),
    );

    ui.render(&Text::title("Disks Statistics", 1));
    let disk_headers = [
        ColumnSpec {
            label: "Mount".into(),
            align: ColAlign::Left,
        },
        ColumnSpec {
            label: "Capacity".into(),
            align: ColAlign::Left,
        },
        ColumnSpec {
            label: "Used".into(),
            align: ColAlign::Right,
        },
        ColumnSpec {
            label: "Size (Used / Total)".into(),
            align: ColAlign::Right,
        },
    ];
    let disk_rows = vec![
        vec![
            "/".into(),
            Progress::capacity(72.0, 100.0, None)
                .with_width(26)
                .format_inline(&ui.theme, ui.is_rich()),
            ui.bold("72%", "warning"),
            "36G / 50G".into(),
        ],
        vec![
            "/boot/efi".into(),
            Progress::capacity(8.0, 100.0, None)
                .with_width(26)
                .format_inline(&ui.theme, ui.is_rich()),
            ui.color("8%", "success"),
            "41M / 512M".into(),
        ],
        vec![
            "/var/lib/docker".into(),
            Progress::capacity(35.0, 100.0, None)
                .with_width(26)
                .format_inline(&ui.theme, ui.is_rich()),
            ui.color("35%", "success"),
            "175G / 500G".into(),
        ],
    ];
    ui.render(
        &Table::new("Disk Usage", &disk_headers, &disk_rows).with_style(TableStyleConfig {
            title_level: 2,
            ..Default::default()
        }),
    );
}
