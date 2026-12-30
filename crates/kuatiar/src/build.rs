//! @file build.rs
//! @brief Embeds Git tag version into `kuatiar-bin` when available, falling back to `CARGO_PKG_VERSION`.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let repo_root = Path::new(&manifest_dir)
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new("."));

    let git_head = repo_root.join(".git/HEAD");
    let git_tags = repo_root.join(".git/refs/tags");
    if git_head.exists() {
        println!("cargo:rerun-if-changed={}", git_head.display());
    }
    if git_tags.exists() {
        println!("cargo:rerun-if-changed={}", git_tags.display());
    }

    let pkg_ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());
    let git_ver = Command::new("git")
        .arg("-C")
        .arg(repo_root)
        .args(["describe", "--tags", "--always", "--dirty"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .trim()
                .trim_start_matches('v')
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .unwrap_or(pkg_ver);

    println!("cargo:rustc-env=KUATIAR_VERSION={git_ver}");
}
