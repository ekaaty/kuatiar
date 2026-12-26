#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
HELPER="${ROOT_DIR}/helpers/shell/kuatiar.sh"
BIN="${ROOT_DIR}/target/release/kuatiar"

if [ ! -x "${BIN}" ]; then
    cargo build --quiet --release --bin kuatiar
fi

export KUATIAR_BIN="${BIN}"
FAILURES=0

report_result() {
    local cmd_name="$1"
    local status="$2"
    if [ "${status}" != "OK" ]; then
        "${BIN}" status -t error -l 3 -- "test_shell::${cmd_name}"
        FAILURES=$((FAILURES + 1))
    fi
}

assert_cmd() {
    local cmd_name="$1"
    local expected="$2"
    shift 2

    local out=""
    local rc=0
    out="$(
        KUATIAR_OUTPUT=plain NO_COLOR=1 bash -c '
            set -euo pipefail
            . "$1"
            shift
            "$@"
        ' _ "${HELPER}" "$@" 2>&1
    )" || rc=$?

    if [ "${rc}" -eq 0 ] && [[ "${out}" == *"${expected}"* ]]; then
        report_result "${cmd_name}" "OK"
    else
        report_result "${cmd_name}" "FAIL"
        printf '    output: %s\n' "${out}" >&2
    fi
}

#"${BIN}" title -l 0 -- "Shell Wrapper Command Suite"

# 1. Session lifecycle (`kuatiar_begin` / `kuatiar_end` / `kuatiar_begin_sh` / `kuatiar_end_sh`)
pipe_out="$(
    KUATIAR_OUTPUT=plain NO_COLOR=1 bash -c '
        set -euo pipefail
        . "$1"
        kuatiar_begin_sh
        title -l 1 "Pipe Check"
        kuatiar_end_sh
    ' _ "${HELPER}" 2>&1
)" || pipe_out=""

if [[ "${pipe_out}" == *"PIPE CHECK"* ]]; then
    report_result "kuatiar_begin_sh" "OK"
    report_result "kuatiar_end_sh" "OK"
else
    report_result "kuatiar_begin_sh" "FAIL"
    report_result "kuatiar_end_sh" "FAIL"
fi

# 2. All 26 widget and status shorthands
assert_cmd "color"    "Styled"          color "info" "Styled"
assert_cmd "title"    "SECTION"         title -l 1 "Section"
assert_cmd "caption"  "Microcopy"       caption -l 1 "Microcopy"
assert_cmd "status"   "Generic status"  status -t info "Generic status"
assert_cmd "info"     "Info msg"        info "Info msg"
assert_cmd "notice"   "Notice msg"      notice "Notice msg"
assert_cmd "hint"     "Hint msg"        hint "Hint msg"
assert_cmd "success"  "Success msg"     success "Success msg"
assert_cmd "warn"     "Warn msg"        warn "Warn msg"
assert_cmd "warning"  "Warning msg"     warning "Warning msg"
assert_cmd "error"    "Error msg"       error "Error msg"
assert_cmd "critical" "Critical msg"    critical "Critical msg"
assert_cmd "debug"    "Debug msg"       debug "Debug msg"
assert_cmd "item"     "List entry"      item -l 1 "List entry"
assert_cmd "line"     "─"               line -l 1 -t solid -s thin
assert_cmd "code"     "let x = 1;"      code --lang rust -n "let x = 1;"
assert_cmd "quote"    "Dijkstra"        quote -c "Dijkstra" "Simplicity"
assert_cmd "alert"    "[Note] Heads up" alert -t note -T "Note" -c "Heads up"
assert_cmd "label"    "[ TAG ]"         label -t info "TAG"
assert_cmd "badge"    "[ ✔ READY ]"     badge -i "✔" -t success "READY"
assert_cmd "gauge"    "━━━━━"           gauge -w 10 50 100
assert_cmd "progress" "Sync"            progress -L "Sync" -w 10 75
assert_cmd "table"    "RowVal"          table -H "Col" -r "RowVal"
assert_cmd "flux"     "StepA"           flux -L "Flow:" "StepA" "StepB"
assert_cmd "json"     '"ok": true'      json '{"ok":true}'
assert_cmd "help"     "Description"     help "cmd=Description"

if [ "${FAILURES}" -gt 0 ]; then
    exit 1
fi

"${BIN}" status -t success -l 3 -- "sh: kuatiar.sh delegation, pipe & shorthands"
