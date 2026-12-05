"""Replay every native fixture result through the public Python package."""


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when replayed through Python, then bits and errors agree."""
    assert replay_rows() == []
