import os
import shutil
import sys
from pathlib import Path

import pytest


@pytest.fixture
def bash_executable() -> str:
    """Run guest scripts under a local Bash, using the Bash that ships with Windows Git."""
    if sys.platform != "win32":
        return "bash"
    git = shutil.which("git")
    assert git is not None, "Git for Windows is required"
    bash = Path(git).parent.parent / "bin" / "bash.exe"
    assert bash.is_file(), f"Git for Windows Bash was not found at {bash}"
    return str(bash)


@pytest.fixture(autouse=True)
def own_cache(
    tmp_path_factory: pytest.TempPathFactory, monkeypatch: pytest.MonkeyPatch
) -> Path:
    """Every test gets a cache of its own, so that nothing a test caches reaches the machine's
    `$VELLUM_CACHE`, and the environment of the process that runs pytest, such as a low-priority
    setting, does not change what a test sees."""
    cache = tmp_path_factory.mktemp("cache")
    monkeypatch.setenv("VELLUM_CACHE", str(cache))
    monkeypatch.delenv("VELLUM_LOW_PRIORITY", raising=False)
    return cache


@pytest.fixture(autouse=True)
def no_real_tickets(monkeypatch: pytest.MonkeyPatch) -> None:
    """No test files, lists or comments on a real ticket: the client that the count gate and the
    checks run is one that does not exist. A test of the client sets its own."""
    monkeypatch.setenv("IGNITE_BIN", "no-ignite-in-tests")


@pytest.fixture(autouse=True)
def outside_the_cloud(
    tmp_path_factory: pytest.TempPathFactory, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Every test starts outside an Ignite cloud session, even when pytest runs in one. A cloud
    session is known by the file `session.json` in `$IGNITE_CLOUD_DIR` (default
    `/run/ignite-cloud`), so without this a command under test, such as `vl video measure`,
    would hand itself to a fleet machine whenever the gate runs in a cloud container. The two
    variables that `system.in_cloud` reads are removed too: with them set, the test that `oracle`
    refuses to run without its oracles downloaded them and compiled the engine first. A test of
    cloud behavior sets these itself."""
    monkeypatch.delenv("IGNITE_MACHINE", raising=False)
    monkeypatch.delenv("CLAUDE_CODE_REMOTE", raising=False)
    monkeypatch.setenv(
        "IGNITE_CLOUD_DIR", str(tmp_path_factory.mktemp("no-cloud-session"))
    )


@pytest.fixture
def isolated_git(
    monkeypatch: pytest.MonkeyPatch, tmp_path_factory: pytest.TempPathFactory
) -> None:
    """Git commands in a test see only what the test configures. A cloud landing runs pytest
    under a caller that may export `GIT_DIR`, `GIT_INDEX_FILE` or `GIT_WORK_TREE` (they would
    point every test repository at the caller's) and whose global or system config may sign
    commits or add hooks, so a test that makes its own repository would fail only there.
    """
    for name in list(os.environ):
        if name.startswith("GIT_") and name not in ("GIT_EDITOR", "GIT_EXEC_PATH"):
            monkeypatch.delenv(name)
    empty = tmp_path_factory.mktemp("git-config") / "config"
    empty.write_text("[commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n")
    monkeypatch.setenv("GIT_CONFIG_GLOBAL", str(empty))
    monkeypatch.setenv("GIT_CONFIG_SYSTEM", os.devnull)
    monkeypatch.setenv("GIT_CONFIG_NOSYSTEM", "1")
    monkeypatch.setenv("GIT_EDITOR", "true")
