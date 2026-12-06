I will inspect the existing replay guard change and shared replay tolerance logic.
I will reproduce the reported failure and identify a product change that fixes its cause.
I will preserve numerical outputs and fixture provenance, then run focused tests and tools/gate.sh.
The retained replay guard passes all 11 tests; the base guard used a fixed 1e-5 perturbation that wider generated tolerances can accept. I am checking the generator and replay bounds before deciding whether any product change is justified.
A new Rust regression fails because the constant ellipe(0) endpoint inherits the worst tolerance of negative parameters. I isolated that endpoint in the oracle generator and documented the reason in its spec; library arithmetic stays unchanged.
The endpoint regression failed as expected. Fixture regeneration is blocked by missing mpmath in the default Python; I am checking available offline runtimes. The gate also needs writable Go lint caches, so its next run will use task-local cache directories.
The declared oracle packages are now available in an isolated test runtime; regeneration has completed f64 with routes O/S agreeing. The gate is running with writable task-local Go lint caches; next I will check that only ellipe(0) tolerance cells changed.
Regeneration and MANIFEST validation succeeded; all 12 replay guard tests pass in 0.25 seconds. The fixture diff changes only generator metadata and the ellipe(0) tolerance from 64 to 16; Rust numerical source is untouched. Checking density 10 and the full gate next.
