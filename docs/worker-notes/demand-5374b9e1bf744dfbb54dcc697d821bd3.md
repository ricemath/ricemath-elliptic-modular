Task: split fail-fast lint checks in tools/gate.sh and repair reported baseline drift.
Reason: joined shell lists can mask a check failure under set -e.
I will preserve lint rules and behavior, then prove injected noqa fails and clean gate passes.
The lint checker initially found two stale counts; added the actual counts, with no code changes.
Split lint standard v1 into separate commands; self-test passed. The gate rejected temporary `# noqa` with exit 1 at lint standard v1.
Removed probe and reran clean gate; it ended with GATE GREEN. Both gate outcomes are recorded here for the task record.
