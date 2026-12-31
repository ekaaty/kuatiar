# @file kuatiar.sh
# @brief Hardened POSIX sh and Bash polymorphic UI wrapper library for Kuatiar.
#
# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

: "${ui:=kuatiar}"
: "${PREFIX:=/usr/local}"
: "${KUATIAR_SH_SHORTHANDS:=1}"
: "${KUATIAR_FD:=4}"

# Validate ${ui} strictly as a safe POSIX identifier (CWE-78 fail-closed)
case "${ui}" in
    ""|*[!a-zA-Z0-9_]*|[0-9]*)
        ui="kuatiar"
        ;;
esac

# Validate ${KUATIAR_FD} as a safe user file descriptor in range 3..9 (CWE-78 fail-closed)
case "${KUATIAR_FD}" in
    [3-9]) ;;
    *) KUATIAR_FD=4 ;;
esac

_KUATIAR_PIPE_OPEN=0

_kuatiar_resolve_bin() {
    if [ -n "${KUATIAR_BIN:-}" ] && [ -x "${KUATIAR_BIN}" ]; then
        printf '%s\n' "${KUATIAR_BIN}"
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

_kuatiar_sanitize_token() {
    case "${1:-}" in
        ""|*[!a-zA-Z0-9_#-]*) printf '%s' "${2:-default}" ;;
        *) printf '%s' "$1" ;;
    esac
}

_kuatiar_sanitize_int() {
    case "${1:-}" in
        ""|*[!0-9]*) printf '%s' "${2:-0}" ;;
        *) printf '%s' "$1" ;;
    esac
}

_kuatiar_sanitize_num() {
    _raw="${1:-}"
    _def="${2:-0}"
    case "${_def}" in
        none) ;;
        ""|*[!0-9.-]*|*.*.*|.*|*.) _def="0" ;;
    esac
    _num="${_raw}"
    _neg=0

    case "${_num}" in
        -*)
            _neg=1
            _num="${_num#-}"
            ;;
    esac

    case "${_num}" in
        ""|*[!0-9.]*|*.*.*|.*|*.)
            printf '%s' "${_def}"
            return
            ;;
        0[0-9]*)
            printf '%s' "${_def}"
            return
            ;;
    esac

    if [ "${_neg}" -eq 1 ]; then
        printf -- '-%s' "${_num}"
    else
        printf '%s' "${_num}"
    fi
}

_kuatiar_json_escape() {
    printf '%s' "$1" | awk '
        BEGIN { ORS=""; printf "\"" }
        {
            gsub(/\\/, "\\\\")
            gsub(/"/, "\\\"")
            gsub(/\010/, "\\b")
            gsub(/\014/, "\\f")
            gsub(/\r/, "\\r")
            gsub(/\t/, "\\t")
            gsub(/[\001-\037]/, "")
            if (NR > 1) printf "\\n"
            printf "%s", $0
        }
        END { printf "\"" }
    '
}

_KUATIAR_PIPE_OPEN=0
_KUATIAR_PIPE_PID=""

# Opens a persistent anonymous FD connected to a single `kuatiar --pipe` process
# using pure POSIX FIFOs (works in dash, ash, sh, and bash) or reuses an active session.
kuatiar_begin() {
    if [ "${KUATIAR_SESSION_ACTIVE:-0}" = "1" ]; then
        _KUATIAR_PIPE_OPEN=1
        return 0
    fi

    if [ -z "${_KUATIAR_EXEC}" ] || [ ! -x "${_KUATIAR_EXEC}" ]; then
        _KUATIAR_PIPE_OPEN=0
        return 0
    fi

    _kp_dir="$(mktemp -d "${TMPDIR:-/tmp}/kuatiar.XXXXXX" 2>/dev/null || true)"
    if [ -z "${_kp_dir}" ] || [ ! -d "${_kp_dir}" ]; then
        _KUATIAR_PIPE_OPEN=0
        return 0
    fi
    case "${_kp_dir}" in
        ""|*[!a-zA-Z0-9_./-]*)
            rm -rf "${_kp_dir}" 2>/dev/null || true
            _KUATIAR_PIPE_OPEN=0
            return 0
            ;;
    esac

    _kp_fifo="${_kp_dir}/pipe"
    if ! mkfifo -m 0600 "${_kp_fifo}" 2>/dev/null; then
        rm -rf "${_kp_dir}" 2>/dev/null || true
        _KUATIAR_PIPE_OPEN=0
        return 0
    fi

    "${_KUATIAR_EXEC}" --pipe < "${_kp_fifo}" &
    _KUATIAR_PIPE_PID=$!

    if ! eval "exec ${KUATIAR_FD}>\"\${_kp_fifo}\""; then
        rm -rf "${_kp_dir}" 2>/dev/null || true
        kill "${_KUATIAR_PIPE_PID}" 2>/dev/null || true
        wait "${_KUATIAR_PIPE_PID}" 2>/dev/null || true
        _KUATIAR_PIPE_PID=""
        _KUATIAR_PIPE_OPEN=0
        return 0
    fi

    # Unlink FIFO immediately while open FDs remain valid in kernel memory
    rm -rf "${_kp_dir}" 2>/dev/null || true

    _KUATIAR_PIPE_OPEN=1
    KUATIAR_SESSION_ACTIVE=1
    _kp_has_exit_trap=0
    case "$(trap)" in
        *" EXIT"*) _kp_has_exit_trap=1 ;;
    esac
    if [ "${_kp_has_exit_trap}" -eq 0 ]; then
        trap 'kuatiar_end' EXIT
    fi
}

