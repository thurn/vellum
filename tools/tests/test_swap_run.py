import signal
import subprocess
import sys
from pathlib import Path

import pytest

from vellum_tools.client import swap_run


def test_run_host_reports_deadline_partial_output_and_stacks(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    monkeypatch.setattr(swap_run, "host_stacks", lambda pid, target: "STACKS")

    with pytest.raises(swap_run.SwapCheckError) as error:
        swap_run.run_host(
            Path(sys.executable),
            tmp_path,
            [
                "-c",
                "import time; print('host started', flush=True); time.sleep(60)",
            ],
            timeout_s=2,
        )

    assert str(error.value).startswith("host timed out after 2s:\nhost started")
    assert str(error.value).endswith("host stacks at the deadline:\nSTACKS")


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
