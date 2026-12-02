Implement the authorized stateless C interface for the nine real core functions.
Read the plan and repository rules, then write boundary tests before implementation.
Keep changes to the named task files plus this required worker record.
Run focused tests, no_std compilation, lint validation, and the project gate.
Tests first failed because the C package did not exist; added the crate and direct real exports, now checking compilation and lints.
Focused f64/f32 tests and workspace Clippy pass without exceptions; checking the installed firmware target and running the full gate.
The thumbv7em-none-eabihf release staticlib build passes with no default features and warnings denied; the full gate has passed lint checks and is running workspace tests.
Completed: all nine real exports in both precisions, stateless error codes, static texts, and C layout tests are implemented; tools/gate.sh exited 0 with final line GATE GREEN. Firmware no_std staticlib compilation also passed; no lint exceptions or core signature changes were needed. Changes remain on disk for the launcher to commit.
