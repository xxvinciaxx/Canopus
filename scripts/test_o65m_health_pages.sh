#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
for page in SLEEP PRESSURE BREATH; do
    "${CC:-cc}" -std=c11 -Wall -Wextra -Werror -Isdk/c \
        -Itargets/redmi-watch-5-esim-3.110.078/generated -D"PAGE_$page" \
        tests/host/test_o65m_health_pages.c runtime/ui/canopus_ui.c -o "$out/check"
    "$out/check"
    echo "$page UI passed"
done
