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
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include -c cobol/shim/rm_cobol.c -o "$build/rm_cobol_u.o"
cobc -x -free -Wall -I cobol/copybooks -o "$build/uncertain_replay" cobol/tests/uncertain_replay.cob "$build/rm_cobol_u.o" "$lib" -ldl -lpthread -lm
"$build/uncertain_replay" tests/data/uncertain_reference.tsv
cobc -x -free -Wall -I cobol/copybooks -o "$build/uncertain" cobol/examples/uncertain.cob "$build/rm_cobol_u.o" "$lib" -ldl -lpthread -lm
"$build/uncertain"
cobc -x -free -Wall -I cobol/copybooks -o "$build/curve_replay" cobol/tests/curve_replay.cob "$build/rm_cobol.o" "$lib" -ldl -lpthread -lm
"$build/curve_replay" tests/data/curve.tsv
