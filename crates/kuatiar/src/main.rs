//! @file main.rs
//! @brief Native executable entry point.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

mod cli;
mod commands;
mod pipe;

use std::process;

use clap::Parser;

fn main() {
    let args = cli::Cli::parse();
    let mut reporter = cli::build_reporter(&args);

    if args.pipe {
        pipe::run_pipe(&mut reporter);
        return;
    }

    let Some(cmd) = args.command else {
        eprintln!("kuatiar: missing subcommand or --pipe flag (try --help)");
        process::exit(2);
    };

    commands::dispatch(&mut reporter, cmd);
}
