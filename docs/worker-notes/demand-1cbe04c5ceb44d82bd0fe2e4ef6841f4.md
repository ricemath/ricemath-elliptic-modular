Resolve the MANIFEST merge conflict while preserving both branches' fixture and generator changes.
Read PLAN.md and provenance restrictions before inspecting the affected files.
Use the merged files' hashes to select correct manifest entries; do not alter fixture data.
Run the fixture integrity check and full repository gate; leave git writes to the launcher.
Reproduced the fixture-check parse failure; resolved the generator entry to the merged source SHA-256, preserving all fixture entries. Focused check passes for all seven files; running the full gate next.
