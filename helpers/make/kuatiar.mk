# @file kuatiar.mk
# @brief GNU Make semantic UI module delegating to `kuatiar.sh` (0.11.0).
#
# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

PREFIX ?= /usr/local
_KUATIAR_MK_DIR := $(dir $(lastword $(MAKEFILE_LIST)))

KUATIAR_SH ?= $(firstword $(wildcard \
	$(PREFIX)/share/kuatiar/shell/kuatiar.sh \
	/usr/local/share/kuatiar/shell/kuatiar.sh \
	/usr/share/kuatiar/shell/kuatiar.sh \
	$(_KUATIAR_MK_DIR)../shell/kuatiar.sh))

# Safe single-quote escape for static Make arguments: ' -> '\''
_kuatiar_sh_quote = '$(subst ','\'',$(1))'

define _kuatiar_sh_exec
if [ -r "$(KUATIAR_SH)" ]; then \
	KUATIAR_SH_SHORTHANDS=0 sh -c '. "$$1"; shift; "$$@"' _ "$(KUATIAR_SH)" $(1); \
else \
	$(2); \
fi
endef

# Returns binary path (empty if not found), without printing status output
define find_bin
$(shell command -v $(1) 2>/dev/null || ([ -x "$(HOME)/.local/bin/$(1)" ] && echo "$(HOME)/.local/bin/$(1)"))
endef

# Styled inline or line text ($(1)=text, $(2)=color, $(3)=bold, $(4)=no_newline)
define __color
$(if $(wildcard $(KUATIAR_SH)),$(shell KUATIAR_SH_SHORTHANDS=0 sh -c '. "$$1"; shift; kuatiar_color "$$@"' _ "$(KUATIAR_SH)" $(call _kuatiar_sh_quote,$(if $(3),bold ,)$(or $(2),default)) $(call _kuatiar_sh_quote,$(1)))$(if $(4),,$(shell printf '\n')),$(1))
endef

# Hierarchical titles (no horizontal rules by default)
define __title
$(call _kuatiar_sh_exec,kuatiar_title --no-rule-after -l $(call _kuatiar_sh_quote,$(or $(2),0)) -- $(call _kuatiar_sh_quote,$(1)),printf '\n ❱ %s\n' $(call _kuatiar_sh_quote,$(1)))
endef

# Hierarchical subtitles (no horizontal rules)
define __subtitle
$(call _kuatiar_sh_exec,kuatiar_title --no-rule-after -l $(call _kuatiar_sh_quote,$(or $(2),1)) -- $(call _kuatiar_sh_quote,$(1)),printf '\n -- %s --\n' $(call _kuatiar_sh_quote,$(1)))
endef

# Secondary microcopy caption ($(1)=text, $(2)=level)
define __caption
$(call _kuatiar_sh_exec,kuatiar_caption -l $(call _kuatiar_sh_quote,$(or $(2),1)) -- $(call _kuatiar_sh_quote,$(1)),printf '  %s\n' $(call _kuatiar_sh_quote,$(1)))
endef

# Horizontal separator rule ($(1)=level, $(2)=style, $(3)=weight, $(4)=color)
define __line
$(call _kuatiar_sh_exec,kuatiar_line -l $(call _kuatiar_sh_quote,$(or $(1),1)) $(if $(2),-s $(call _kuatiar_sh_quote,$(2))) $(if $(3),-W $(call _kuatiar_sh_quote,$(3))) $(if $(4),-c $(call _kuatiar_sh_quote,$(4))),printf '  ----------------------------------------\n')
endef

# Bulleted list items ($(1)=text, $(2)=level, $(3)=custom_icon)
define __item
$(call _kuatiar_sh_exec,kuatiar_item -l $(call _kuatiar_sh_quote,$(or $(2),1)) $(if $(3),-i $(call _kuatiar_sh_quote,$(3))) -- $(call _kuatiar_sh_quote,$(1)),printf '    ▪ %s\n' $(call _kuatiar_sh_quote,$(1)))
endef

# Semantic status routing ($(1)=kind, $(2)=message, $(3)=level)
define __status
$(call _kuatiar_sh_exec,kuatiar_status -t $(call _kuatiar_sh_quote,$(or $(1),info)) -l $(call _kuatiar_sh_quote,$(or $(3),1)) -- $(call _kuatiar_sh_quote,$(2)),printf '  [%s] %s\n' $(call _kuatiar_sh_quote,$(or $(1),info)) $(call _kuatiar_sh_quote,$(2)))
endef

# Two-column help rows from "cmd=description" pairs ($(1)=quoted pairs, $(2)=level)
define __help
$(call _kuatiar_sh_exec,kuatiar_help $(1),printf '  %s\n' $(1))
endef

# Resource capacity gauge ($(1)=value, $(2)=max, $(3)=label, $(4)=type)
define __gauge
$(call _kuatiar_sh_exec,kuatiar_gauge -m $(call _kuatiar_sh_quote,$(or $(2),100)) $(if $(3),-L $(call _kuatiar_sh_quote,$(3))) -t $(call _kuatiar_sh_quote,$(or $(4),success)) -- $(call _kuatiar_sh_quote,$(or $(1),0)),printf '  %s: %s/%s\n' $(call _kuatiar_sh_quote,$(or $(3),Gauge)) $(call _kuatiar_sh_quote,$(or $(1),0)) $(call _kuatiar_sh_quote,$(or $(2),100)))
endef

# Percentage progress bar ($(1)=value, $(2)=label, $(3)=color)
define __progress
$(call _kuatiar_sh_exec,kuatiar_progress $(if $(2),-L $(call _kuatiar_sh_quote,$(2))) $(if $(3),-c $(call _kuatiar_sh_quote,$(3))) -- $(call _kuatiar_sh_quote,$(or $(1),0)),printf '  %s: %s%%\n' $(call _kuatiar_sh_quote,$(or $(2),Progress)) $(call _kuatiar_sh_quote,$(or $(1),0)))
endef

# Custom inline titles & recipe progress helpers
define __message
$(call _kuatiar_sh_exec,kuatiar_title --no-rule-after -l 2 -c cyan -- $(call _kuatiar_sh_quote,$(1)),printf ' ❱ %s\n' $(call _kuatiar_sh_quote,$(1)))
endef

define __action
$(call _kuatiar_sh_exec,kuatiar_title --no-rule-after -l $(if $(2),2,3) -c blue -- $(call _kuatiar_sh_quote,$(1) …),printf ' ╌ %s …\n' $(call _kuatiar_sh_quote,$(1)))
endef

define __check
$(call __status,info,Checking for $(1) …,2)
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
$(call __status,error,$(1) ✗,1)
endef

define __abort
{ $(call _kuatiar_sh_exec,kuatiar_status -t critical -l 1 -- $(call _kuatiar_sh_quote,$(2)),printf ' ▲ %s\n' $(call _kuatiar_sh_quote,$(2)) >&2); exit $(1); }
endef
