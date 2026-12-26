<!--
SPDX-FileCopyrightText: 2026 Christian Tosta
SPDX-License-Identifier: CC-BY-4.0
-->

# `.agents/best-practices.md` — Universal Software Design & Engineering Conduct

This document defines mandatory, language-agnostic and domain-independent software design principles across all repositories.

---

## 1. Parameterized Construction Over Combinatorial Variants
- **Single Entry-Point Construction:** Avoid proliferating variant constructors or factory functions per attribute or input type when a single parameterized constructor accepting a typed descriptor, union, or configuration struct expresses every case cleanly.
- **Unified State & Configuration Mutation:** Prefer a single consolidated update operation over creating one setter method per individual property.
- **Separation of Data and Presentation/Policy:** Keep core data structures strictly decoupled from styling, formatting, or behavioral configuration descriptors so each concern evolves independently.

---

## 2. Pragmatic Scope & YAGNI Discipline
- **Model Concrete Domain Needs Only:** Implement only abstractions, patterns, and options grounded in verified domain requirements. Never engineer speculative DSLs, decorative micro-syntaxes, or generalized engines for hypothetical future scenarios.
- **Reject Premature Indirection:** Refuse flags, wrapper layers, or pass-through abstractions that have no active caller or immediate architectural justification.
- **Minimal Public Surface:** Keep internal helpers, submodules, and implementation details private by default, exposing only cohesive, intentional contracts at module or package boundaries.

---

## 3. Bottom-Up Composition & Backend Independence
- **Compose Higher Layers from Lower Primitives:** Build complex components by composing smaller, single-responsibility primitives rather than duplicating parsing, layout, validation, or formatting logic across modules.
- **Decouple Core Logic from I/O Backends:** Keep core data models and domain logic independent of concrete input/output targets (terminals, files, network streams, or graphical interfaces) through narrow, minimal contracts.
- **Cohesive Module Boundaries:** Keep individual source files concise (ideally under ~300 lines) with a single, well-defined responsibility per file.

---

## 4. Security-by-Design & MITRE CWE Adoption
- **Explicit CWE Mapping & Fail-Closed Guardrails:** Classify trust-boundary validations, parser bounds, and wrapper hardening against **MITRE Common Weakness Enumeration (CWE)** identifiers (such as **CWE-20**, **CWE-22**, **CWE-78**, **CWE-88**, **CWE-119**, **CWE-150**, **CWE-400**, **CWE-426**, and **CWE-732**), enforcing fail-closed behavior on malformed or untrusted inputs.
- **Memory & Execution Safety:** Eliminate `unsafe` memory operations unless strictly justified at an audited FFI boundary, bound all external input buffers/streams explicitly, and document active CWE mitigations and verification gates in `SECURITY.md`.

---

## 5. Pre-Commit Documentation & Version Synchronization
- **Verify Metadata Before Committing:** Always confirm before any commit or pull request that `.agents/project.md`, `SECURITY.md`, the authoritative project version manifest(s), and `README.md` accurately reflect the current architecture, public interfaces, and release state.
