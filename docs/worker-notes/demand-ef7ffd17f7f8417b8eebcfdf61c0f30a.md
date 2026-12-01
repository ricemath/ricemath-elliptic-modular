Implement the complex Jacobi row from the module contract and existing real Jacobi API.
Write replay and route P tests first and confirm the missing API fails to compile.
Keep changes to the three row files plus this required worker record.
Run the focused tests and declared gate; preserve fixtures and shared helpers.
Confirmed the new test fails with unresolved imports for all four missing functions; implemented the prescribed addition formulas, input checks, docs, and spec status. Next run the focused suite.
All 11 focused tests passed in 0.01 seconds, including every fixture replay and route P grid. The full gate is running; checking the final diff and row size.
The gate passed fixture integrity, specs, and formatting, then failed clippy::type_complexity on the mandated exact triple return signature. An alias changes that signature; suppression conflicts with the no-new-lint-allow guardrail. Recorded the two owner options in NEEDS_OWNER.json.
Stopped with all four functions and all 11 focused tests written and passing; full gate requires the owner's signature-or-lint exception. No fixtures, helpers, tools, or shared modules changed.
