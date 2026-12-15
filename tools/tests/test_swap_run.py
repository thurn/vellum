import signal
import subprocess
import sys
from pathlib import Path

import pytest

from vellum_tools.client import swap_run


def test_run_host_reports_deadline_and_partial_output(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    def expire(command: list[str], *, timeout: int, **kwargs: object) -> None:
        assert kwargs["stderr"] == subprocess.STDOUT
        raise subprocess.TimeoutExpired(
            command, timeout, output=b"host started\npartial"
        )

    monkeypatch.setattr(subprocess, "run", expire)

    with pytest.raises(swap_run.SwapCheckError) as error:
        swap_run.run_host(Path(sys.executable), tmp_path, [], timeout_s=12)

    assert str(error.value) == "host timed out after 12s:\nhost started\npartial"


def test_run_host_preserves_sigkill_and_output(tmp_path: Path) -> None:
    if sys.platform == "win32":
        pytest.skip("SIGKILL is a Unix signal")

    result = swap_run.run_host(
        Path(sys.executable),
        tmp_path,
        [
            "-c",
            "import os, signal; print('host started', flush=True); "
            "os.kill(os.getpid(), signal.SIGKILL)",
        ],
    )

    assert result.returncode == -signal.SIGKILL
    assert result.output == "host started"
