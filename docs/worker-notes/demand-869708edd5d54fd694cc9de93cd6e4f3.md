Will implement the optional cgo package over the existing C API within the assigned Go and documentation paths.
Read the plan and interface definitions, then write fixture agreement and isolation tests before wrappers.
Validate the focused Go tests and benchmarks, document measured results, and run the project gate.
The launcher owns commits; this run will leave reviewed files on disk.
Read the plan, header, C ownership rules and Go replay helpers; the current header has newer functions, so coverage will follow its declarations rather than the stale count.
The new agreement test failed against the base with undefined wrapper functions, as expected. Implemented typed C trampolines and per-call error records; now compiling and checking every header wrapper in both precisions.
