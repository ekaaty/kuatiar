# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0
#
# kuatiar.sh — POSIX sh and Bash polymorphic UI library for Kuatiar.
#
# POSIX sh usage:
#   . /usr/share/kuatiar/kuatiar.sh
#   title -l 0 "System Initialization"
#   info -l 1 "Loading modules..."
#   item -l 2 "$(color "bold blue" "interface:") eth0"
#
# Bash object-style usage:
#   source /usr/share/kuatiar/kuatiar.sh
#   ${ui}.title -l 0 "System Initialization"
#   ${ui}.success -l 1 "Ready."
#   ${ui}.item -l 2 -n "interface eth0"

: "${ui:=kuatiar}"
: "${PREFIX:=/usr/local}"
: "${KUATIAR_SH_SHORTHANDS:=1}"

# Validate ${ui} strictly as a safe POSIX identifier (CWE-78 fail-closed)
case "${ui}" in
    ""|*[!a-zA-Z0-9_]*|[0-9]*)
        ui="kuatiar"
        ;;
esac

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

# Fallback palette matching Kuatiar's Default theme (themerc) with per-stream TTY awareness
# Usage: _kuatiar_init_fallback_colors [1|2]  (1 = stdout default, 2 = stderr)
_kuatiar_init_fallback_colors() {
    _fd="${1:-1}"
    _KC_RESET=""
    _KC_BOLD=""
    _KC_DIM=""
    _KC_ITALIC=""
    _KC_UNDERLINE=""
    _KC_BLUE=""
    _KC_RED=""
    _KC_GREEN=""
    _KC_CYAN=""
    _KC_YELLOW=""
    _KC_ORANGE=""
    _KC_PURPLE=""
    _KC_MAGENTA=""
    _KC_GRAY=""
    _KC_WHITE=""

    if [ -n "${NO_COLOR:-}" ] || [ "${KUATIAR_OUTPUT:-auto}" = "plain" ]; then
        return 0
    fi

    _is_tty=0
    if [ "${KUATIAR_OUTPUT:-auto}" = "rich" ]; then
        _is_tty=1
    elif [ "${_fd}" = "2" ] && [ -t 2 ]; then
        _is_tty=1
    elif [ "${_fd}" = "1" ] && [ -t 1 ]; then
        _is_tty=1
    fi

    if [ "${_is_tty}" -eq 1 ]; then
        _KC_RESET=$(printf '\033[0m')
        _KC_BOLD=$(printf '\033[1m')
        _KC_DIM=$(printf '\033[2m')
        _KC_ITALIC=$(printf '\033[3m')
        _KC_UNDERLINE=$(printf '\033[4m')
        _KC_BLUE=$(printf '\033[38;2;29;153;243m')
        _KC_RED=$(printf '\033[38;2;218;68;83m')
        _KC_GREEN=$(printf '\033[38;2;39;174;96m')
        _KC_CYAN=$(printf '\033[38;2;61;174;233m')
        _KC_YELLOW=$(printf '\033[38;2;246;116;0m')
        _KC_ORANGE=$(printf '\033[38;2;246;116;0m')
        _KC_PURPLE=$(printf '\033[38;2;155;89;182m')
        _KC_MAGENTA=$(printf '\033[38;2;155;89;182m')
        _KC_GRAY=$(printf '\033[38;2;161;169;177m')
        _KC_WHITE=$(printf '\033[38;2;252;252;252m')
    fi
}

_kuatiar_style_seq() {
    _kuatiar_init_fallback_colors "${2:-1}"
    _seq=""
    for _tok in ${1:-}; do
        case "${_tok}" in
            bold)      _seq="${_seq}${_KC_BOLD}" ;;
            dim)       _seq="${_seq}${_KC_DIM}" ;;
            italic)    _seq="${_seq}${_KC_ITALIC}" ;;
            underline) _seq="${_seq}${_KC_UNDERLINE}" ;;
            blue)      _seq="${_seq}${_KC_BLUE}" ;;
            red)       _seq="${_seq}${_KC_RED}" ;;
            green)     _seq="${_seq}${_KC_GREEN}" ;;
            cyan)      _seq="${_seq}${_KC_CYAN}" ;;
            yellow)    _seq="${_seq}${_KC_YELLOW}" ;;
            orange)    _seq="${_seq}${_KC_ORANGE}" ;;
            purple)    _seq="${_seq}${_KC_PURPLE}" ;;
            magenta)   _seq="${_seq}${_KC_MAGENTA}" ;;
            gray)      _seq="${_seq}${_KC_GRAY}" ;;
            white)     _seq="${_seq}${_KC_WHITE}" ;;
        esac
    done
    printf '%s' "${_seq}"
}