# Closes the persistent FD and waits deterministically for `kuatiar --pipe` to drain and exit.
kuatiar_end() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        eval "exec ${KUATIAR_FD}>&-" 2>/dev/null || true
        if [ -n "${_KUATIAR_PIPE_PID}" ]; then
            wait "${_KUATIAR_PIPE_PID}" 2>/dev/null || true
            _KUATIAR_PIPE_PID=""
        fi
        _KUATIAR_PIPE_OPEN=0
        unset KUATIAR_SESSION_ACTIVE
    fi
}

_kuatiar_pipe_send() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        printf '%s\n' "$1" >&"${KUATIAR_FD}"
        return 0
    fi
    return 1
}

_kuatiar_init_fallback_colors() {
    _fd="${1:-1}"
    _KC_RESET=""
    _KC_BOLD=""
    _KC_DIM=""
    _KC_ITALIC=""
    _KC_UNDERLINE=""
    _KC_BLUE=""
    _KC_INDIGO=""
    _KC_RED=""
    _KC_GREEN=""
    _KC_TEAL=""
    _KC_CYAN=""
    _KC_YELLOW=""
    _KC_ORANGE=""
    _KC_PURPLE=""
    _KC_MAGENTA=""
    _KC_GRAY=""
    _KC_WHITE=""

    if [ -n "${NO_COLOR:-}" ] || [ "${KUATIAR_OUTPUT:-auto}" = "plain" ] || [ "${KUATIAR_OUTPUT:-auto}" = "json" ]; then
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
        _KC_INDIGO=$(printf '\033[38;2;92;124;250m')
        _KC_RED=$(printf '\033[38;2;218;68;83m')
        _KC_GREEN=$(printf '\033[38;2;39;174;96m')
        _KC_TEAL=$(printf '\033[38;2;26;188;156m')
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
            blue|info|title_*)     _seq="${_seq}${_KC_BLUE}" ;;
            hint)                  _seq="${_seq}${_KC_INDIGO}" ;;
            notice)                _seq="${_seq}${_KC_TEAL}" ;;
            red|error|critical)    _seq="${_seq}${_KC_RED}" ;;
            green|success)         _seq="${_seq}${_KC_GREEN}" ;;
            cyan|highlight)        _seq="${_seq}${_KC_CYAN}" ;;
            yellow|warning)        _seq="${_seq}${_KC_YELLOW}" ;;
            orange|object)         _seq="${_seq}${_KC_ORANGE}" ;;
            purple|magenta|debug)  _seq="${_seq}${_KC_PURPLE}" ;;
            gray|muted|border)     _seq="${_seq}${_KC_GRAY}" ;;
            white|default)         _seq="${_seq}${_KC_WHITE}" ;;
        esac
    done
    printf '%s' "${_seq}"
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

# NOTE: `kuatiar_color` is an inline string formatter intended for command substitution
# (e.g., `$(kuatiar_color "bold success" "OK")`), so it intentionally executes synchronously
# and does not emit events onto the asynchronous `--pipe` FD.
kuatiar_color() {
    [ $# -eq 0 ] && return 0
    _style_spec="$1"
    shift
    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        _bold_flag=""
        _col="default"
        _kc_noglob=0
        case "$-" in
            *f*) _kc_noglob=1 ;;
        esac
        set -f
        for _w in ${_style_spec}; do
            if [ "${_w}" = "bold" ]; then
                _bold_flag="-b"
            else
                _col="$(_kuatiar_sanitize_token "${_w}" "default")"
            fi
        done
        if [ "${_kc_noglob}" -eq 0 ]; then
            set +f
        fi
        "${_KUATIAR_EXEC}" color -n -c "${_col}" ${_bold_flag} -- "$*"
        return $?
    fi
    _seq="$(_kuatiar_style_seq "${_style_spec}" 1)"
    if [ -n "${_seq}" ]; then
        printf '%s%s%s' "${_seq}" "$*" "${_KC_RESET}"
    else
        printf '%s' "$*"
    fi
}

kuatiar_title() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _lvl=0
        _col=""
        _role="title"
        while [ $# -gt 0 ]; do
            case "$1" in
                -l|--level)
                    if [ $# -ge 2 ]; then _lvl="$(_kuatiar_sanitize_int "$2" 0)"; shift 2; else shift; fi
                    ;;
                -c|--color)
                    if [ $# -ge 2 ]; then _col="$(_kuatiar_sanitize_token "$2" "title_0")"; shift 2; else shift; fi
                    ;;
                --no-rule-after|--no-sub-line)
                    _role="subtitle"
                    shift
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _esc="$(_kuatiar_json_escape "$*")"
        if [ -n "${_col}" ]; then
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"text\",\"role\":\"${_role}\",\"level\":${_lvl},\"color\":\"${_col}\",\"text\":${_esc},\"uppercase\":true}"
        else
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"text\",\"role\":\"${_role}\",\"level\":${_lvl},\"text\":${_esc},\"uppercase\":true}"
        fi
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" title "$@"
        return $?
    fi

    _kuatiar_init_fallback_colors 1
    _style="${_KC_BOLD}${_KC_CYAN}"
    _rule_after=1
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
            --no-rule-after|--no-sub-line)
                _rule_after=0
                shift
                ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '\n %s❱❱ %s%s\n' "${_style}" "$*" "${_KC_RESET}"
    if [ "${_rule_after}" -eq 1 ]; then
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

