# Keep every diagnostic, including launcher and linker failures before the first test.
{ print }
/^test result: ok\./ { total += $4 }
/^test result: FAILED\./ { failed = 1 }
END {
    printf "package test: %d tests passed in the unpacked package\n", total
    if (failed || total == 0) exit 1
}
