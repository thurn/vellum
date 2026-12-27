"""Dashboard installs can resume after the user unlocks the device."""

import subprocess
from collections.abc import Iterator
from pathlib import Path

import pytest

from vellum_tools import cli, paths
from vellum_tools.client import phone


@pytest.mark.parametrize("family", ["iphone", "ipad"])
def test_retry_resumes_at_the_failed_device_step(
    family: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path)
    monkeypatch.setattr(phone.mobile, "paired_device", lambda family: "original")
    monkeypatch.setattr(phone, "device_stamp", lambda: None)
    bundle: Path = tmp_path / "Vellum.app"
    commands: list[str] = []
    outcomes: Iterator[int] = iter([1, 0, 1, 0])

    def build(*args: object, **kwargs: object) -> Path:
        commands.append("build")
        bundle.mkdir()
        return bundle

    def device(*args: str) -> subprocess.CompletedProcess[str]:
        if args[1] == "install":
            assert args[-1] == str(bundle)
        commands.append(args[2] if args[1] == "process" else args[1])
        return subprocess.CompletedProcess[str](args, next(outcomes), "", "locked")

    monkeypatch.setattr(phone, "ios_app", build)
    monkeypatch.setattr(phone, "devicectl", device)
    command = ["ios-device", "--user-asked", "--live", f"--{family}"]
    retry = [*command, "--retry"]
    monkeypatch.setenv("IGNITE_ACTION", family)
    assert cli.main(command) == 1
    monkeypatch.setenv("IGNITE_ACTION", f"retry-{family}")
    with monkeypatch.context() as other:
        other.setattr(phone.mobile, "paired_device", lambda family: "replacement")
        assert cli.main(retry) == 1
    bundle.rmdir()
    assert cli.main(retry) == 1
    bundle.mkdir()
    assert cli.main(retry) == 1
    bundle.rmdir()
    assert cli.main(retry) == 0
    assert cli.main(retry) == 1
    assert commands == ["build", "install", "install", "launch", "launch"]
