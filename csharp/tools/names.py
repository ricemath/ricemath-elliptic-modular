"""Name helpers shared by the C# generators."""


def pas(s: str) -> str:
    """Return the PascalCase form of a snake_case name."""
    return "".join(p[:1].upper() + p[1:] for p in s.split("_"))
