from __future__ import annotations

import ctypes
import io
import os
import select
import socket
import subprocess
import tempfile
import threading
from collections.abc import Iterator
from pathlib import Path
from unittest.mock import MagicMock

import pytest

from vellum_tools import cli, console, paths, system
from vellum_tools.client import live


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


def test_console_save_validation(capsys: pytest.CaptureFixture[str]) -> None:
    assert console.run(cli.argparse.Namespace(save="a.json", pid=None, command=[])) == 2
    assert "missing command" in capsys.readouterr().err
    assert (
        console.run(cli.argparse.Namespace(save="a.json", pid=123, command=["status"]))
        == 2
    )
    assert "--pid and --save" in capsys.readouterr().err


@pytest.fixture
def sock_dir() -> Iterator[Path]:
    with tempfile.TemporaryDirectory(
        dir=None if system.WINDOWS else live.socket_dir(), prefix="con-"
    ) as directory:
        yield Path(directory)


def _serve_once(path: Path, answer: bytes, seen: list[str]) -> threading.Thread:
    family: int = live.WINDOWS_AF_UNIX if system.WINDOWS else socket.AF_UNIX
    listener: socket.socket = socket.socket(family, socket.SOCK_STREAM)
    listener.settimeout(live.LIMIT_S)
    if system.WINDOWS:
        error = live.windows_address(listener, "bind", path)
        assert error == 0, error
    else:
        listener.bind(str(path))
    listener.listen(1)

    def run() -> None:
        with listener:
            if system.WINDOWS:
                ready, _, _ = select.select([listener], [], [], live.LIMIT_S)
                assert ready
                accept = ctypes.windll.ws2_32.accept  # pyre-ignore[16]: Windows only
                accept.restype = ctypes.c_size_t
                handle = accept(ctypes.c_size_t(listener.fileno()), None, None)
                connection = socket.socket(family, socket.SOCK_STREAM, fileno=handle)
            else:
                connection, _ = listener.accept()
            with connection, connection.makefile() as incoming:
                connection.settimeout(live.LIMIT_S)
                seen.append(incoming.readline().strip())
                connection.sendall(answer)

    thread = threading.Thread(target=run)
    thread.start()
    return thread


def test_console_live_one_shot_and_pid(
    sock_dir: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    pid = os.getpid()
    path = sock_dir / f"vellum-console-{pid}.sock"
    seen: list[str] = []
    thread = _serve_once(path, b"ok\nscreen: game\n", seen)
    monkeypatch.setattr(live, "socket_dir", lambda: sock_dir)
    monkeypatch.setattr(cli.sys.stdout, "isatty", lambda: False)
    try:
        code = cli.main(["console", "--pid", str(pid), "status"])
    finally:
        thread.join()
    assert code == 0
    assert seen == ["run status"]
    assert "screen: game" in capsys.readouterr().out


def test_just_client_live_calls_console(
    sock_dir: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    pid = os.getpid()
    path = sock_dir / f"vellum-console-{pid}.sock"
    seen: list[str] = []
    thread = _serve_once(path, b"ok\nt=0ms\ngame\n", seen)
    monkeypatch.setattr(live, "socket_dir", lambda: sock_dir)
    try:
        code = cli.main(["client", "live", "tree", "--app", str(pid)])
    finally:
        thread.join()
    assert code == 0
    assert seen == ["tree"]
    assert "t=0ms" in capsys.readouterr().out


def test_streamed_commands_use_plain_text_and_report_failure(
    sock_dir: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    pid = os.getpid()
    path = sock_dir / f"vellum-console-{pid}.sock"
    seen: list[str] = []
    thread = _serve_once(path, b"error\nbad command", seen)
    monkeypatch.setattr(live, "socket_dir", lambda: sock_dir)
    monkeypatch.setattr(cli.sys, "stdin", io.StringIO("invalid\n"))
    try:
        assert cli.main(["console"]) == 1
    finally:
        thread.join()
    assert seen == ["run invalid"]
    assert capsys.readouterr().err == "bad command\n"
