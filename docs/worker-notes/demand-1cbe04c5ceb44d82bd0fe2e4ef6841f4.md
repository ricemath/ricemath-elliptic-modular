Resolve the MANIFEST merge conflict while preserving both branches' fixture and generator changes.
Read PLAN.md and provenance restrictions before inspecting the affected files.
Use the merged files' hashes to select correct manifest entries; do not alter fixture data.
Run the fixture integrity check and full repository gate; leave git writes to the launcher.
Reproduced the fixture-check parse failure; resolved the generator entry to the merged source SHA-256, preserving all fixture entries. Focused check passes for all seven files; running the full gate next.
Full gate exposed a missing static-method return annotation and five obsolete generator lint exemptions after merge refactoring. Added the annotation, removed only stale exemptions (no lint weakening), and updated the generator hash; rerunning the gate.
Finished: focused fixture integrity check passes, no MANIFEST conflict markers remain, and the full gate ends GATE GREEN, including default/no_std tests, lint checks, docs, and microcontroller build. Fixture values are unchanged; launcher owns the commit.
