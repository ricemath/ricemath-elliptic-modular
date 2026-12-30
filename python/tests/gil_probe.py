"""Read the state of the GIL before and after the import of the package, in a fresh process."""

import json
import sys


def main() -> None:
    """Print the two values as JSON."""
    before = sys._is_gil_enabled()  # noqa: SLF001
    import pyrmathellipticmodular  # noqa: F401, PLC0415

    after = sys._is_gil_enabled()  # noqa: SLF001
    print(json.dumps([before, after]))


if __name__ == "__main__":
    main()
