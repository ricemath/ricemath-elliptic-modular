Read the repository plan and provenance before changing the fixture generator.
Refactor only the named generator and lint baseline, preserving computation and output order.
Recompute only the generator hash in MANIFEST; compare generated output in temporary folders if oracle dependencies are available.
Run focused lint checks and the repository gate, then record the final result.
