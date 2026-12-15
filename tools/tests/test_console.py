from __future__ import annotations

import ctypes
import json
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
    with tempfile.TemporaryDirectory(dir=live.socket_dir(), prefix="con-") as directory:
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


def test_socket_complete_parses_json(sock_dir: Path) -> None:
    path = sock_dir / "vellum-console-7777.sock"
    seen: list[str] = []
    payload = json.dumps(
        {
            "replace": {"start": 0, "end": 3},
            "items": [{"text": "rewind", "detail": "Rewind to a checkpoint"}],
        }
    ).encode()
    thread = _serve_once(path, b"ok\n" + payload, seen)
    try:
        result = console.socket_complete(path, "rew", 3)
    finally:
        thread.join()
    assert seen == ['complete "rew" 3']
    assert result.replace_start == 0
    assert result.replace_end == 3
    assert result.items == [console.CompletionItem("rewind", "Rewind to a checkpoint")]


def test_history_and_terminal_editor(tmp_path: Path) -> None:
    hist_file = tmp_path / "console_history.txt"
    hist = console.ConsoleHistory()
    hist.push("status")
    hist.push(" secret")
    hist.push("rewind decision 1")
    hist.push("status")
    assert hist.entries == ["rewind decision 1", "status"]
    hist.save_file(hist_file)

    reloaded = console.ConsoleHistory()
    reloaded.load_file(hist_file)
    assert reloaded.entries == ["rewind decision 1", "status"]

    editor = console.TerminalEditor(history=reloaded)
    editor.insert("rew")
    assert editor.ghost_text() == "ind decision 1"
    editor.move_right()
    assert editor.buffer == "rewind decision 1"

    editor.cancel()
    assert editor.buffer == ""
    editor.start_or_cycle_reverse_search()
    editor.insert("stat")
    assert editor.submit() == "status"

    # Tab completion with LCP and cycling.
    def fake_completer(line: str, cursor: int) -> console.CompletionResult:
        return console.CompletionResult(
            0,
            cursor,
            [
                console.CompletionItem("save export", "export"),
                console.CompletionItem("saves", "list"),
            ],
        )

    editor.insert("sa")
    editor.tab(fake_completer)
    assert editor.buffer == "save"
    editor.tab(fake_completer)
    assert editor.buffer == "save export"
    editor.tab(fake_completer)
    assert editor.buffer == "saves"
    editor.tab(fake_completer, backward=True)
    assert editor.buffer == "save export"
