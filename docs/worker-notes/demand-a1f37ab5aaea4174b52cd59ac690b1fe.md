Implement the assigned C99 smoke program and deterministic C API thread test.
Read the plan, provenance, generated header, wrappers and gate before editing.
Verify all exports, layouts, error details and output preservation; add only the requested gate step.
Run focused tests, the deliberate header-layout mutation and the full gate; record counts and timings here.
- 2026-12-02T10:09:38Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-a1f37ab5aaea4174b52cd59ac690b1fe.md.
Confirmed 61 exports and current detail signatures; wrote the C macro suite with layout checks before ABI calls so a bad generated layout fails safely.
