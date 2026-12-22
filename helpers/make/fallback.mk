# @file fallback.mk
# @brief Standalone GNU Make ANSI & plain-text fallback helpers when `kuatiar` is absent.
#
# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

_KUATIAR_FB_COLOR := $(if $(NO_COLOR),,$(if $(filter 0 false off,$(FORCE_COLOR)),,$(if $(filter plain text json jsonl,$(KUATIAR_OUTPUT)),,1)))

ifeq ($(_KUATIAR_FB_COLOR),1)
  _C_RESET  := \033[0m
  _C_BOLD   := \033[1m
  _C_DIM    := \033[2m
  _C_GREEN  := \033[1;32m
  _C_YELLOW := \033[1;33m
  _C_RED    := \033[1;31m
  _C_CYAN   := \033[36m
  _C_BLUE   := \033[1;34m
  _C_PURPLE := \033[3;35m
  _C_GRAY   := \033[90m
else
  _C_RESET  :=
  _C_BOLD   :=
  _C_DIM    :=
  _C_GREEN  :=
  _C_YELLOW :=
  _C_RED    :=
  _C_CYAN   :=
  _C_BLUE   :=
  _C_PURPLE :=
  _C_GRAY   :=
endif

define _kuatiar_pad
$$(printf '%*s' "$$(( $(or $(1),1) * 2 ))" "")
endef

# Hierarchical titles (no horizontal rules, matching --no-rule-after)
define __title
_lvl="$(or $(2),0)"; \
_ind=$$(printf '%*s' "$$(( _lvl * 2 ))" ""); \
case "$$_lvl" in \
  0) _sym="❱❱❱"; _col="$(_C_BLUE)" ;; \
  1) _sym="❱❱";  _col="$(_C_BLUE)" ;; \
  2) _sym="❱";   _col="$(_C_CYAN)" ;; \
  *) _sym="›";   _col="$(_C_DIM)"  ;; \
esac; \
printf -- "\n %b%s%s %s%b\n" "$$_col" "$$_ind" "$$_sym" "$(1)" "$(_C_RESET)"
endef

define __line
_lvl="$(or $(1),1)"; \
_ind=$$(printf '%*s' "$$(( _lvl * 2 ))" ""); \
case "$(2):$(3)" in \
  dashed:strong) _rule="╍" ;; \
  dashed:*)      _rule="╌" ;; \
  dotted:strong) _rule="┉" ;; \
  dotted:*)      _rule="┄" ;; \
  under:thin)    _rule="▁" ;; \
  under:*)       _rule="▬" ;; \
  *:strong)      _rule="━" ;; \
  *)             _rule="─" ;; \
esac; \
_cols=$${COLUMNS:-$$(tput cols 2>/dev/null || echo 80)}; \
_w=$$(( _cols - (_lvl * 2 + 4) )); \
[ "$$_w" -lt 10 ] && _w=10; \
_bar=$$(awk -v n="$$_w" -v c="$$_rule" 'BEGIN { for (i = 0; i < n; i++) printf "%s", c }'); \
printf -- "%b%s %s%b\n" "$(_C_BLUE)" "$$_ind" "$$_bar" "$(_C_RESET)"
endef

# Bulleted list items (optional $(2)=level, $(3)=custom glyph)
define __item
_ind=$(call _kuatiar_pad,$(2)); \
_sym="$(or $(3),▪)"; \
printf -- "%b%s%s %s%b\n" "$(_C_GRAY)" "$$_ind" "$$_sym" "$(1)" "$(_C_RESET)"
endef

