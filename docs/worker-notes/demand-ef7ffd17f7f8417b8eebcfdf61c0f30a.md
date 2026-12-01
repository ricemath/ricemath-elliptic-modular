I will inspect the existing Jacobi complex implementation and the reported type-complexity lint.
I will preserve the specified public signatures and mathematical method while making the smallest lint fix.
I will run the focused Jacobi complex tests and the declared project gate, and record the outcomes here.
Added a private tuple alias for the complex Jacobi triple; its underlying return type and calculations are unchanged. All 11 focused tests passed.
The first gate run requested signature formatting; corrected it. The full gate then passed, including Clippy, standard and no_std tests, documentation, and the microcontroller build, ending GATE GREEN.
Finished: the reported lint is fixed, validation passed, and no protected source, spec, fixture, or tooling files were changed.