kuatiar_color() {
    [ $# -eq 0 ] && return 0
    _style_spec="$1"
    shift
    _seq="$(_kuatiar_style_seq "${_style_spec}" 1)"
    if [ -n "${_seq}" ]; then
        printf '%s%s%s' "${_seq}" "$*" "${_KC_RESET}"
    else
        printf '%s' "$*"
    fi
}

kuatiar_title() {
    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" title "$@"
        return $?
    fi
    _kuatiar_init_fallback_colors 1
    _style="${_KC_BOLD}${_KC_CYAN}"
    _sub_line=1
    while [ $# -gt 0 ]; do
        case "$1" in
            -l|--level)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            -c|--color)
                if [ $# -ge 2 ]; then
                    _style="$(_kuatiar_style_seq "$2" 1)"
                    shift 2
                else
                    shift
                fi
                ;;
            --no-sub-line)
                _sub_line=0
                shift
                ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '\n %s❱❱ %s%s\n' "${_style}" "$*" "${_KC_RESET}"
    if [ "${_sub_line}" -eq 1 ]; then
        _cols="${COLUMNS:-0}"
        case "${_cols}" in
            ""|*[!0-9]*|0) _cols=80 ;;
        esac
        _width=$(( _cols - 2 ))
        [ "${_width}" -lt 10 ] && _width=60
        _bar="$(_kuatiar_repeat_glyph "─" "${_width}")"
        printf '  %s%s%s\n' "${_style}" "${_bar}" "${_KC_RESET}"
    fi
}

kuatiar_status() {
    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" status "$@"
        return $?
    fi
    _kind="info"
    while [ $# -gt 0 ]; do
        case "$1" in
            -t|--type)
                if [ $# -ge 2 ]; then
                    _kind="$2"
                    shift 2
                else
                    shift
                fi
                ;;
            -l|--level)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    case "${_kind}" in
        error|critical|crit) _kuatiar_init_fallback_colors 2 ;;
        *)                   _kuatiar_init_fallback_colors 1 ;;
    esac
    case "${_kind}" in
        success|succ|done|completed)
            printf '  %s✔ %s%s\n' "${_KC_BOLD}${_KC_GREEN}" "$*" "${_KC_RESET}"
            ;;
        notice)
            printf '  %s◆ %s%s\n' "${_KC_CYAN}" "$*" "${_KC_RESET}"
            ;;
        hint)
            printf '  %s● %s%s\n' "${_KC_DIM}${_KC_PURPLE}" "$*" "${_KC_RESET}"
            ;;
        warning|warn)
            printf '  %s✱ %s%s\n' "${_KC_BOLD}${_KC_YELLOW}" "$*" "${_KC_RESET}"
            ;;
        error)
            printf '  %s✖ %s%s\n' "${_KC_BOLD}${_KC_RED}" "$*" "${_KC_RESET}" >&2
            ;;
        critical|crit)
            printf '  %s▲ %s%s\n' "${_KC_BOLD}${_KC_RED}" "$*" "${_KC_RESET}" >&2
            ;;
        debug|dbg)
            printf '  %s❖ %s%s\n' "${_KC_ITALIC}${_KC_PURPLE}" "$*" "${_KC_RESET}"
            ;;
        *)
            printf '  %s▪%s %s\n' "${_KC_BLUE}" "${_KC_RESET}" "$*"
            ;;
    esac
}

# Prefixed semantic status helpers
kuatiar_info()     { kuatiar_status -t info "$@"; }
kuatiar_notice()   { kuatiar_status -t notice "$@"; }
kuatiar_hint()     { kuatiar_status -t hint "$@"; }
kuatiar_success()  { kuatiar_status -t success "$@"; }
kuatiar_warn()     { kuatiar_status -t warning "$@"; }
kuatiar_warning()  { kuatiar_status -t warning "$@"; }
kuatiar_error()    { kuatiar_status -t error "$@"; }
kuatiar_critical() { kuatiar_status -t critical "$@"; }
kuatiar_debug()    { kuatiar_status -t debug "$@"; }