kuatiar_caption() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _lvl=1
        _typ=""
        _col="muted"
        while [ $# -gt 0 ]; do
            case "$1" in
                -l|--level)
                    if [ $# -ge 2 ]; then _lvl="$(_kuatiar_sanitize_int "$2" 1)"; shift 2; else shift; fi
                    ;;
                -t|--type)
                    if [ $# -ge 2 ]; then _typ="$(_kuatiar_sanitize_token "$2" "info")"; shift 2; else shift; fi
                    ;;
                -c|--color)
                    if [ $# -ge 2 ]; then _col="$(_kuatiar_sanitize_token "$2" "muted")"; shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _esc="$(_kuatiar_json_escape "$*")"
        if [ -n "${_typ}" ]; then
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"text\",\"role\":\"caption\",\"level\":${_lvl},\"type\":\"${_typ}\",\"text\":${_esc}}"
        else
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"text\",\"role\":\"caption\",\"level\":${_lvl},\"color\":\"${_col}\",\"text\":${_esc}}"
        fi
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" caption "$@"
        return $?
    fi

    _kuatiar_init_fallback_colors 1
    while [ $# -gt 0 ]; do
        case "$1" in
            -l|--level|-t|--type|-c|--color)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '  %s%s%s\n' "${_KC_GRAY}" "$*" "${_KC_RESET}"
}

kuatiar_status() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _kind="info"
        _lvl=1
        while [ $# -gt 0 ]; do
            case "$1" in
                -t|--type)
                    if [ $# -ge 2 ]; then _kind="$(_kuatiar_sanitize_token "$2" "info")"; shift 2; else shift; fi
                    ;;
                -l|--level)
                    if [ $# -ge 2 ]; then _lvl="$(_kuatiar_sanitize_int "$2" 1)"; shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _stderr="false"
        case "${_kind}" in
            [eE][rR][rR][oO][rR]|[cC][rR][iI][tT][iI][cC][aA][lL]|[cC][rR][iI][tT]) _stderr="true" ;;
        esac
        _esc="$(_kuatiar_json_escape "$*")"
        _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"status\",\"type\":\"${_kind}\",\"level\":${_lvl},\"stderr\":${_stderr},\"message\":${_esc}}"
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" status "$@"
        return $?
    fi

    _kind="info"
    while [ $# -gt 0 ]; do
        case "$1" in
            -t|--type)
                if [ $# -ge 2 ]; then _kind="$2"; shift 2; else shift; fi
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
            printf '  %s▪ %s%s\n' "${_KC_TEAL}" "$*" "${_KC_RESET}"
            ;;
        hint)
            printf '  %s⟡ %s%s\n' "${_KC_INDIGO}" "$*" "${_KC_RESET}"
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
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _lvl=1
        _embedded="false"
        _sym=""
        _has_sym=0
        while [ $# -gt 0 ]; do
            case "$1" in
                -i|--icon)
                    if [ $# -ge 2 ]; then _sym="$2"; _has_sym=1; shift 2; else shift; fi
                    ;;
                -l|--level)
                    if [ $# -ge 2 ]; then _lvl="$(_kuatiar_sanitize_int "$2" 1)"; shift 2; else shift; fi
                    ;;
                -e|--embedded) _embedded="true"; shift ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _esc="$(_kuatiar_json_escape "$*")"
        if [ "${_has_sym}" -eq 1 ]; then
            _esc_sym="$(_kuatiar_json_escape "${_sym}")"
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"list\",\"ordered\":false,\"level\":${_lvl},\"symbol\":${_esc_sym},\"items\":[{\"text\":${_esc},\"nested\":${_embedded}}]}"
        else
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"list\",\"ordered\":false,\"level\":${_lvl},\"items\":[{\"text\":${_esc},\"nested\":${_embedded}}]}"
        fi
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" item "$@"
        return $?
    fi

    _kuatiar_init_fallback_colors 1
    _sym="▪"
    _has_sym=0
    while [ $# -gt 0 ]; do
        case "$1" in
            -i|--icon)
                if [ $# -ge 2 ]; then _sym="$2"; _has_sym=1; shift 2; else shift; fi
                ;;
            -l|--level)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            -e|--embedded) shift ;;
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

