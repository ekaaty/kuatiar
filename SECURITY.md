# Security Policy

**Maintainer:** Christian Tosta ([@christiantosta](https://github.com) at GitHub)

---

## 1. Supported Versions

Security updates and patches are provided only for the latest minor release (`0.11.x`) and the active development branch (`devel`). Older versions are not maintained and upgrades are strongly recommended.

---

## 2. Reporting a Vulnerability

**Please do NOT report security vulnerabilities through public GitHub issues, discussions, or pull requests.**

To report a vulnerability privately:
1. Navigate to the [**Security**](https://github.com) tab of this repository.
2. Click **"Report a vulnerability"** to open a private GitHub Security Advisory.
3. Include the following details to help reproduce and fix the issue quickly:
   - Affected crate (`kuatiar-protocols`, `kuatiar-cli`, `kuatiar`), file, shell/make/cmake wrapper, or CLI flag;
   - Version/commit hash and target OS/architecture;
   - Step-by-step reproduction instructions or proof-of-concept (PoC);
   - Potential security impact (e.g., command injection in wrappers, path traversal in theme resolution, ANSI escape injection, or denial of service).

> **Fallback Contact:** If GitHub Private Vulnerability Reporting is unavailable, open a minimal public issue asking for a private contact channel **without disclosing any technical details of the flaw**.

---

## 3. Disclosure & Response Timeline

- **Initial Acknowledgment:** Within **5 business days** of receiving the report.
- **Triage & Fix:** Validated vulnerabilities are patched on a private branch, tested against regression suites, and released alongside a coordinated advisory.
- **Coordinated Disclosure:** We follow responsible disclosure practices and ask reporters to allow reasonable time for a patch and downstream distribution updates (e.g., RPM/COPR, crates.io) before public disclosure.

---

## 4. Security Architecture & Metrics

Kuatiar enforces a **fail-closed** security posture, strict user-space execution without privilege escalation, and automated verification gates across every commit:

| Security Control / Metric | Target / Invariant | Mitigated CWEs | Enforcement & Verification |
| :--- | :--- | :--- | :--- |
| **Memory & Buffer Safety (`unsafe` blocks)** | **0** `unsafe` blocks across all workspace crates (`kuatiar-protocols`, `kuatiar-cli`, `kuatiar`) | **CWE-119**, **CWE-120**, **CWE-416**, **CWE-787** | Rust borrow checker + Clippy lints (`make lint`) |
| **Static Analysis & Compiler Warnings** | **0** compiler or Clippy warnings allowed | **CWE-398**, **CWE-561**, **CWE-758** | `cargo clippy --workspace --all-targets -- -D warnings` (`make lint`) |
| **Shell, Make & CMake Wrapper Hardening** | **0** ShellCheck errors/warnings across `sh`, `bash`, `dash`, and `ash`; fail-closed validation on `${ui}` (`[a-zA-Z0-9_]`), `${KUATIAR_FD}` (`3..9`), tokens, decimal numbers, and `--` option delimiters | **CWE-78** (OS Command Injection), **CWE-88** (Argument Injection), **CWE-94** (Code Injection) | `shellcheck -s sh` & `-s bash` (`make lint`) + `tests/test_shell.sh` |
| **Path Traversal & Search Path Integrity** | Theme discovery/import rejects `..`, `/`, and `\` segments outside configured XDG/FHS directories; pager commands reject traversal and shell metacharacters; binary lookup avoids untrusted relative paths in installed helpers | **CWE-22** (Path Traversal), **CWE-426** (Untrusted Search Path) | `theme/store.rs`, `terminal/pager.rs`, `helpers/shell/kuatiar.sh`, and `tests/theme_primitives.rs` |
| **Bounded Resource Consumption** | Theme files capped at **64 KiB** (`MAX_THEME_BYTES`); user config files capped at **16 KiB** (`MAX_CONFIG_BYTES`); `--pipe` JSONL lines capped at **64 KiB** (`MAX_PIPE_EVENT_BYTES`) with oversized-line draining; pending pager buffer capped at **256 KiB** (`MAX_PENDING_BYTES`) | **CWE-400** (Uncontrolled Resource Consumption), **CWE-770** (Allocation without Limits) | `theme/store.rs`, `config.rs`, `terminal/pager.rs`, `crates/kuatiar/src/pipe.rs`, and `tests/pipe_cli.rs` |
| **Input Validation & Terminal Escape Sanitization** | Untrusted cell text and JSONL inputs strip control characters and restrict inline escapes to safe CSI SGR sequences (`sanitize_sgr_only`); closed `SemanticType` vocabulary prevents arbitrary ANSI/hex leakage across wire boundaries | **CWE-20** (Improper Input Validation), **CWE-150** (Improper Neutralization of Escape/Control Sequences) | `primitives/cell.rs`, `terminal/termutils.rs`, `widgets/table.rs`, `kuatiar-protocols/src/semantics.rs`, and `tests/widgets_containers.rs` |
| **Supply-Chain & License Provenance** | **100%** SPDX/REUSE file-level copyright and license coverage with auditable dependency lockfile (`Cargo.lock`) | **CWE-1104** (Use of Unmaintained Third-Party Components) | `reuse lint` (`make lint`) + `Cargo.lock` |

---

## 5. Data Protection

- Kuatiar operates strictly as a local presentation and protocol library; it performs no network telemetry, external HTTP requests, or personal data collection.
- If a security incident or vulnerability ever involves personal data exposure in downstream integrations, handling and notification procedures adhere to applicable data protection laws (including **LGPD** and **GDPR**).
