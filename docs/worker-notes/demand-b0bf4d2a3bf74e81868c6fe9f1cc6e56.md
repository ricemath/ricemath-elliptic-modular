Continue the existing Ada crate implementation and preserve its acceptance criteria.
Read the repository plan and rules before changes.
Reproduce and fix the retained gnatformat failures, then run tools/gate.sh.
Keep generated build output outside ada/ and record validation evidence.
Reproduced both retained gnatformat failures and applied the formatter to the Ada spec and body; now checking the strict build and AUnit harness.