kuatiar_line() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _lvl=1
        _col="border"
        _style=""
        _weight=""
        while [ $# -gt 0 ]; do
            case "$1" in
                -l|--level)
                    if [ $# -ge 2 ]; then _lvl="$(_kuatiar_sanitize_int "$2" 1)"; shift 2; else shift; fi
                    ;;
                -c|--color)
                    if [ $# -ge 2 ]; then _col="$(_kuatiar_sanitize_token "$2" "border")"; shift 2; else shift; fi
                    ;;
                -s|--style)
                    if [ $# -ge 2 ]; then _style="$(_kuatiar_sanitize_token "$2" "")"; shift 2; else shift; fi
                    ;;
                -W|--weight)
                    if [ $# -ge 2 ]; then _weight="$(_kuatiar_sanitize_token "$2" "")"; shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _extra=""
        if [ -n "${_style}" ]; then
            _esc_style="$(_kuatiar_json_escape "${_style}")"
            _extra="${_extra},\"style\":${_esc_style}"
        fi
        if [ -n "${_weight}" ]; then
            _esc_weight="$(_kuatiar_json_escape "${_weight}")"
            _extra="${_extra},\"weight\":${_esc_weight}"
        fi
        _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"text\",\"role\":\"rule\",\"level\":${_lvl},\"color\":\"${_col}\"${_extra},\"text\":\"\"}"
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" line "$@"
        return $?
    fi

    _kuatiar_init_fallback_colors 1
    _style="${_KC_GRAY}"
    _ltype="solid"
    while [ $# -gt 0 ]; do
        case "$1" in
            -l|--level|-W|--weight)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            -c|--color)
                if [ $# -ge 2 ]; then _style="$(_kuatiar_style_seq "$2" 1)"; shift 2; else shift; fi
                ;;
            -s|--style)
                if [ $# -ge 2 ]; then _ltype="$2"; shift 2; else shift; fi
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

kuatiar_code() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _lang=""
        _nums="false"
        _lvl=1
        while [ $# -gt 0 ]; do
            case "$1" in
                --lang)
                    if [ $# -ge 2 ]; then _lang="$2"; shift 2; else shift; fi
                    ;;
                -N|--line-numbers) _nums="true"; shift ;;
                -l|--level)
                    if [ $# -ge 2 ]; then _lvl="$(_kuatiar_sanitize_int "$2" 1)"; shift 2; else shift; fi
                    ;;
                -w|--width)
                    if [ $# -ge 2 ]; then shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _esc_code="$(_kuatiar_json_escape "$*")"
        if [ -n "${_lang}" ]; then
            _esc_lang="$(_kuatiar_json_escape "${_lang}")"
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"code\",\"language\":${_esc_lang},\"line_numbers\":${_nums},\"level\":${_lvl},\"code\":${_esc_code}}"
        else
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"code\",\"line_numbers\":${_nums},\"level\":${_lvl},\"code\":${_esc_code}}"
        fi
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" code "$@"
        return $?
    fi

    _kuatiar_init_fallback_colors 1
    while [ $# -gt 0 ]; do
        case "$1" in
            --lang|-l|--level|-w|--width)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            -N|--line-numbers) shift ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '  %s▎%s %s\n' "${_KC_GRAY}" "${_KC_RESET}" "$*"
}

kuatiar_quote() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _lvl=1
        _cit=""
        while [ $# -gt 0 ]; do
            case "$1" in
                -l|--level)
                    if [ $# -ge 2 ]; then _lvl="$(_kuatiar_sanitize_int "$2" 1)"; shift 2; else shift; fi
                    ;;
                -q|--quote)
                    if [ $# -ge 2 ]; then _cit="$2"; shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _esc_text="$(_kuatiar_json_escape "$*")"
        if [ -n "${_cit}" ]; then
            _esc_cit="$(_kuatiar_json_escape "${_cit}")"
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"quote\",\"text\":${_esc_text},\"citation\":${_esc_cit},\"level\":${_lvl}}"
        else
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"quote\",\"text\":${_esc_text},\"level\":${_lvl}}"
        fi
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" quote "$@"
        return $?
    fi

    _kuatiar_init_fallback_colors 1
    while [ $# -gt 0 ]; do
        case "$1" in
            -l|--level|-q|--quote)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '  %s▎%s %s\n' "${_KC_GRAY}" "${_KC_RESET}" "$*"
}

