"""Runs the intake and join Workers' Node tests (`tools/worker/*/test`).

The Worker is plain JavaScript with no packages, so Node 18 or later is all it needs.
The test skips, saying why, only on a machine without `node`.
"""

import shutil
import subprocess
from pathlib import Path

import pytest

ROOT: Path = Path(__file__).resolve().parents[2]
TEST_FILES: dict[str, Path] = {
    name: ROOT / "tools" / "worker" / name / "test" / "worker.test.mjs"
    for name in ("intake", "join")
}


@pytest.mark.parametrize("name", ["intake", "join"])
def test_worker_node_tests_pass(name: str) -> None:
    node = shutil.which("node")
    if not node:
        pytest.skip("node is not installed, so the Workers' tests cannot run")
    result = subprocess.run(
        [node, "--test", str(TEST_FILES[name])],
        cwd=ROOT,
        capture_output=True,
        text=True,
        timeout=120,
        check=False,
    )
    assert result.returncode == 0, result.stdout + result.stderr
