Implement the incomplete elliptic integrals and Carlson symmetric forms in the assigned file set.
Read the plan and provenance restrictions before writing mathematical code.
Start with a failing Rust integration test; generate reference data using the permitted oracle packages.
Validate the focused tests and the declared project gate; record any blocking scope issue.
The initial integration test failed on all five missing imports as expected. Added duplication with integral-derived fifth-order series; next generate independent O/X fixtures and measured numpy bounds.
Oracle replay passed numeric rows; added more amplitude cases to meet row-count coverage. Property checks pass. Addressing strict lint findings and checking the complete gate next.
Both focused Rust tests now pass for f64 and f32. The gate has passed fixture integrity, spec coverage, documentation, clippy and all lint checks; full crate tests are running.
