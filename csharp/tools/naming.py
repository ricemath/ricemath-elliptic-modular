"""Name helpers shared by gen_native.py and gen_readme.py."""


def pas(s: str) -> str:
    """Return the PascalCase form of a snake_case name."""
    return "".join(p[:1].upper() + p[1:] for p in s.split("_"))
