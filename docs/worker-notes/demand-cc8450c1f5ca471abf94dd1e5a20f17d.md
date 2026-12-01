Repair the theta derivative generator post-check findings within the assigned file set.
Read the plan and provenance rules before inspecting the implementation.
Reuse approved oracle helpers where suitable and correct numeric dtype annotations.
Run focused verification and the repository gate, recording results here.
Consolidated generator/test helpers to eight task functions; checking NumPy annotations and all reported Python lints before Rust replay.
Focused theta replay and all 12 existing theta tests passed; pyright/refurb/vulture clean, Ruff clean; full gate running. Oracle environment is absent, so generated data remains unchanged.
