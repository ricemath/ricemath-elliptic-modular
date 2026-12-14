Will inspect the plan, provenance, and existing Ada test harness first.
Will write failing tests for fixture parsing and replay, then implement within the Ada row limits.
Will check the available libm source licence before adding provenance or reading implementation source.
Will run focused Ada checks and the project gate and record remaining limitations.
Progress: inspected the Ada harness and Rust/Go reader contracts; checking offline source availability before any port.
The existing Ada AUnit suite builds and passes. The exact libm 0.2.16 source is absent from both offline Cargo source and archive caches.
Correction: a direct directory check found the pinned libm source and archive; the earlier file-index search missed them. No outside input is needed for source availability.
Wrote failing fixture tests first; added the reader implementation with physical line errors and exception-safe file closure.
Reader count and malformed-row tests pass for both types. Added failing replay tests, then implemented optional/list numbers and the Rust real-value O/X bounds.
Added the reusable real/complex replay loop, error-kind/name checks, and callback rejection tests; checking both float instances again.
The project gate passed Rust/C checks, then failed because staticcheck tried to write a read-only cache. Will rerun with cache paths under target/.
Reader/replay checks pass in both instances; added empty-header, missing-column, and invalid-number rejection coverage. The provenance update remains outside the Ada-only scope.
Checked libm MIT licence and added the task-authorized provenance entry before reading wrapper source. Most operations delegate to generic kernels; inspecting those before estimating the remaining port scope.
Started the float package with round and scalbn ports after failing tests; retained the libm MIT notice. Remaining transcendental kernels do not fit the unused portion of the row line limit.
Both AUnit instances pass with byte-for-byte checks for round/scalbn, signed zero, and least subnormal outputs. Preparing the owner scope question for the remaining libm ports under the 800-line cap.
The gate retry passed Go lint/race tests but failed in its isolated Go-module tar pipeline (invalid archive). No gate file was changed.
Correction: the gate does contain Ada build/test steps; my first pattern search used an incorrect alternation. The failing archive step occurs before Ada.
Stopping at a tested boundary: fixture/replay support and round/scalbn are implemented; remaining libm ports need an owner decision on continuation rows versus the 800-line cap. Gate retry stopped at the existing invalid git archive/tar stream before Ada; focused Ada suite passes in 0.17 s.
Final verification: applied gnatformat to new/changed Ada units, rebuilt with warnings as errors, and reran both AUnit instances successfully.
