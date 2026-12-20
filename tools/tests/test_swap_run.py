import shlex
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
    args = [
        "-c",
        "import time; print('host started', flush=True); time.sleep(60)",
    ]

    with pytest.raises(swap_run.SwapCheckError) as error:
        swap_run.run_host(
            Path(sys.executable),
            tmp_path,
            args,
            timeout_s=2,
            label="offscreen swap",
        )

    message = str(error.value)
    expected_command = shlex.join([sys.executable, *args])
    assert message.startswith(
        f"host (offscreen swap) timed out after 2s:\n"
        f"command: {expected_command}\n"
        f"host started"
    )
    assert message.endswith("host stacks at the deadline:\nSTACKS")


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