# Semantic status routing ($(1)=kind, $(2)=message, $(3)=level)
define __status
_ind=$(call _kuatiar_pad,$(3)); \
case "$(1)" in \
  success|completed|done) printf -- "%b%s✔ %s%b\n" "$(_C_GREEN)"  "$$_ind" "$(2)" "$(_C_RESET)" ;; \
  warning|warn)           printf -- "%b%s✱ %s%b\n" "$(_C_YELLOW)" "$$_ind" "$(2)" "$(_C_RESET)" ;; \
  error)                  printf -- "%b%s✖ %s%b\n" "$(_C_RED)"    "$$_ind" "$(2)" "$(_C_RESET)" >&2 ;; \
  critical|crit)          printf -- "%b%s▲ %s%b\n" "$(_C_RED)"    "$$_ind" "$(2)" "$(_C_RESET)" >&2 ;; \
  debug|dbg)              printf -- "%b%s❖ %s%b\n" "$(_C_PURPLE)" "$$_ind" "$(2)" "$(_C_RESET)" ;; \
  notice|noti)            printf -- "%b%s▪ %s%b\n" "$(_C_CYAN)"   "$$_ind" "$(2)" "$(_C_RESET)" ;; \
  hint)                   printf -- "%b%s⟡ %s%b\n" "$(_C_CYAN)"   "$$_ind" "$(2)" "$(_C_RESET)" ;; \
  none)                   printf -- "%s %s\n"        "$$_ind" "$(2)" ;; \
  *)                      printf -- "%b%s▪ %s%b\n" "$(_C_BLUE)"   "$$_ind" "$(2)" "$(_C_RESET)" ;; \
esac
endef

# Styled inline or line text ($(1)=text, $(2)=token, $(3)=bold, $(4)=no_newline)
define __color
case "$(2)" in \
  success|green)          _col="$(_C_GREEN)" ;; \
  warning|yellow|object)  _col="$(_C_YELLOW)" ;; \
  error|critical|red)     _col="$(_C_RED)" ;; \
  info|blue|title_*)      _col="$(_C_BLUE)" ;; \
  notice|cyan|highlight)  _col="$(_C_CYAN)" ;; \
  debug|magenta|purple)   _col="$(_C_PURPLE)" ;; \
  gray|muted|border)      _col="$(_C_GRAY)" ;; \
  *)                      _col="" ;; \
esac; \
_bld="$(if $(3),$(_C_BOLD),)"; \
printf -- "%b%b%s%b$(if $(4),,\n)" "$$_col" "$$_bld" "$(1)" "$(_C_RESET)"
endef

# Two-column help rows from "cmd=description" pairs ($(1)=quoted pairs, $(2)=level)
define __help
for _pair in $(1); do \
  _cmd="$${_pair%%=*}"; \
  _desc="$${_pair#*=}"; \
  _line=$$(printf -- "%b%-16s%b %s" "$(_C_BLUE)" "$$_cmd" "$(_C_RESET)" "$$_desc"); \
  $(call __status,none,$$_line,$(or $(2),2)); \
done
endef

# Custom inline titles & recipe progress helpers
define __message
printf -- " %b❱ %s%b\n" "$(_C_CYAN)" "$(1)" "$(_C_RESET)"
endef

define __action
printf -- " %b$(if $(2),❱,╌) %s …%b" "$(_C_BLUE)" "$(1)" "$(_C_RESET)"
endef

define __check
printf -- " ╌ Checking for %b%s%b …" "$(_C_BOLD)" "$(1)" "$(_C_RESET)"
endef

define __info
$(call __status,info,$(1),$(2))
endef

define __notice
$(call __status,notice,$(1),$(2))
endef

define __hint
$(call __status,hint,$(1),$(2))
endef

define __debug
$(call __status,debug,$(1),$(2))
endef

define __warning
$(call __status,warning,$(1),$(2))
endef

define __error
$(call __status,error,$(1),$(2))
endef

define __critical
$(call __status,critical,$(1),$(2))
endef

define __success
$(call __status,success,$(1),$(2))
endef

define __failure
printf -- "%b %s ✗%b\n" "$(_C_RED)" "$(1)" "$(_C_RESET)" >&2
endef

define __abort
{ printf -- "%b ▲ %s%b\n" "$(_C_RED)" "$(2)" "$(_C_RESET)" >&2; exit $(1); }
endef

# Returns binary path (empty if not found), without printing status output
define find_bin
$(shell command -v $(1) 2>/dev/null || ([ -x "$(HOME)/.local/bin/$(1)" ] && echo "$(HOME)/.local/bin/$(1)"))
endef
