//! @file defaults.rs
//! @brief Built-in semantic fallback palette and typographic modifiers when no external color scheme is active.
//!
//! SPDX-FileCopyrightText: 2026 Christian Tosta
//! SPDX-License-Identifier: Apache-2.0

pub const MAX_THEME_BYTES: usize = 65_536;

pub const DEFAULT_PALETTE: [(&str, &str); 30] = [
    ("default", "#fcfcfc"),
    ("bg_normal", "#232629"),
    ("bg_alt", "#31363b"),
    ("gray", "#a1a9b1"),
    ("muted", "#a1a9b1"),
    ("border", "#6c737a"),
    ("highlight", "#3daee9"),
    ("link", "#1d99f3"),
    ("folder", "#1d99f3"),
    ("file", "#fcfcfc"),
    ("object", "#f67400"),
    ("title_0", "#3daee9"),
    ("title_1", "#3daee9"),
    ("title_2", "#1d99f3"),
    ("title_3", "#3daee9"),
    ("title_4", "#3daee9"),
    ("title_5", "#a1a9b1"),
    ("info", "#1d99f3"),
    ("success", "#27ae60"),
    ("warning", "#f67400"),
    ("error", "#da4453"),
    ("critical", "#da4453"),
    ("debug", "#9b59b6"),
    ("red", "#da4453"),
    ("green", "#27ae60"),
    ("yellow", "#f67400"),
    ("blue", "#1d99f3"),
    ("magenta", "#9b59b6"),
    ("cyan", "#3daee9"),
    ("white", "#fcfcfc"),
];

pub const STYLE_DEFAULTS: [(&str, &str); 21] = [
    ("default", "none"),
    ("gray", "none"),
    ("muted", "none"),
    ("border", "none"),
    ("highlight", "bold"),
    ("link", "bold"),
    ("folder", "none"),
    ("file", "none"),
    ("object", "none"),
    ("title_0", "bold"),
    ("title_1", "bold"),
    ("title_2", "bold"),
    ("title_3", "dim"),
    ("title_4", "dim"),
    ("title_5", "dim"),
    ("info", "none"),
    ("success", "bold"),
    ("warning", "bold"),
    ("error", "bold"),
    ("critical", "bold"),
    ("debug", "italic"),
];