kuatiar_alert() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _kind="note"
        _title=""
        _compact="false"
        _lvl=1
        while [ $# -gt 0 ]; do
            case "$1" in
                -t|--type)
                    if [ $# -ge 2 ]; then _kind="$(_kuatiar_sanitize_token "$2" "note")"; shift 2; else shift; fi
                    ;;
                -L|--label)
                    if [ $# -ge 2 ]; then _title="$2"; shift 2; else shift; fi
                    ;;
                -l|--level)
                    if [ $# -ge 2 ]; then _lvl="$(_kuatiar_sanitize_int "$2" 1)"; shift 2; else shift; fi
                    ;;
                -C|--compact) _compact="true"; shift ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _stderr="false"
        case "${_kind}" in
            [eE][rR][rR][oO][rR]|[cC][rR][iI][tT][iI][cC][aA][lL]|[cC][rR][iI][tT]|[cC][aA][uU][tT][iI][oO][nN]|[dD][aA][nN][gG][eE][rR]) _stderr="true" ;;
        esac
        _esc_text="$(_kuatiar_json_escape "$*")"
        if [ -n "${_title}" ]; then
            _esc_title="$(_kuatiar_json_escape "${_title}")"
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"alert\",\"type\":\"${_kind}\",\"title\":${_esc_title},\"text\":${_esc_text},\"compact\":${_compact},\"level\":${_lvl},\"stderr\":${_stderr}}"
        else
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"alert\",\"type\":\"${_kind}\",\"text\":${_esc_text},\"compact\":${_compact},\"level\":${_lvl},\"stderr\":${_stderr}}"
        fi
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" alert "$@"
        return $?
    fi

    _kind_raw="note"
    _lvl=1
    while [ $# -gt 0 ]; do
        case "$1" in
            -t|--type)
                if [ $# -ge 2 ]; then
                    _kind_raw="$(printf '%s' "$2" | tr '[:upper:]' '[:lower:]')"
                    shift 2
                else
                    shift
                fi
                ;;
            -l|--level)
                if [ $# -ge 2 ]; then _lvl="$(_kuatiar_sanitize_int "$2" 1)"; shift 2; else shift; fi
                ;;
            -L|--label)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            -C|--compact) shift ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    case "${_kind_raw}" in
        error|critical|crit|caution|danger) _kuatiar_init_fallback_colors 2 ;;
        *)                                  _kuatiar_init_fallback_colors 1 ;;
    esac
    _kind="$(printf '%s' "${_kind_raw}" | tr '[:lower:]' '[:upper:]')"
    _pad="$(_kuatiar_repeat_glyph "  " "${_lvl}")"
    case "${_kind_raw}" in
        notice|noti|important)
            printf '%s%s▎ [%s]%s %s\n' "${_pad}" "${_KC_TEAL}" "${_kind}" "${_KC_RESET}" "$*"
            ;;
        hint)
            printf '%s%s▎ [%s]%s %s\n' "${_pad}" "${_KC_INDIGO}" "${_kind}" "${_KC_RESET}" "$*"
            ;;
        success|succ|done|completed|tip)
            printf '%s%s▎ [%s]%s %s\n' "${_pad}" "${_KC_GREEN}" "${_kind}" "${_KC_RESET}" "$*"
            ;;
        warning|warn)
            printf '%s%s▎ [%s]%s %s\n' "${_pad}" "${_KC_YELLOW}" "${_kind}" "${_KC_RESET}" "$*"
            ;;
        error|critical|crit|caution|danger)
            printf '%s%s▎ [%s]%s %s\n' "${_pad}" "${_KC_RED}" "${_kind}" "${_KC_RESET}" "$*" >&2
            ;;
        debug|dbg)
            printf '%s%s▎ [%s]%s %s\n' "${_pad}" "${_KC_PURPLE}" "${_kind}" "${_KC_RESET}" "$*"
            ;;
        *)
            printf '%s%s▎ [%s]%s %s\n' "${_pad}" "${_KC_BLUE}" "${_kind}" "${_KC_RESET}" "$*"
            ;;
    esac
}

kuatiar_label() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _typ="info"
        _col=""
        while [ $# -gt 0 ]; do
            case "$1" in
                -t|--type)
                    if [ $# -ge 2 ]; then _typ="$(_kuatiar_sanitize_token "$2" "info")"; shift 2; else shift; fi
                    ;;
                -c|--color)
                    if [ $# -ge 2 ]; then _col="$(_kuatiar_sanitize_token "$2" "info")"; shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _esc="$(_kuatiar_json_escape "$*")"
        if [ -n "${_col}" ]; then
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"badge\",\"text\":${_esc},\"type\":\"${_typ}\",\"color\":\"${_col}\"}"
        else
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"badge\",\"text\":${_esc},\"type\":\"${_typ}\"}"
        fi
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" label "$@"
        return $?
    fi

    while [ $# -gt 0 ]; do
        case "$1" in
            -t|--type|-c|--color)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '  [ %s ]\n' "$*"
}

kuatiar_badge() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _icon="✔"
        _typ="success"
        _col=""
        while [ $# -gt 0 ]; do
            case "$1" in
                -i|--icon)
                    if [ $# -ge 2 ]; then _icon="$2"; shift 2; else shift; fi
                    ;;
                -t|--type)
                    if [ $# -ge 2 ]; then _typ="$(_kuatiar_sanitize_token "$2" "success")"; shift 2; else shift; fi
                    ;;
                -c|--color)
                    if [ $# -ge 2 ]; then _col="$(_kuatiar_sanitize_token "$2" "success")"; shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _esc_icon="$(_kuatiar_json_escape "${_icon}")"
        _esc_text="$(_kuatiar_json_escape "$*")"
        if [ -n "${_col}" ]; then
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"badge\",\"icon\":${_esc_icon},\"text\":${_esc_text},\"type\":\"${_typ}\",\"color\":\"${_col}\"}"
        else
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"badge\",\"icon\":${_esc_icon},\"text\":${_esc_text},\"type\":\"${_typ}\"}"
        fi
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" badge "$@"
        return $?
    fi

    _icon="✔"
    while [ $# -gt 0 ]; do
        case "$1" in
            -i|--icon)
                if [ $# -ge 2 ]; then _icon="$2"; shift 2; else shift; fi
                ;;
            -t|--type|-c|--color)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '  [ %s %s ]\n' "${_icon}" "$*"
}