kuatiar_item() {
    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" item "$@"
        return $?
    fi
    _kuatiar_init_fallback_colors 1
    _sym="▪"
    _has_sym=0
    while [ $# -gt 0 ]; do
        case "$1" in
            -s|--symbol)
                if [ $# -ge 2 ]; then
                    _sym="$2"
                    _has_sym=1
                    shift 2
                else
                    shift
                fi
                ;;
            -l|--level)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            -n|--nested) shift ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    if [ "${_has_sym}" -eq 1 ] && [ -z "${_sym}" ]; then
        printf '  %s\n' "$*"
    else
        printf '    %s%s%s %s\n' "${_KC_BLUE}" "${_sym}" "${_KC_RESET}" "$*"
    fi
}

_kuatiar_repeat_glyph() {
    _glyph="$1"
    _count="$2"
    _buf=""
    _i=0
    while [ "${_i}" -lt "${_count}" ]; do
        _buf="${_buf}${_glyph}"
        _i=$(( _i + 1 ))
    done
    printf '%s' "${_buf}"
}

kuatiar_line() {
    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" line "$@"
        return $?
    fi
    _kuatiar_init_fallback_colors 1
    _style="${_KC_GRAY}"
    _ltype="solid"
    while [ $# -gt 0 ]; do
        case "$1" in
            -l|--level|--style)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            -c|--color)
                if [ $# -ge 2 ]; then
                    _style="$(_kuatiar_style_seq "$2" 1)"
                    shift 2
                else
                    shift
                fi
                ;;
            -t|--type)
                if [ $# -ge 2 ]; then
                    _ltype="$2"
                    shift 2
                else
                    shift
                fi
                ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    _cols="${COLUMNS:-0}"
    case "${_cols}" in
        ""|*[!0-9]*|0) _cols=80 ;;
    esac
    _width=$(( _cols - 2 ))
    [ "${_width}" -lt 10 ] && _width=60

    case "${_ltype}" in
        dotted) _ch="┄" ;;
        dashed) _ch="╌" ;;
        *)      _ch="─" ;;
    esac
    _bar="$(_kuatiar_repeat_glyph "${_ch}" "${_width}")"
    printf '  %s%s%s\n' "${_style}" "${_bar}" "${_KC_RESET}"
}

kuatiar_table() {
    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" table "$@"
        return $?
    fi
    _kuatiar_init_fallback_colors 1
    printf '  %s[table]%s %s\n' "${_KC_CYAN}" "${_KC_RESET}" "$*"
}

kuatiar_flux() {
    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" flux "$@"
        return $?
    fi
    _kuatiar_init_fallback_colors 1
    printf '  %s[flux]%s %s\n' "${_KC_PURPLE}" "${_KC_RESET}" "$*"
}

kuatiar_json() {
    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" json "$@"
        return $?
    fi
    printf '%s\n' "$*"
}

# Register ${ui}_<method> aliases in POSIX sh (works in dash, ash, bash, zsh)
if [ "${ui}" != "kuatiar" ]; then
    for _km in color title status info notice hint success warn warning error critical debug item line table flux json; do
        # Safe: ${ui} validated against ^[a-zA-Z_][a-zA-Z0-9_]*$ and ${_km} is a static literal
        eval "${ui}_${_km}() { kuatiar_${_km} \"\$@\"; }"
    done
    unset _km
fi

# Direct global shorthands (disable with KUATIAR_SH_SHORTHANDS=0)
if [ "${KUATIAR_SH_SHORTHANDS}" = "1" ]; then
    color()    { kuatiar_color "$@"; }
    title()    { kuatiar_title "$@"; }
    status()   { kuatiar_status "$@"; }
    info()     { kuatiar_info "$@"; }
    notice()   { kuatiar_notice "$@"; }
    hint()     { kuatiar_hint "$@"; }
    success()  { kuatiar_success "$@"; }
    warn()     { kuatiar_warn "$@"; }
    warning()  { kuatiar_warning "$@"; }
    error()    { kuatiar_error "$@"; }
    critical() { kuatiar_critical "$@"; }
    debug()    { kuatiar_debug "$@"; }
    item()     { kuatiar_item "$@"; }
    line()     { kuatiar_line "$@"; }
    table()    { kuatiar_table "$@"; }
    flux()     { kuatiar_flux "$@"; }
    json()     { kuatiar_json "$@"; }
fi

# Register object-style dot methods (${ui}.title, ${ui}.info, ...) in Bash
if [ -n "${BASH_VERSION:-}" ]; then
    for _km in color title status info notice hint success warn warning error critical debug item line table flux json; do
        # Safe: ${ui} validated against ^[a-zA-Z_][a-zA-Z0-9_]*$ and ${_km} is a static literal
        eval "${ui}.${_km}() { kuatiar_${_km} \"\$@\"; }"
    done
    unset _km
fi
