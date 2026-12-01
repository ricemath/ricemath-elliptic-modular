I will inspect the repository rules and the two reported documentation lint failures.
I will add the required Usage and See also sections without changing numerical behavior.
I will run the focused documentation checks and the configured project gate.
I will keep changes within the affected documentation and this required work record.
The documentation checker reproduces only the eta E2 failure; Jacobi already has the required headings after the existing merge. I am adding E2 usage and related API links, then checking the Rust regression and gate.
The Rust documentation regression failed before the edit and passes after adding E2 Usage and See also sections. The full gate is running; its lint-standard step reports baseline-count mismatches in two unchanged files but continues.
Completed: focused documentation regression passes, all gate tests and rustdoc checks pass, and tools/gate.sh exits zero with GATE GREEN, including the microcontroller no_std build. The two lint-baseline diagnostics concern unchanged files; numerical code and fixtures were untouched.