kuatiar_gauge() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _max="100"
        _lbl=""
        _typ="success"
        _col=""
        _soft="66"
        _hard="90"
        while [ $# -gt 0 ]; do
            case "$1" in
                -m|--max)
                    if [ $# -ge 2 ]; then _max="$(_kuatiar_sanitize_num "$2" 100)"; shift 2; else shift; fi
                    ;;
                -L|--label)
                    if [ $# -ge 2 ]; then _lbl="$2"; shift 2; else shift; fi
                    ;;
                -t|--type)
                    if [ $# -ge 2 ]; then _typ="$(_kuatiar_sanitize_token "$2" "success")"; shift 2; else shift; fi
                    ;;
                -c|--color)
                    if [ $# -ge 2 ]; then _col="$(_kuatiar_sanitize_token "$2" "success")"; shift 2; else shift; fi
                    ;;
                --soft)
                    if [ $# -ge 2 ]; then _soft="$(_kuatiar_sanitize_num "$2" 66)"; shift 2; else shift; fi
                    ;;
                --hard)
                    if [ $# -ge 2 ]; then _hard="$(_kuatiar_sanitize_num "$2" 90)"; shift 2; else shift; fi
                    ;;
                -w|--width)
                    if [ $# -ge 2 ]; then shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -[0-9]*) break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _val="$(_kuatiar_sanitize_num "${1:-0}" 0)"
        _typ="$(awk -v v="${_val}" -v m="${_max}" -v s="${_soft}" -v h="${_hard}" -v cur="${_typ}" '
            BEGIN {
                if (m <= 0) m = 100
                pct = (v / m) * 100.0
                if (pct < 0) pct = 0
                if (pct > 100) pct = 100
                if (pct >= (h + 0)) print "error"
                else if (pct >= (s + 0)) print "warning"
                else print cur
            }
        ')"
        _esc_typ="$(_kuatiar_json_escape "${_typ}")"
        _extra=""
        if [ -n "${_lbl}" ]; then
            _esc_lbl="$(_kuatiar_json_escape "${_lbl}")"
            _extra=",\"label\":${_esc_lbl}"
        fi
        if [ -n "${_col}" ]; then
            _esc_col="$(_kuatiar_json_escape "${_col}")"
            _extra="${_extra},\"color\":${_esc_col}"
        fi
        _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"progress\",\"role\":\"capacity\",\"value\":${_val},\"max\":${_max},\"type\":${_esc_typ}${_extra}}"
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" gauge "$@"
        return $?
    fi

    _len=24
    while [ $# -gt 0 ]; do
        case "$1" in
            -w|--width)
                if [ $# -ge 2 ]; then _len="$(_kuatiar_sanitize_int "$2" 24)"; shift 2; else shift; fi
                ;;
            -m|--max|-L|--label|-t|--type|-c|--color|--soft|--hard)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            --) shift; break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    printf '  %s\n' "$(_kuatiar_repeat_glyph "━" "${_len}")"
}

kuatiar_progress() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _max="100"
        _lbl=""
        _typ="default"
        _col=""
        while [ $# -gt 0 ]; do
            case "$1" in
                -m|--max)
                    if [ $# -ge 2 ]; then _max="$(_kuatiar_sanitize_num "$2" 100)"; shift 2; else shift; fi
                    ;;
                -L|--label)
                    if [ $# -ge 2 ]; then _lbl="$2"; shift 2; else shift; fi
                    ;;
                -t|--type)
                    if [ $# -ge 2 ]; then _typ="$(_kuatiar_sanitize_token "$2" "default")"; shift 2; else shift; fi
                    ;;
                -c|--color)
                    if [ $# -ge 2 ]; then _col="$(_kuatiar_sanitize_token "$2" "highlight")"; shift 2; else shift; fi
                    ;;
                -e|--embedded) shift ;;
                -p|--placement|-w|--width)
                    if [ $# -ge 2 ]; then shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -[0-9]*) break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _val="$(_kuatiar_sanitize_num "${1:-0}" 0)"
        _esc_typ="$(_kuatiar_json_escape "${_typ}")"
        _extra=""
        if [ -n "${_lbl}" ]; then
            _esc_lbl="$(_kuatiar_json_escape "${_lbl}")"
            _extra=",\"label\":${_esc_lbl}"
        fi
        if [ -n "${_col}" ]; then
            _esc_col="$(_kuatiar_json_escape "${_col}")"
            _extra="${_extra},\"color\":${_esc_col}"
        fi
        _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"progress\",\"role\":\"progress\",\"value\":${_val},\"max\":${_max},\"type\":${_esc_typ}${_extra}}"
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" progress "$@"
        return $?
    fi

    _embedded=0
    while [ $# -gt 0 ]; do
        case "$1" in
            -e|--embedded) _embedded=1; shift ;;
            -m|--max|-L|--label|-p|--placement|-w|--width|-t|--type|-c|--color)
                if [ $# -ge 2 ]; then shift 2; else shift; fi
                ;;
            --) shift; break ;;
            -[0-9]*) break ;;
            -*) shift ;;
            *) break ;;
        esac
    done
    if [ "${_embedded}" -eq 1 ]; then
        printf '[%s%%]\n' "${1:-0}"
    else
        printf '  [%s%%]\n' "${1:-0}"
    fi
}

