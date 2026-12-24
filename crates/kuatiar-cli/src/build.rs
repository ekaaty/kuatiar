//! @file build.rs
//! @brief Propagates build-time PREFIX and SYSCONFDIR paths to `kuatiar` via rustc-env.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=PREFIX");
    println!("cargo:rerun-if-env-changed=SYSCONFDIR");

    let prefix = env::var("PREFIX").unwrap_or_else(|_| "/usr/local".to_string());
    let sysconfdir = env::var("SYSCONFDIR").unwrap_or_else(|_| {
        if prefix == "/usr" {
            "/etc".to_string()
        } else {
            format!("{prefix}/etc")
        }
    });

    println!("cargo:rustc-env=KUATIAR_PREFIX={prefix}");
    println!("cargo:rustc-env=KUATIAR_SYSCONFDIR={sysconfdir}");
}
