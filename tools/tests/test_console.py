from __future__ import annotations

import subprocess
from pathlib import Path
from unittest.mock import MagicMock

import pytest

from vellum_tools import cli, console, paths, system


def test_console_save_builds_and_runs_vellum_cli(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    save = tmp_path / "game.json"
    calls: list[list[str]] = []

    def fake_run(cmd: list[str], **_kwargs: object) -> MagicMock:
        calls.append(cmd)
        return MagicMock(returncode=0)

    monkeypatch.setattr(subprocess, "run", fake_run)
    code = cli.main(["console", "--save", str(save), "status"])
    assert code == 0
    assert calls[0] == paths.CLI_BUILD
    expected_bin = str(system.exe(paths.RUN_TARGET / "debug" / "vellum_cli"))
    assert calls[1] == [expected_bin, "console", "--save", str(save), "status"]


def test_console_save_passes_command_flags_through(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    save = tmp_path / "game.json"
    calls: list[list[str]] = []

    def fake_run(cmd: list[str], **_kwargs: object) -> MagicMock:
        calls.append(cmd)
        return MagicMock(returncode=0)

    monkeypatch.setattr(subprocess, "run", fake_run)
    code = cli.main(
        ["console", "--save", str(save), "rewind", "decision", "1", "--reroll"]
    )
    assert code == 0
    expected_bin = str(system.exe(paths.RUN_TARGET / "debug" / "vellum_cli"))
    assert calls[1] == [
        expected_bin,
        "console",
        "--save",
        str(save),
        "rewind",
        "decision",
        "1",
        "--reroll",
    ]


def test_console_requires_save_and_command(capsys: pytest.CaptureFixture[str]) -> None:
    assert console.run(cli.argparse.Namespace(save=None, command=["status"])) == 2
    assert "--save" in capsys.readouterr().err
    assert console.run(cli.argparse.Namespace(save="a.json", command=[])) == 2
    assert "missing command" in capsys.readouterr().err
