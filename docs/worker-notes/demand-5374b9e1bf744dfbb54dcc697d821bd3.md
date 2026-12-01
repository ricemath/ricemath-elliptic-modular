Task: split fail-fast lint checks in tools/gate.sh and repair reported baseline drift.
Reason: joined shell lists can mask a check failure under set -e.
I will preserve lint rules and behavior, then prove injected noqa fails and clean gate passes.
