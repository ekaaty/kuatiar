# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0
#
# kuatiar.mk — Semantic GNU Make macros backed by Kuatiar bin with ANSI fallback.

PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin

define _kuatiar_find_bin
$(shell \
	if [ -n "$(KUATIAR_BIN)" ] && [ -x "$(KUATIAR_BIN)" ]; then echo "$(KUATIAR_BIN)"; \
	elif [ -x "./target/release/kuatiar" ]; then echo "./target/release/kuatiar"; \
	elif [ -x "./target/debug/kuatiar" ]; then echo "./target/debug/kuatiar"; \
	elif [ -x "$(BINDIR)/kuatiar" ]; then echo "$(BINDIR)/kuatiar"; \
	else command -v kuatiar 2>/dev/null; fi)
endef

_KUATIAR_BIN := $(strip $(call _kuatiar_find_bin))
_KUATIAR_USE_COLOR := $(if $(NO_COLOR),,$(if $(filter 0 false off,$(FORCE_COLOR)),,1))

ifeq ($(_KUATIAR_USE_COLOR),1)
  _KC_RESET  := \x1b[0m
  _KC_BOLD   := \x1b[1m
  _KC_GREEN  := \x1b[32m
  _KC_YELLOW := \x1b[33m
  _KC_RED    := \x1b[31m
  _KC_CYAN   := \x1b[36m
  _KC_BLUE   := \x1b[34m
  _KC_PURPLE := \x1b[35m
else
  _KC_RESET  :=
  _KC_BOLD   :=
  _KC_GREEN  :=
  _KC_YELLOW :=
  _KC_RED    :=
  _KC_CYAN   :=
  _KC_BLUE   :=
  _KC_PURPLE :=
endif

# Pure POSIX/ANSI fallback snippets (reused both when binary is absent and if removed mid-recipe)
define _kuatiar_fb_title
printf -- "\n $(_KC_BOLD)$(_KC_BLUE)❱❱ %s$(_KC_RESET)\n" "$(1)"
endef

define _kuatiar_fb_status
$(if $(filter error critical,$(1)),\
	printf -- "  $(_KC_RED)✖ %s$(_KC_RESET)\n" "$(2)" >&2,\
$(if $(filter warning warn,$(1)),\
	printf -- "  $(_KC_YELLOW)✱ %s$(_KC_RESET)\n" "$(2)",\
$(if $(filter success done completed,$(1)),\
	printf -- "  $(_KC_GREEN)✔ %s$(_KC_RESET)\n" "$(2)",\
	printf -- "  $(_KC_CYAN)▪ %s$(_KC_RESET)\n" "$(2)")))
endef

define _kuatiar_fb_item
printf -- "    ▪ %s\n" "$(1)"
endef

define _kuatiar_fb_line
printf -- "  ────────────────────────────────────────────────────────────\n"
endef

define _kuatiar_fb_flux
printf -- "  ▪ %s %s\n" "$(1)" "$(2)"
endef

ifneq ($(_KUATIAR_BIN),)

# Primary `ui_*` macros with runtime fallback if binary is deleted mid-recipe (e.g., `make clean`)
define ui_title
@if [ -x "$(_KUATIAR_BIN)" ]; then \
	"$(_KUATIAR_BIN)" title -l $(if $(strip $(2)),$(strip $(2)),0) "$(1)"; \
else \
	$(call _kuatiar_fb_title,$(1)); \
fi
endef

define ui_table
@if [ -x "$(_KUATIAR_BIN)" ]; then \
	"$(_KUATIAR_BIN)" table --title "$(1)" -H "$(2),$(3)" $(4); \
else \
	printf -- "\n  [ %s ]\n" "$(1)"; \
fi
endef

define ui_status
@if [ -x "$(_KUATIAR_BIN)" ]; then \
	"$(_KUATIAR_BIN)" status -t $(strip $(1)) -l $(if $(strip $(3)),$(strip $(3)),1) "$(2)"; \
else \
	$(call _kuatiar_fb_status,$(1),$(2)); \
fi
endef

define ui_item
@if [ -x "$(_KUATIAR_BIN)" ]; then \
	"$(_KUATIAR_BIN)" item -l $(if $(strip $(2)),$(strip $(2)),1) "$(1)"; \
else \
	$(call _kuatiar_fb_item,$(1)); \
fi
endef

define ui_line
@if [ -x "$(_KUATIAR_BIN)" ]; then \
	"$(_KUATIAR_BIN)" line -l $(if $(strip $(1)),$(strip $(1)),1); \
else \
	$(call _kuatiar_fb_line); \
fi
endef

define ui_flux
@if [ -x "$(_KUATIAR_BIN)" ]; then \
	"$(_KUATIAR_BIN)" flux -L "$(1)" $(2); \
else \
	$(call _kuatiar_fb_flux,$(1),$(2)); \
fi
endef

define ui_abort
{ if [ -x "$(_KUATIAR_BIN)" ]; then "$(_KUATIAR_BIN)" status -t critical -l 1 "$(2)"; else printf -- "  $(_KC_RED)▲ %s$(_KC_RESET)\n" "$(2)" >&2; fi; exit $(1); }
endef

else

define ui_title
@$(call _kuatiar_fb_title,$(1))
endef

define ui_status
@$(call _kuatiar_fb_status,$(1),$(2))
endef

define ui_item
@$(call _kuatiar_fb_item,$(1))
endef

define ui_line
@$(call _kuatiar_fb_line)
endef

define ui_flux
@$(call _kuatiar_fb_flux,$(1),$(2))
endef

define ui_abort
{ printf -- "  $(_KC_RED)▲ %s$(_KC_RESET)\n" "$(2)" >&2; exit $(1); }
endef

endif

# Short double-underscore aliases (functions.mk style)
__title  = $(call ui_title,$(1),$(2))
__table  = $(call ui_table,$(1),$(2),$(3),$(4))
__status = $(call ui_status,$(1),$(2),$(3))
__item   = $(call ui_item,$(1),$(2))
__line   = $(call ui_line,$(1))
__flux   = $(call ui_flux,$(1),$(2))
__abort  = $(call ui_abort,$(1),$(2))
