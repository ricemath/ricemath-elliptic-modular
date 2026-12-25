start: fix fmt in capi/tests/user_page.rs and C lint in capi/tests/uncertain/calls.c (strict-prototypes, uninit c[8])
calls.c: gcc lint clean now; fixing clang-tidy braces + cppcheck const
rewrote calls.c tail for clang-tidy/cppcheck; running linters
focused tests pass; committing
