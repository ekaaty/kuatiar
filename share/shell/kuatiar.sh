# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0
#
# kuatiar.sh — POSIX sh and Bash polymorphic UI library for Kuatiar.
#
# POSIX sh usage:
#   . /usr/share/kuatiar/kuatiar.sh
#   ${ui}_title -l 0 "System Initialization"
#   ${ui}_status -t info -l 1 "Loading modules..."
#   ${ui}_item -l 2 "networking"
#
# Bash object-style usage:
#   source /usr/share/kuatiar/kuatiar.sh
#   ${ui}.title -l 0 "System Initialization"
#   ${ui}.status -t success -l 1 "Ready."
#   ${ui}.item -l 2 -n "interface eth0"

: "${ui:=kuatiar}"
: "${PREFIX:=/usr/local}"

_kuatiar_resolve_bin() {
    if [ -n "${KUATIAR_BIN:-}" ] && [ -x "${KUATIAR_BIN}" ]; then
        printf '%s\n' "${KUATIAR_BIN}"
        return 0
    fi
    if [ -x "./target/release/kuatiar" ]; then
        printf '%s\n' "./target/release/kuatiar"
        return 0
    fi
    if [ -x "./target/debug/kuatiar" ]; then
        printf '%s\n' "./target/debug/kuatiar"
        return 0
    fi
    if [ -x "${PREFIX}/bin/kuatiar" ]; then
        printf '%s\n' "${PREFIX}/bin/kuatiar"
        return 0
    fi
    if command -v kuatiar >/dev/null 2>&1; then
        command -v kuatiar
        return 0
    fi
    return 1
}

_KUATIAR_EXEC="$(_kuatiar_resolve_bin || true)"

kuatiar_title() {
    if [ -n "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" title "$@"
        return $?
    fi
    while [ $# -gt 0 ]; do
        case "$1" in
            -l|--level|-c|--color) shift 2 ;;
            --no-sub-line) shift ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '\n ❱❱ %s\n' "$*"
}

kuatiar_status() {
    if [ -n "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" status "$@"
        return $?
    fi
    _kind="info"
    while [ $# -gt 0 ]; do
        case "$1" in
            -t|--type) _kind="$2"; shift 2 ;;
            -l|--level) shift 2 ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    case "${_kind}" in
        success|succ|done|completed) printf '  ✔ %s\n' "$*" ;;
        warning|warn) printf '  ✱ %s\n' "$*" ;;
        error) printf '  ✖ %s\n' "$*" >&2 ;;
        critical|crit) printf '  ▲ %s\n' "$*" >&2 ;;
        debug|dbg) printf '  ❖ %s\n' "$*" ;;
        *) printf '  ▪ %s\n' "$*" ;;
    esac
}

kuatiar_item() {
    if [ -n "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" item "$@"
        return $?
    fi
    _sym="▪"
    while [ $# -gt 0 ]; do
        case "$1" in
            -s|--symbol) _sym="$2"; shift 2 ;;
            -l|--level) shift 2 ;;
            -n|--nested) shift ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '    %s %s\n' "${_sym}" "$*"
}

kuatiar_line() {
    if [ -n "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" line "$@"
        return $?
    fi
    printf '  ────────────────────────────────────────────────────────────\n'
}

kuatiar_table() {
    if [ -n "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" table "$@"
        return $?
    fi
    printf '  [table] %s\n' "$*"
}

kuatiar_flux() {
    if [ -n "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" flux "$@"
        return $?
    fi
    printf '  [flux] %s\n' "$*"
}

kuatiar_json() {
    if [ -n "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" json "$@"
        return $?
    fi
    printf '%s\n' "$*"
}

# Register object-style dot methods (${ui}.title, ${ui}.item, ...) when running in Bash
if [ -n "${BASH_VERSION:-}" ]; then
    eval '
    kuatiar.title()  { kuatiar_title "$@"; }
    kuatiar.status() { kuatiar_status "$@"; }
    kuatiar.item()   { kuatiar_item "$@"; }
    kuatiar.line()   { kuatiar_line "$@"; }
    kuatiar.table()  { kuatiar_table "$@"; }
    kuatiar.flux()   { kuatiar_flux "$@"; }
    kuatiar.json()   { kuatiar_json "$@"; }
    '
fi
