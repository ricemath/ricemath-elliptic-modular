"""Check the assistant catalog through the installed package resource API."""

import json
from importlib.resources import files
from pathlib import Path


def test_assistant_resource() -> None:
    """Given an installed wheel, its catalog equals the documented function catalog."""
    resource = files("pyrmathellipticmodular").joinpath("assistant.json").read_bytes()
    source = Path(__file__).resolve().parents[1] / "docs/assistant/functions.json"
    assert resource == source.read_bytes()
    data = json.loads(resource)
    assert data["library"] == "pyrmathellipticmodular"


if __name__ == "__main__":
    test_assistant_resource()
    print("assistant resource: good")
