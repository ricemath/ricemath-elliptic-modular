"""The compiled module declares gil_used = false: the import must not turn the lock on."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).with_name("gil_probe.py")


def compatible(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the pair is allowed for this kind of Python."""
    if free_threaded:
        return pair == (False, False)
    return pair[0] == pair[1]


def test_probe_in_fresh_process() -> None:
    """Given a fresh process, when the package is imported, then the lock state is allowed."""
    done = subprocess.run(  # noqa: S603
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True
    )
    before, after = json.loads(done.stdout)
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compatible((before, after), free_threaded=free)


def test_compare_rejects_wrong_pairs() -> None:
    """Given a wrong pair, when compared, then it is refused."""
    assert not compatible((False, True), free_threaded=False)
    assert not compatible((False, True), free_threaded=True)
    assert not compatible((True, True), free_threaded=True)
    assert compatible((True, True), free_threaded=False)
    assert compatible((False, False), free_threaded=True)
