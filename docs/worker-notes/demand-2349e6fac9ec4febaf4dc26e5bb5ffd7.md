I will resolve the retained Python public API documentation failures for the existing batch calls.
I will read the repository rules and focused tests before editing the affected documentation.
I will preserve the batch implementation and run focused checks through the available test runner.
The full gate is reserved for merge tests and will not be started in this session.
The retained batch documentation is already present in both Python pages; the first mw-test call selected Cargo and rejected Python paths. I will select the Python runner explicitly and verify before changing existing content.
Running mw-test from python/ selects the Python runner. The C shared library is building offline with two jobs so the existing documentation tests can import the package.
The shared C library built successfully. mw-test is configured for Cargo even for Python paths; I used its bounded subprocess runner directly with an explicit focused pytest command. I am checking the retained Java coverage finding while the Python checks finish.
All eight focused Python documentation tests and 17 Rust batch/coverage tests passed. Java CoverageTest reproduced the four missing batch adapters. I added only those four named deferrals and README reasons, with checks that unknown or orphan batch forms remain subject to coverage.
The Java fix is in place and recompiling with warnings as errors. Next I will run Java coverage and dependent Java tests, the existing Python batch buffer checks, and the focused C batch lint; full-gate and whole-workspace runs remain reserved for merge tests.
Java CoverageTest now passes for all 204 header functions. The focused C batch clang-tidy command exits 0 and the user-page checker passes. The final focused run includes the dependent Java tests plus Python documentation and buffer tests; no gate command is being run.
