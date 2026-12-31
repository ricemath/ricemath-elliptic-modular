I will read the repository rules and documented Python API before writing the assistant catalog.
I will add the supplied checker, plain-language search questions, and installed-resource validation.
I will use existing documentation for meanings and sources and run focused checks only.
The factory will run the full gate, as required by the session instructions.
- 2026-12-31T09:57:01Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-75aed4ba13344442b6db8d0b514abed5.md.

Read the public Python wrapper table and documentation; wrote the supplied checker and a resource test first. Next: build the local C library and populate documented entries.
The local C library built successfully; the checker passes ruff unchanged. The resource test is running against the catalog before it exists to establish the required failure.
The documentation provides input units and runnable examples for all 73 functions. Adapting result serialization for this package’s dataclass records and complex values.
- 2026-12-31T09:59:23Z launcher: no commit for 60 s; 233 s elapsed. Files changed so far: docs/worker-notes/demand-75aed4ba13344442b6db8d0b514abed5.md, python/tests/test_assistant.py, tools/check_assistant.py.
The resource test failed as expected. Catalog generation now covers documented input tables and examples; resolving bibliography aliases for the curve wrappers.
All 72 documented examples run, all 39 questions find their target in the first three, and the checker self-test passes. The resource test now passes; next validate an actual installed wheel.
Compared generated example results with the existing Python documentation; checking any differences before the installed-wheel run. Catalog entries are compact to stay within the task addition limit.
All 72 generated results match the existing documented examples. Replaced the temporary pytest packaging test with a standalone installed-resource script and a Rust checker test to follow this task’s test-language rule.
The offline wheel built and explicitly includes assistant.json. mw-test misrouted both Python and Rust selections; running the same focused tests directly and validating the installed wheel resource.
Installed-wheel resource validation passed. Added native-builtin discovery and complex argument construction for the pyo3 backend, and moved checker rejection coverage to Node so crate package tests need no out-of-package tool.
The checker now also passes against the installed pyo3 wheel, finding all 72 functions. Extended Node tests cover native builtins, form exclusion, dataclass records, and complex argument objects.
Completed: the entire new tools/gate.d/58-assistant.sh step exits 0, including Node rejection tests, both checker modes, ruff, and the installed-wheel resource comparison. All 72 examples match the existing documentation; all 39 questions pass. The full gate remains for the factory, as instructed.
