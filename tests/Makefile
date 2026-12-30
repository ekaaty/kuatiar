# @file tests/Makefile
# @brief GNU Make integration test suite validating `kuatiar.mk` presentation macros.
#
# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

PREFIX ?= /usr/local
include ../helpers/make/kuatiar.mk

BIN := ../target/release/kuatiar

define assert_make_macro
@_out=$$(KUATIAR_OUTPUT=plain NO_COLOR=1 $(MAKE) --no-print-directory _case_$(1) 2>&1) || { \
	"$(BIN)" status -t error -l 3 -- "test_make::$(1)"; \
	printf '%s\n' "$$_out" >&2; \
	exit 1; \
}; \
case "$$_out" in \
	*$(2)*) ;; \
	*) "$(BIN)" status -t error -l 3 -- "test_make::$(1)"; printf '%s\n' "$$_out" >&2; exit 1 ;; \
esac
endef

.PHONY: test-make \
	_case_find_bin _case___color _case___title _case___subtitle _case___caption \
	_case___line _case___item _case___status _case___help _case___gauge \
	_case___progress _case___message _case___action _case___check \
	_case___info _case___notice _case___hint _case___debug \
	_case___warning _case___error _case___critical _case___success \
	_case___failure _case___abort

test-make:
	$(call assert_make_macro,find_bin,'/sh')
	$(call assert_make_macro,__color,'StyledMake')
	$(call assert_make_macro,__title,'Make Title')
	$(call assert_make_macro,__subtitle,'Make Subtitle')
	$(call assert_make_macro,__caption,'Make caption')
	$(call assert_make_macro,__line,'─')
	$(call assert_make_macro,__item,'Make item')
	$(call assert_make_macro,__status,'Make status')
	$(call assert_make_macro,__help,'MakeDesc')
	$(call assert_make_macro,__gauge,'━━━━━')
	$(call assert_make_macro,__progress,'75%')
	$(call assert_make_macro,__message,'Make message')
	$(call assert_make_macro,__action,'Make action')
	$(call assert_make_macro,__check,'Checking for make-tool')
	$(call assert_make_macro,__info,'Make info')
	$(call assert_make_macro,__notice,'Make notice')
	$(call assert_make_macro,__hint,'Make hint')
	$(call assert_make_macro,__debug,'Make debug')
	$(call assert_make_macro,__warning,'Make warning')
	$(call assert_make_macro,__error,'Make error')
	$(call assert_make_macro,__critical,'Make critical')
	$(call assert_make_macro,__success,'Make success')
	$(call assert_make_macro,__failure,'Make failure ✗')
	$(call assert_make_macro,__abort,'Make abort')
	@"$(BIN)" status -t success -l 3 -- "make: kuatiar.mk delegation & macros"

_case_find_bin:
	@printf '%s\n' "$(call find_bin,sh)"

_case___color:
	@printf '%s' "$(call __color,StyledMake,info,1,1)"

_case___title:
	@$(call __title,Make Title,0)

_case___subtitle:
	@$(call __subtitle,Make Subtitle,1)

_case___caption:
	@$(call __caption,Make caption,1)

_case___line:
	@$(call __line,1,solid,thin,border)

_case___item:
	@$(call __item,Make item,1)

_case___status:
	@$(call __status,info,Make status,1)

_case___help:
	@$(call __help,"cmd=MakeDesc")

_case___gauge:
	@$(call __gauge,50,100,Disk,info)

_case___progress:
	@$(call __progress,75,Build,highlight)

_case___message:
	@$(call __message,Make message)

_case___action:
	@$(call __action,Make action,1)

_case___check:
	@$(call __check,make-tool)

_case___info:
	@$(call __info,Make info,1)

_case___notice:
	@$(call __notice,Make notice,1)

_case___hint:
	@$(call __hint,Make hint,1)

_case___debug:
	@$(call __debug,Make debug,1)

_case___warning:
	@$(call __warning,Make warning,1)

_case___error:
	@$(call __error,Make error,1)

_case___critical:
	@$(call __critical,Make critical,1)

_case___success:
	@$(call __success,Make success,1)

_case___failure:
	@$(call __failure,Make failure)

_case___abort:
	@( $(call __abort,42,Make abort) ) || test $$? -eq 42

