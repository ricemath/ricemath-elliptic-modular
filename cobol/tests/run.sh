#!/usr/bin/env bash
# Build the C helpers and the COBOL replay program, then run it on the reference rows.
# Usage: cobol/tests/run.sh <static library of the C API> <build folder>
set -euo pipefail
lib=$1
build=$2
mkdir -p "$build"
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include -c cobol/shim/rm_cobol.c -o "$build/rm_cobol.o"
cobc -x -free -Wall -I cobol/copybooks -o "$build/replay" cobol/tests/replay.cob "$build/rm_cobol.o" "$lib" -ldl -lpthread -lm
"$build/replay" tests/fixtures/values.tsv
