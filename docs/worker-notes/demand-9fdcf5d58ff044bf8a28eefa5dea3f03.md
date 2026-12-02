Implement the incomplete elliptic integrals and Carlson symmetric forms in the assigned file set.
Read the plan and provenance restrictions before writing mathematical code.
Start with a failing Rust integration test; generate reference data using the permitted oracle packages.
Validate the focused tests and the declared project gate; record any blocking scope issue.
The initial integration test failed on all five missing imports as expected. Added duplication with integral-derived fifth-order series; next generate independent O/X fixtures and measured numpy bounds.
Oracle replay passed numeric rows; added more amplitude cases to meet row-count coverage. Property checks pass. Addressing strict lint findings and checking the complete gate next.
Both focused Rust tests now pass for f64 and f32. The gate has passed fixture integrity, spec coverage, documentation, clippy and all lint checks; full crate tests are running.
Full standard and no_std test suites and doc tests passed, including the unchanged validation report. Added oracle cases at pi/2 and RC(0, negative) to strengthen endpoint and principal-value coverage.
The gate reached GATE GREEN including the microcontroller build. Review found a mixed-scale RC principal-value underflow; added a generated regression and replaced sqrt(x/d) by sqrt(x)/sqrt(d), with scaling only where subtraction risks overflow.
The new RC regression failed before the fix and passes route O after it. Scipy also underflows this f64 case; generator marks X unavailable when X disagrees with the 60-digit oracle, matching the existing coarse-X policy. Running final gate.
Complete: final tools/gate.sh ended GATE GREEN, including all Rust tests, clippy, docs, host no_std tests and microcontroller build. Only the six requested implementation files plus this required work note differ from the base.
