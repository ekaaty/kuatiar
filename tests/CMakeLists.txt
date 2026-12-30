# @file tests/CMakeLists.txt
# @brief CMake integration test harness validating `Kuatiar.cmake` presentation functions.
#
# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0

cmake_minimum_required(VERSION 3.20)
project(kuatiar_cmake_suite NONE)

list(APPEND CMAKE_MODULE_PATH "${CMAKE_CURRENT_LIST_DIR}/../helpers/cmake")
include(Kuatiar)

set(_BIN "${CMAKE_CURRENT_LIST_DIR}/../target/release/kuatiar")

function(_assert_cmake FUNC_NAME EXPECTED)
    execute_process(
        COMMAND "${CMAKE_COMMAND}" -E env
            "KUATIAR_OUTPUT=plain"
            "NO_COLOR=1"
            "${CMAKE_COMMAND}"
            -D "_FUNC=${FUNC_NAME}"
            -D "_HELPER_DIR=${CMAKE_CURRENT_LIST_DIR}/../helpers/cmake"
            -P "${CMAKE_CURRENT_LIST_DIR}/cmake_case.cmake"
        OUTPUT_VARIABLE _out
        ERROR_VARIABLE _err
        RESULT_VARIABLE _rc
    )
    set(_combined "${_out}${_err}")
    string(FIND "${_combined}" "${EXPECTED}" _pos)
    if(NOT (_rc EQUAL 0 AND _pos GREATER -1))
        execute_process(COMMAND "${_BIN}" -o rich status -t error -l 3 -- "test_cmake::${FUNC_NAME}")
        message(FATAL_ERROR "CMake assertion failed for ${FUNC_NAME}: expected '${EXPECTED}', got:\n${_combined}")
    endif()
endfunction()

_assert_cmake("__title"    "CMAKE TITLE")
_assert_cmake("__caption"  "CMake caption")
_assert_cmake("__line"     "─")
_assert_cmake("__item"     "CMake item")
_assert_cmake("__status"   "CMake status")
_assert_cmake("__color"    "CMakeColor")
_assert_cmake("__code"     "set(X 1)")
_assert_cmake("__quote"    "CMake quote")
_assert_cmake("__alert"    "[CMakeAlert] CMake body")
_assert_cmake("__label"    "[ CMAKE_TAG ]")
_assert_cmake("__badge"    "[ ✔ CMAKE_OK ]")
_assert_cmake("__gauge"    "━━━━━")
_assert_cmake("__progress" "80%")
_assert_cmake("__help"     "CMakeDesc")
_assert_cmake("__flux"     "StepA")
_assert_cmake("__message"  "CMake message")
_assert_cmake("__action"   "CMake action")
_assert_cmake("__check"    "Checking for cmake-pkg")
_assert_cmake("__info"     "CMake info")
_assert_cmake("__notice"   "CMake notice")
_assert_cmake("__hint"     "CMake hint")
_assert_cmake("__debug"    "CMake debug")
_assert_cmake("__warning"  "CMake warning")
_assert_cmake("__error"    "CMake error")
_assert_cmake("__critical" "CMake critical")
_assert_cmake("__success"  "CMake success")
_assert_cmake("__failure"  "CMake failure ✗")
_assert_cmake("ui_title"   "UI Title")
_assert_cmake("ui_line"    "━")
_assert_cmake("ui_item"    "UI item")
_assert_cmake("ui_status"  "UI status")
_assert_cmake("ui_flux"    "UiStep")

execute_process(COMMAND "${_BIN}" -o rich status -t success -l 3 -- "cmake: Kuatiar.cmake delegation & macros")
