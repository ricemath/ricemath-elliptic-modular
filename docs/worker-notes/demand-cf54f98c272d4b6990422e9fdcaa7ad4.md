Continue the retained XLL documentation implementation and resolve the product-file review finding.
Read the repository plan and provenance before inspecting the named files.
Preserve the harness acceptance checks and limit changes to authorized documentation and XLL tests.
Run focused XLL validation and tools/gate.sh; record evidence and any environment limits.
The retained docs.c already checks 52 ids and four exported-UDF example lines, but the guide and README bullet are absent; add those product documents and first demonstrate the missing-guide failure.
The first gate stopped at the retained harness.c NOLINT missing from the baseline. Applied the packet-authorized single baseline entry, added only the README bullet, and started the focused cross build before adding the guide.
- 2026-12-05T03:42:56Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-cf54f98c272d4b6990422e9fdcaa7ad4.md, tools/lint/baseline.txt.
Wrote the guide with every registered UDF, complex-range layouts, unsigned owner install steps, error mapping, declaration licence and exact gate tooling. The initial command extraction hit output truncation; using the system sed preserves the gate commands for focused execution.
Focused compilation exposed the retained %zu diagnostic rejected by MinGW; changed it to %llu with an explicit unsigned long long cast. Lint baseline validation now passes with exactly one authorized harness entry; rebuilding and checking failure diagnostics next.
XLL clang-tidy passed; cppcheck requested a const documentation-output parameter, now fixed. Wine cannot create its server socket under the sandbox's read-only /run/user/1000/wine; testing a writable runtime mapping without changing the gate or services.
Wine runtime overrides did not relocate its socket directory and namespace mapping is unavailable in the sandbox. Populated the example from native C library calls using the same arguments and 12-digit format; actual Windows export replay remains an environment-limited check. Fixed C11 const-array qualification with an array of const string pointers.
