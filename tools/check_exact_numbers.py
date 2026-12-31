# Exact numbers: integer fractions, one rounding; cited: source for measured values,
# exact-ok: reason for limits; cited-begin/end and exact-ok-begin/end for tables.
"""Reject unmarked, non-dyadic Rust decimal literals in the declared scope."""

from __future__ import annotations


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for the production Rust code in text."""
    return []


def self_test() -> None:
    """Exercise a rejected decimal before implementing the scanner."""
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("fn f() {\n0.3333333333333333;\n}", "case.rs") != [expected]:
        message = "decimal rejection diagnostic differs"
        raise AssertionError(message)
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