_kuatiar_split_table_row_json() {
    _row_raw="$1"
    _multi_col="$2"
    _key_col="$3"
    printf '%s' "${_row_raw}" | tr '\r\n' '  ' | awk -v multi="${_multi_col}" -v kcol="${_key_col}" '
        function jesc(s,    out) {
            gsub(/\\/, "\\\\", s)
            gsub(/"/, "\\\"", s)
            gsub(/\r/, "\\r", s)
            gsub(/\n/, "\\n", s)
            gsub(/\t/, "\\t", s)
            return "\"" s "\""
        }
        function trim(s) {
            sub(/^[[:space:]]+/, "", s)
            sub(/[[:space:]]+$/, "", s)
            return s
        }
        {
            line = $0
            gsub(/\\\|/, "\001", line)
            n = 0
            if (index(line, "|") > 0) {
                n = split(line, cols, /\|/)
            } else if ((multi + 0) > 2 && index(line, ",") > 0) {
                n = split(line, cols, /,/)
            } else if (index(line, "=") > 0) {
                idx = index(line, "=")
                cols[1] = substr(line, 1, idx - 1)
                cols[2] = substr(line, idx + 1)
                n = 2
            } else if (index(line, ":") > 0) {
                idx = index(line, ":")
                cols[1] = substr(line, 1, idx - 1)
                cols[2] = substr(line, idx + 1)
                n = 2
            } else {
                cols[1] = line
                n = 1
            }
            printf "["
            for (i = 1; i <= n; i++) {
                gsub(/\001/, "|", cols[i])
                c = trim(cols[i])
                if (i > 1) printf ","
                printf "%s", jesc(c)
            }
            printf "]"
        }
    '
}

kuatiar_table() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _title=""
        _headers=""
        _key_color=""
        _rows_json=""
        _row_count=0
        while [ $# -gt 0 ]; do
            case "$1" in
                -L|--label|--title)
                    if [ $# -ge 2 ]; then _title="$2"; shift 2; else shift; fi
                    ;;
                -H|--headers)
                    if [ $# -ge 2 ]; then _headers="$2"; shift 2; else shift; fi
                    ;;
                --key-color)
                    if [ $# -ge 2 ]; then _key_color="$2"; shift 2; else shift; fi
                    ;;
                --no-borders)
                    shift
                    ;;
                -r|--row)
                    if [ $# -ge 2 ]; then
                        _rval="$2"
                        shift 2
                        _hcount=0
                        if [ -n "${_headers}" ]; then
                            _hcount="$(printf '%s' "${_headers}" | awk -F',' '{print NF}')"
                        fi
                        _rjson="$(_kuatiar_split_table_row_json "${_rval}" "${_hcount}" "${_key_color}")"
                        if [ "${_row_count}" -gt 0 ]; then
                            _rows_json="${_rows_json},${_rjson}"
                        else
                            _rows_json="${_rjson}"
                        fi
                        _row_count=$(( _row_count + 1 ))
                    else
                        shift
                    fi
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _esc_title="$(_kuatiar_json_escape "${_title}")"
        _hdrs_json="[]"
        if [ -n "${_headers}" ]; then
            _hdrs_json="$(printf '%s' "${_headers}" | tr '\r\n' '  ' | awk -F',' '
                function jesc(s) {
                    gsub(/\\/, "\\\\", s); gsub(/"/, "\\\"", s)
                    gsub(/\010/, "\\b", s); gsub(/\014/, "\\f", s)
                    gsub(/\t/, "\\t", s); gsub(/[\001-\037]/, "", s)
                    sub(/^[[:space:]]+/, "", s); sub(/[[:space:]]+$/, "", s)
                    return "\"" s "\""
                }
                {
                    printf "["
                    for (i = 1; i <= NF; i++) {
                        if (i > 1) printf ","
                        printf "{\"label\":%s,\"align\":\"left\"}", jesc($i)
                    }
                    printf "]"
                }
            ')"
        fi
        _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"table\",\"title\":${_esc_title},\"headers\":${_hdrs_json},\"rows\":[${_rows_json}]}"
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" table "$@"
        return $?
    fi
    _kuatiar_init_fallback_colors 1
    printf '  %s[table]%s %s\n' "${_KC_CYAN}" "${_KC_RESET}" "$*"
}

kuatiar_help() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ] || { [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; }; then
        set -- --no-borders --key-color title_0 "$@"
        _n=$#
        _i=0
        while [ "${_i}" -lt "${_n}" ]; do
            _arg="$1"
            shift
            if [ "${_i}" -ge 3 ]; then
                [ -n "${_arg}" ] && set -- "$@" -r "${_arg}"
            else
                set -- "$@" "${_arg}"
            fi
            _i=$(( _i + 1 ))
        done
        kuatiar_table "$@"
        return $?
    fi
    _kuatiar_init_fallback_colors 1
    for _pair in "$@"; do
        case "${_pair}" in
            *=*)
                _k="${_pair%%=*}"
                _v="${_pair#*=}"
                printf '    %s%-16s%s %s\n' "${_KC_BLUE}" "${_k}" "${_KC_RESET}" "${_v}"
                ;;
            "") ;;
            *) printf '    %s\n' "${_pair}" ;;
        esac
    done
}

