Plan: fix vulture bloat findings in python/pyrmathellipticmodular/_errors.py (unused constants/param); check re-exports, run pyright verifytypes and pytest on touched files.
Wrote tools/vulture_whitelist.py: keeps public enum members and position attribute (removing changes public API).
