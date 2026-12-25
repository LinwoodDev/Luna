#!/bin/sh
set -eu

# Docker CLI arguments take precedence over Action inputs.
if [ "$#" -gt 0 ]; then
    exec luna_cli "$@"
fi

if [ -n "${INPUT_ARGS:-}" ]; then
    # Legacy raw args are whitespace-separated, with glob expansion disabled.
    set -f
    set -- $INPUT_ARGS
    exec luna_cli "$@"
fi

COMMAND="${INPUT_COMMAND:-generate}"
set -- "$COMMAND"

case "$COMMAND" in
    index|get)
        if [ "$COMMAND" = index ] && [ -n "${INPUT_PATH:-}" ]; then
            set -- "$@" "$INPUT_PATH"
        fi
        set -- "$@" "${INPUT_INSPECT:-assets}"
        if [ -n "${INPUT_NAME:-}" ]; then
            set -- "$@" "$INPUT_NAME"
        fi
        ;;
    generate|schema)
        if [ -n "${INPUT_PATH:-}" ]; then
            set -- "$@" "$INPUT_PATH"
        fi
        ;;
    docs|build)
        if [ -n "${INPUT_INDEX_PATH:-}" ]; then
            set -- "$@" "${INPUT_PATH:-output/docs}" "$INPUT_INDEX_PATH"
        elif [ -n "${INPUT_PATH:-}" ]; then
            set -- "$@" "$INPUT_PATH"
        fi
        if [ -n "${INPUT_PAGE_SIZE:-}" ]; then
            set -- "$@" --page-size "$INPUT_PAGE_SIZE"
        fi
        if [ -n "${INPUT_BUNDLE:-}" ]; then
            set -- "$@" --bundle "$INPUT_BUNDLE"
        fi
        if [ -n "${INPUT_CUSTOM_ROOT:-}" ]; then
            set -- "$@" --custom-root "$INPUT_CUSTOM_ROOT"
        fi
        if [ -n "${INPUT_BASE_PATH:-}" ]; then
            set -- "$@" --base-path "$INPUT_BASE_PATH"
        fi
        ;;
    check|validate)
        if [ -n "${INPUT_PATH:-}" ]; then
            set -- "$@" --path "$INPUT_PATH"
        fi
        ;;
esac

exec luna_cli "$@"
