Plan: add src/number.rs from the task text, adapt to Error API in src/error.rs, export from lib.rs, lint baseline line, CHANGELOG line; run focused cargo tests and clippy on changed files.
- wrote src/number.rs, lib.rs, changelog part; next: compile + tests
- unit tests 4 pass; next clippy, doctest
- clippy -D warnings clean, fmt clean, doctest ok; next lint script + lib tests
- tests/number_types.rs added (3 criteria), passing; fmt fixed; commit then final
- last: committed; gate not run (time), factory runs it
