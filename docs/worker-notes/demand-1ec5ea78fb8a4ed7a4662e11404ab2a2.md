Implement the nome and inverse row using the existing module definitions and permitted sources.
Write replay and property tests first and verify they fail before implementation.
Keep changes to the row file set plus these required worker notes.
Run the focused Rust tests and the declared gate, then report the results.
Read the plan, specs, module method and shared helpers; the new focused test fails with unresolved imports for both missing functions. Implementing the specified evaluation order next.
Implemented both functions and docs, and changed only spec status lines. Fixed the property test's ambiguous float type; all seven focused tests now pass, including every expected replay row. The full gate is running.
Finished: tools/gate.sh exited 0 with GATE GREEN; clippy, docs, fixture integrity, default and no_std host tests all passed. Microcontroller target build was skipped because the target is not installed. No protected implementation, fixture, helper or tool files were edited.
