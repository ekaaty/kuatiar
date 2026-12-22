# @file kuatiar.mk
# @brief GNU Make semantic UI module: loads `fallback.mk` and overrides with `kuatiar` when available.
#
# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

_KUATIAR_MK_DIR := $(dir $(lastword $(MAKEFILE_LIST)))
include $(_KUATIAR_MK_DIR)fallback.mk

KUATIAR_BIN ?= $(call find_bin,kuatiar)

ifneq ($(strip $(KUATIAR_BIN)),)

define __color
"$(KUATIAR_BIN)" color -t "$(or $(2),default)" $(if $(3),-b,) $(if $(4),-n,) -- "$(1)"
endef

define __title
"$(KUATIAR_BIN)" title --no-rule-after -l "$(or $(2),0)" -- "$(1)"
endef

define __line
"$(KUATIAR_BIN)" line -l "$(or $(1),1)" $(if $(2),-t "$(2)",) $(if $(3),-s "$(3)",)
endef

define __item
"$(KUATIAR_BIN)" item -l "$(or $(2),1)" $(if $(3),-s "$(3)",) -- "$(1)"
endef

define __status
"$(KUATIAR_BIN)" status -t "$(or $(1),info)" -l "$(or $(3),1)" -- "$(2)"
endef

define __help
"$(KUATIAR_BIN)" table --no-borders --key-color title_0 $(foreach r,$(1),-r $(r))
endef

define __message
"$(KUATIAR_BIN)" title --no-rule-after -l 2 -c cyan -- "$(1)"
endef

define __action
"$(KUATIAR_BIN)" title --no-rule-after -l $(if $(2),2,3) -c blue -- "$(1) …"
endef

endif
