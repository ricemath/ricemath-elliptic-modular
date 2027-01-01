Post-check repair: inspect the batch implementation and Python lint findings.
Fix buffer test error typing and unused imports without changing the batch API.
Run focused Python checks and relevant batch tests; the factory runs the full gate.
Confirmed the batch implementation already exists. Reproduced Vulture; direct Refurb passes. Updated dynamic index assertions and made the buffer annotation explicit.
Pyright and Vulture now pass. Ruff required a default in dynamic index lookups; verifying with the repository Ruff configuration and running batch checks across all three interfaces.
Rust batch tests: 4 passed. C batch check and Python standalone checks passed, including pyo3. mw-test treated the Python path as a Rust filter and collected no tests; the standalone gate command verified Python instead.
The Rust mw-test invocation also failed in its wrapper (--collect-only passed to cargo); direct cargo test --test batch passed all four tests. Final: reported Python findings repaired, focused checks green, full gate deferred to factory as instructed.
