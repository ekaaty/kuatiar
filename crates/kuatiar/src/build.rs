//! @file build.rs
//! @brief Propagates workspace version and build-time Git revision into `KUATIAR_VERSION`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=../../Cargo.toml");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/refs");

    let pkg_version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());
    let expected_tag_prefix = format!("v{pkg_version}");

    let git_describe = Command::new("git")
        .args(["describe", "--tags", "--match", "v*"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());

    let version = match git_describe {
        Some(desc)
            if desc == expected_tag_prefix
                || desc.starts_with(&format!("{expected_tag_prefix}-")) =>
        {
            desc.trim_start_matches('v').to_string()
        }
        _ => {
            let short_sha = Command::new("git")
                .args(["rev-parse", "--short", "HEAD"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());

            match short_sha {
                Some(sha) if !sha.is_empty() => format!("{pkg_version}-dev+{sha}"),
                _ => pkg_version,
            }
        }
    };

    println!("cargo:rustc-env=KUATIAR_VERSION={version}");
}