kuatiar_flux() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _label="Flux Diagram:"
        while [ $# -gt 0 ]; do
            case "$1" in
                -L|--label)
                    if [ $# -ge 2 ]; then _label="$2"; shift 2; else shift; fi
                    ;;
                --) shift; break ;;
                -*) shift ;;
                *) break ;;
            esac
        done
        _nodes_json=""
        _idx=0
        for _step in "$@"; do
            _esc_step="$(_kuatiar_json_escape "${_step}")"
            _node="{\"id\":\"step_${_idx}\",\"label\":${_esc_step},\"type\":\"default\"}"
            if [ "${_idx}" -gt 0 ]; then
                _nodes_json="${_nodes_json},${_node}"
            else
                _nodes_json="${_node}"
            fi
            _idx=$(( _idx + 1 ))
        done
        _esc_lbl="$(_kuatiar_json_escape "${_label}")"
        _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"flow\",\"label\":${_esc_lbl},\"nodes\":[${_nodes_json}]}"
        return $?
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" flux "$@"
        return $?
    fi
    _kuatiar_init_fallback_colors 1
    printf '  %s[flux]%s %s\n' "${_KC_PURPLE}" "${_KC_RESET}" "$*"
}

_kuatiar_is_single_json_container() {
    printf '%s' "$1" | awk '
        BEGIN { valid = 1; in_str = 0; esc = 0; depth = 0; started = 0; finished = 0 }
        {
            n = length($0)
            for (i = 1; i <= n; i++) {
                c = substr($0, i, 1)
                if (!started) {
                    if (c == " " || c == "\t") continue
                    if (c != "{" && c != "[") { valid = 0; exit }
                    started = 1
                    depth = 1
                    continue
                }
                if (finished) {
                    if (c != " " && c != "\t") { valid = 0; exit }
                    continue
                }
                if (in_str) {
                    if (esc) { esc = 0; continue }
                    if (c == "\\") { esc = 1; continue }
                    if (c == "\"") { in_str = 0; continue }
                    continue
                }
                if (c == "\"") { in_str = 1; continue }
                if (c == "{" || c == "[") { depth++; continue }
                if (c == "}" || c == "]") {
                    depth--
                    if (depth < 0) { valid = 0; exit }
                    if (depth == 0) finished = 1
                    continue
                }
            }
        }
        END {
            if (valid && started && finished && !in_str && depth == 0) exit 0
            exit 1
        }
    '
}

kuatiar_json() {
    if [ "${_KUATIAR_PIPE_OPEN}" -eq 1 ]; then
        _compact="$(printf '%s' "$*" | tr -d '\r\n')"
        if _kuatiar_is_single_json_container "${_compact}"; then
            _kuatiar_pipe_send "{\"schema\":\"kuatiar.outputs.v1\",\"event\":\"raw_data\",\"payload\":${_compact}}"
            return $?
        fi
    fi

    if [ -n "${_KUATIAR_EXEC}" ] && [ -x "${_KUATIAR_EXEC}" ]; then
        "${_KUATIAR_EXEC}" json "$@"
        return $?
    fi
    printf '%s\n' "$*"
}

_KUATIAR_METHODS="begin end color title caption status info notice hint success warn warning error critical debug item line code quote alert label badge gauge progress table flux json"

if [ "${ui}" != "kuatiar" ]; then
    for _km in ${_KUATIAR_METHODS}; do
        eval "${ui}_${_km}() { kuatiar_${_km} \"\$@\"; }"
    done
    unset _km
fi

if [ "${KUATIAR_SH_SHORTHANDS}" = "1" ]; then
    kuatiar_begin_sh() { kuatiar_begin "$@"; }
    kuatiar_end_sh()   { kuatiar_end "$@"; }
    color()    { kuatiar_color "$@"; }
    title()    { kuatiar_title "$@"; }
    caption()  { kuatiar_caption "$@"; }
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
    code()     { kuatiar_code "$@"; }
    quote()    { kuatiar_quote "$@"; }
    alert()    { kuatiar_alert "$@"; }
    label()    { kuatiar_label "$@"; }
    badge()    { kuatiar_badge "$@"; }
    gauge()    { kuatiar_gauge "$@"; }
    progress() { kuatiar_progress "$@"; }
    table()    { kuatiar_table "$@"; }
    flux()     { kuatiar_flux "$@"; }
    json()     { kuatiar_json "$@"; }
    help()     { kuatiar_help "$@"; }
fi

if [ -n "${BASH_VERSION:-}" ]; then
    for _km in ${_KUATIAR_METHODS}; do
        eval "${ui}.${_km}() { kuatiar_${_km} \"\$@\"; }"
    done
    unset _km
fi
