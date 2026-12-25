"""Four threads replay the fixture rows with the same bits as one thread; the GIL stays off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

from test_replay import read_results
from test_threads import outcome


def test_four_threads_equal_one_thread() -> None:
    """Given four workers, when replaying every row, then each result equals the serial one."""
    started = monotonic()
    rows, count = read_results()
    assert count > 0
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as executor:
        parallel = list(executor.map(outcome, rows))
    for row, expected, actual in zip(rows, serial, parallel, strict=True):
        assert actual == expected, f"{row.precision} {row.function} {row.case}: {actual}"
    assert monotonic() - started < 20, "four-thread replay must finish within 20 s"


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "check = getattr(sys, '_is_gil_enabled', None)\n"
                "before = None if check is None else check()\n"
                "import pyrmathellipticmodular\n"
                "after = None if check is None else check()\n"
                "print(before, after)\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    before, after = result.stdout.split()
    if before == "False":
        assert after == "False", "importing the package turned the GIL on"
