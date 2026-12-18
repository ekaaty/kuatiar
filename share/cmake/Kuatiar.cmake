# SPDX-FileCopyrightText: 2026 Christian Tosta
# SPDX-License-Identifier: Apache-2.0
#
# Kuatiar.cmake — Semantic CMake UI helpers backed by Kuatiar bin.

include(GNUInstallDirs)

if(NOT KUATIAR_EXECUTABLE)
    find_program(KUATIAR_EXECUTABLE
        NAMES kuatiar
        HINTS
            "$ENV{KUATIAR_BIN}"
            "${CMAKE_CURRENT_LIST_DIR}/../../target/release"
            "${CMAKE_CURRENT_LIST_DIR}/../../target/debug"
            "${CMAKE_CURRENT_LIST_DIR}/../../../bin"
            "${CMAKE_SOURCE_DIR}/target/release"
            "${CMAKE_SOURCE_DIR}/target/debug"
            "${CMAKE_INSTALL_FULL_BINDIR}"
    )
endif()

if(DEFINED ENV{NO_COLOR} AND NOT "$ENV{NO_COLOR}" STREQUAL "")
    set(_KUATIAR_OUTPUT "plain")
elseif(DEFINED ENV{KUATIAR_OUTPUT} AND NOT "$ENV{KUATIAR_OUTPUT}" STREQUAL "")
    set(_KUATIAR_OUTPUT "$ENV{KUATIAR_OUTPUT}")
else()
    set(_KUATIAR_OUTPUT "rich")
endif()

function(ui_title TEXT)
    set(options NO_SUB_LINE)
    set(oneValueArgs LEVEL COLOR)
    cmake_parse_arguments(ARG "${options}" "${oneValueArgs}" "" ${ARGN})

    if(NOT DEFINED ARG_LEVEL)
        set(ARG_LEVEL 0)
    endif()

    if(KUATIAR_EXECUTABLE)
        set(_cmd "${KUATIAR_EXECUTABLE}" -o "${_KUATIAR_OUTPUT}" title -l "${ARG_LEVEL}")
        if(ARG_COLOR)
            list(APPEND _cmd -c "${ARG_COLOR}")
        endif()
        if(ARG_NO_SUB_LINE)
            list(APPEND _cmd --no-sub-line)
        endif()
        list(APPEND _cmd "${TEXT}")
        execute_process(COMMAND ${_cmd})
    else()
        message(STATUS "❱❱ ${TEXT}")
    endif()
endfunction()

function(ui_status KIND MESSAGE)
    set(options)
    set(oneValueArgs LEVEL)
    cmake_parse_arguments(ARG "${options}" "${oneValueArgs}" "" ${ARGN})

    if(NOT DEFINED ARG_LEVEL)
        set(ARG_LEVEL 1)
    endif()

    if(KUATIAR_EXECUTABLE)
        execute_process(
            COMMAND "${KUATIAR_EXECUTABLE}" -o "${_KUATIAR_OUTPUT}" status -t "${KIND}" -l "${ARG_LEVEL}" "${MESSAGE}"
        )
    else()
        if(KIND STREQUAL "error" OR KIND STREQUAL "critical")
            message(FATAL_ERROR "✖ ${MESSAGE}")
        elseif(KIND STREQUAL "warning" OR KIND STREQUAL "warn")
            message(WARNING "✱ ${MESSAGE}")
        else()
            message(STATUS "▪ ${MESSAGE}")
        endif()
    endif()
endfunction()

function(ui_item MESSAGE)
    set(options NESTED)
    set(oneValueArgs LEVEL SYMBOL)
    cmake_parse_arguments(ARG "${options}" "${oneValueArgs}" "" ${ARGN})

    if(NOT DEFINED ARG_LEVEL)
        set(ARG_LEVEL 1)
    endif()

    if(KUATIAR_EXECUTABLE)
        set(_cmd "${KUATIAR_EXECUTABLE}" -o "${_KUATIAR_OUTPUT}" item -l "${ARG_LEVEL}")
        if(ARG_NESTED)
            list(APPEND _cmd --nested)
        endif()
        if(ARG_SYMBOL)
            list(APPEND _cmd -s "${ARG_SYMBOL}")
        endif()
        list(APPEND _cmd "${MESSAGE}")
        execute_process(COMMAND ${_cmd})
    else()
        message(STATUS "  ▪ ${MESSAGE}")
    endif()
endfunction()

function(ui_line)
    set(options)
    set(oneValueArgs LEVEL TYPE STYLE COLOR)
    cmake_parse_arguments(ARG "${options}" "${oneValueArgs}" "" ${ARGN})

    if(NOT DEFINED ARG_LEVEL)
        set(ARG_LEVEL 1)
    endif()

    if(KUATIAR_EXECUTABLE)
        set(_cmd "${KUATIAR_EXECUTABLE}" -o "${_KUATIAR_OUTPUT}" line -l "${ARG_LEVEL}")
        if(ARG_TYPE)
            list(APPEND _cmd -t "${ARG_TYPE}")
        endif()
        if(ARG_STYLE)
            list(APPEND _cmd -s "${ARG_STYLE}")
        endif()
        if(ARG_COLOR)
            list(APPEND _cmd -c "${ARG_COLOR}")
        endif()
        execute_process(COMMAND ${_cmd})
    else()
        message(STATUS "  ────────────────────────────────────────────────────────────")
    endif()
endfunction()

function(ui_flux LABEL)
    if(KUATIAR_EXECUTABLE)
        execute_process(
            COMMAND "${KUATIAR_EXECUTABLE}" -o "${_KUATIAR_OUTPUT}" flux -L "${LABEL}" ${ARGN}
        )
    else()
        string(JOIN " -> " _joined ${ARGN})
        message(STATUS "  ▪ ${LABEL} ${_joined}")
    endif()
endfunction()

# Short double-underscore aliases
function(__title TEXT)
    ui_title("${TEXT}" ${ARGN})
endfunction()

function(__status KIND MESSAGE)
    ui_status("${KIND}" "${MESSAGE}" ${ARGN})
endfunction()

function(__item MESSAGE)
    ui_item("${MESSAGE}" ${ARGN})
endfunction()

function(__line)
    ui_line(${ARGN})
endfunction()

function(__flux LABEL)
    ui_flux("${LABEL}" ${ARGN})
endfunction()
