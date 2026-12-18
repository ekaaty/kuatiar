# Project Licensing Overview

This repository follows the **REUSE Specification (v3.3)** for machine-readable
copyright and licensing metadata. Full license texts are stored in the
`LICENSES/` directory.

## Applicable Licenses

- **Source Code, Shell/Make/CMake Wrappers & Build Definitions:**
  Licensed under the **Apache License 2.0** (`Apache-2.0`).
  Full text: `LICENSES/Apache-2.0.txt`

- **Color Theme Templates (`themes/*.colors`, `themes/*.colorscheme`):**
  Licensed under the **MIT License** (`MIT`).
  Full text: `LICENSES/MIT.txt`

- **Documentation, Security Policy & Agent Guides:**
  Licensed under the **Creative Commons Attribution 4.0 International** (`CC-BY-4.0`).
  Full text: `LICENSES/CC-BY-4.0.txt`

## Verification

Every file in this repository carries explicit `SPDX-FileCopyrightText` and
`SPDX-License-Identifier` tags (either inline or declared in `REUSE.toml`).
Compliance can be verified at any time by running:

    reuse lint
