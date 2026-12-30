# @file make/test_functions.mk
# @brief Reusable GNU Make test runner macros for Rust workspace and wrapper suites.
#
# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

define run_cargo_test
@$(call __info,Running workspace test suite (cargo test)...,2)
@_rc=0; \
_out=$$($(CARGO) test --workspace 2>&1) || _rc=$$?; \
KUATIAR_SH_SHORTHANDS=0 sh -c ' \
	. "$$1"; \
	printf "%s\n" "$$2" | while IFS= read -r _line; do \
		case "$$_line" in \
			"test "*" ... ok") \
				_name=$${_line#test }; \
				kuatiar_status -t success -l 3 -- "$${_name% ... ok}" ;; \
			"test "*" ... FAILED") \
				_name=$${_line#test }; \
				kuatiar_status -t error -l 3 -- "$${_name% ... FAILED}" ;; \
			"test "*" ... ignored") \
				_name=$${_line#test }; \
				kuatiar_status -t warning -l 3 -- "$${_name% ... ignored}" ;; \
		esac; \
	done \
' _ "$(KUATIAR_SH)" "$$_out"; \
if [ "$$_rc" -ne 0 ]; then \
	printf '%s\n' "$$_out" >&2; \
	exit "$$_rc"; \
fi
@echo
endef

define run_helper_tests
@$(call __info,Running Shell wrapper test suite (kuatiar.sh)...,2)
@bash tests/test_shell.sh
@$(call __info,Running GNU Make helper suite (kuatiar.mk)...,2)
@$(MAKE) --no-print-directory -C tests test-make
@if command -v cmake >/dev/null 2>&1; then \
	$(call __info,Running CMake helper suite (Kuatiar.cmake)...,2); \
	_bdir=$$(mktemp -d); \
	_out=$$(cmake -S tests -B "$$_bdir" 2>&1) || { rm -rf "$$_bdir"; printf '%s\n' "$$_out" >&2; exit 1; }; \
	rm -rf "$$_bdir"; \
	printf '%s\n' "$$_out" | grep -v '^-- '; \
fi
@echo
endef

define run_linters
@$(call __info,Checking Rust formatting (cargo fmt)...,2)
@$(CARGO) fmt --all -- --check
@$(call __info,Running Clippy lints (-D warnings)...,2)
@$(CARGO) clippy --workspace --all-targets -- -D warnings
@if command -v shellcheck >/dev/null 2>&1; then \
	$(call __info,Checking POSIX sh & Bash wrappers (shellcheck)...,2); \
	shellcheck -s sh helpers/shell/kuatiar.sh; \
	shellcheck -s bash helpers/shell/kuatiar.sh tests/test_shell.sh; \
	shellcheck -s dash helpers/shell/kuatiar.sh tests/test_shell.sh; \
	shellcheck -s ash helpers/shell/kuatiar.sh tests/test_shell.sh; \
fi
@if command -v reuse >/dev/null 2>&1; then \
	$(call __info,Auditing SPDX & REUSE license compliance (reuse lint)...,2); \
	reuse lint >/dev/null; \
fi
endef
