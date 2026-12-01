I will inspect the existing Jacobi work and the repository rules before changing it.
I will address the reported generator import and function-budget findings using existing helpers where appropriate.
I will regenerate data using the required oracle Python, then run focused Rust tests and the project gate.
I will preserve the authorized paths and report any environment-only checker limitations without suppressions.
The existing implementation/data are present; the required Python imports all oracle packages at the owner-specified versions. I will remove two Rust test closures and reuse existing generator helpers, then verify imports with that interpreter.
The focused test passes after removing two closures. Regeneration with the exact oracle Python leaves data unchanged; interpreter-aware pyright passes after replacing mp.re/mp.im calls with the values' real/imag properties. Running the full gate next.
