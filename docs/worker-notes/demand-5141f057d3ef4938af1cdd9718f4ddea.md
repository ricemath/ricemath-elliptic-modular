This row adds a runnable WebAssembly example and checks its documented output.
I will inspect the wrapper and gate, then update only the six named task files.
I will run the example, prove that a changed output number fails, and restore it.
I will run the project gate and record results here; the launcher handles commits.
The target and Node 22 are installed. The new gate comparison fails because example.mjs does not yet exist, proving the initial failing check. CodeGraph has no relevant indexed source, so task files are read directly.
Added the 16-line Node example covering complete integrals, nome, f32 Jacobi, theta and modular reduction, plus a core error. Added build/use/rules documentation and the three release-document additions. Building the module next so the expected output comes directly from a run.
The module builds and the output block was captured from Node. The exact gate step passes, fails after changing the documented ellipk number, and passes after restoration. Record this deliberate mismatch check in the launcher commit message. A transient sandbox no-space error required retrying the output capture; no protected files were touched.
Full gate is running: fixtures, specs, formatting, clippy, C checks and JavaScript syntax have passed so far. Review confirms README gains only its requested section, CHANGELOG one entry, and PLAN one row. The example is 16 lines; task changes remain below 400 lines.
Focused checks also pass for missing Node and missing target SKIPPED paths, all four required document headings, all status rows done, and the 40-line example limit. Full gate is still compiling workspace test binaries; no test failure has been reported.
Workspace tests, no_std host tests, rustdoc, microcontroller builds and C smoke/document examples pass. The gate has reached Go checks. No further implementation changes are needed.
The full gate stopped at staticcheck because its default cache is on a read-only filesystem. I will rerun the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE set to writable temporary directories; no repository setting or protected file changes are needed.
The gate rerun uses only temporary cache environment overrides. The deliberate output mismatch is restored, the document contains actual module output, and no protected implementation or fixture file has changed.
The cache override resolves staticcheck; Go lint reports zero issues. The rerun has reached Go race tests and benchmarks. The six implementation/document files are complete, with only the full gate result pending.
Go race tests pass and cross builds are running. The complete change also passes git diff --check. No additional files or source edits were necessary after the initial implementation.
