"""Read the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys

GIL_STATE = "_is_gil_enabled"


def main() -> None:
    """Print the two values as JSON."""
    before = getattr(sys, GIL_STATE)()
    importlib.import_module("pyrmathellipticmodular")

    after = getattr(sys, GIL_STATE)()
    print(json.dumps([before, after]))


if __name__ == "__main__":
    main()
