"""Recovery-mode smoke checks for desktop (`just smoke --recovery-reload`) and phones."""

from __future__ import annotations

import base64
import gzip
import json
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import Any

from .. import deps
from . import app, live, paths

HOST_NAME: str = "vellum_desktop.exe" if sys.platform == "win32" else "vellum_desktop"
LIBRARY_EXT: str = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
LIBRARY_NAME: str = (
    "vellum_client_cdylib" if sys.platform == "win32" else "libvellum_client_cdylib"
) + LIBRARY_EXT

RECOVERY_MARKER_JSON = '{"reason":"asked","detail":"smoke recovery","at":"2026-12-14T00:00:00Z","version":"smoke"}\n'


def recovery_console_open(parsed: list[dict[str, Any]]) -> bool:
    """Wait for readable text and check that the first frame opened the recovery console."""
    return any(
        event.get("reason") == "asked"
        and event.get("console_open")
        and event.get("has_banner")
        and event.get("has_suggestion")
        for line in parsed
        if (event := line.get("recovery"))
    )


def finish_recovery_smoke(label: str, log: str | None, png: Path) -> int:
    """Saves the recovery frame log beside `png` and prints the pass/fail line."""
    if log is None:
        print(f"{label}: FAILED")
        return 1
    png.with_suffix(".jsonl").write_text(log, encoding="utf-8")
    print(f"{label}: screen {png}")
    print(f"{label}: passed")
    return 0


# Selecting the hack crate, whose dependencies carry the whole client's features, gives both
# builds the units of the client's shared build (`SHARED_BUILD` in ignite/client_build.py), so
# they compile only what `test-hooks` changes and link. The game library comes from
# `vellum_client_cdylib`, whose manifest says why it is a package of its own.
UNIFY: list[str] = ["-p", "client_workspace_hack"]
HOST_BUILD: list[str] = [
    *["cargo", "build", "--profile", "test", "-p", "vellum_desktop", *UNIFY],
    *["--features", "vellum_desktop/test-hooks"],
]
LIBRARY_BUILD: list[str] = [
    *["cargo", "build", "--profile", "test", "-p", "vellum_client_cdylib", *UNIFY],
    *["--message-format", "json-render-diagnostics"],
]


def build_recovery_smoke() -> Path:
    """Build the desktop host and game library for the recovery smokes."""
    subprocess.run(HOST_BUILD, cwd=paths.WORKSPACE, check=True)
    built = subprocess.run(
        LIBRARY_BUILD,
        cwd=paths.WORKSPACE,
        stdout=subprocess.PIPE,
        text=True,
        check=True,
    )
    for line in built.stdout.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if message.get("reason") == "compiler-artifact":
            for filename in message.get("filenames", ()):
                library = Path(filename)
                if library.name == LIBRARY_NAME and library.is_file():
                    return library
    raise FileNotFoundError(f"cargo built no {LIBRARY_NAME} game library")


def smoke_recovery_reload(
    *,
    no_build: bool = False,
    frame_hang: bool = False,
    console: bool = False,
    library: Path | None = None,
) -> int:
    """Exercise the desktop panic reload or watchdog relaunch with a real offscreen frame."""
    label = "smoke --frame-hang" if frame_hang else "smoke --recovery-reload"
    if console:
        label = "smoke --console-recovery"
    target_dir = paths.WORKSPACE / "target" / "debug"
    host = target_dir / HOST_NAME
    if library is None:
        if no_build:
            library = target_dir / LIBRARY_NAME
        else:
            try:
                library = build_recovery_smoke()
            except subprocess.CalledProcessError as error:
                print(f"{label}: FAILED: {error}", file=sys.stderr)
                return deps.CANNOT_RUN
            except FileNotFoundError as error:
                print(f"{label}: FAILED: {error}", file=sys.stderr)
                return 1
    for binary in (host, library):
        if not binary.is_file():
            print(f"{label}: FAILED: missing {binary}")
            return 1
    env = {k: v for k, v in os.environ.items() if k != "VELLUM_PROFILE"}
    env["VELLUM_NO_DIALOG"] = "1"
    with tempfile.TemporaryDirectory(prefix="vellum-smoke-recovery-") as tmp:
        data_dir = Path(tmp)
        if console:
            return console_recovery(label, host, library, data_dir, env)
        fault = ["--hang-frame"] if frame_hang else ["--panic-after-frames", "2"]
        # The monitor and replacement inherit the output pipes. communicate() reads through
        # EOF, so the first process can exit before the new host reports its first frame.
        proc = subprocess.run(
            [
                str(host),
                "--library",
                str(library),
                "--data-dir",
                str(data_dir),
                "--offscreen",
                "--for",
                "2000",
                *fault,
            ],
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=120,
            env=env,
        )
        out = proc.stdout + "\n" + proc.stderr
        if proc.returncode != (1 if frame_hang else 0):
            print(f"{label}: FAILED: exit {proc.returncode}\n{out}")
            return 1
        if not frame_hang and "test-hook: reloaded-recovery" not in out:
            print(f"{label}: FAILED: host did not reload into recovery\n{out}")
            return 1
        if "test-hook: console-open-on-first-frame true" not in out:
            print(f"{label}: FAILED: console was not open on first frame\n{out}")
            return 1
        marker_path = data_dir / "recovery.json"
        if not marker_path.is_file():
            print(f"{label}: FAILED: missing {marker_path}\n{out}")
            return 1
        marker = json.loads(marker_path.read_text(encoding="utf-8"))
        reason = "frame-hang" if frame_hang else "client-failed"
        if marker.get("reason") != reason:
            print(f"{label}: FAILED: unexpected marker {marker}\n{out}")
            return 1
        if frame_hang and not re.search(
            r"exports\.rs:[1-9]\d*$", marker.get("detail", "")
        ):
            print(f"{label}: FAILED: missing frame call site {marker}\n{out}")
            return 1
    print(f"{label}: passed")
    return 0


def console_request(pid: int, line: str) -> str:
    path = live.socket_dir() / f"vellum-console-{pid}.sock"
    ok, body = live.request(path, line, limit=app.SMOKE_LIMIT_S)
    if not ok:
        raise app.SmokeError(f"{line} failed: {body}")
    return body


def recovery_frame(data: Path, seen: set[Path]) -> int:
    """Read the new client's first presentation once the banner text is ready."""
    deadline = time.monotonic() + app.SMOKE_LIMIT_S
    while time.monotonic() < deadline:
        for path in set(data.glob("*-*.jsonl")) - seen:
            lines = list(app.log_lines(path))
            if recovery_console_open(lines):
                seen.add(path)
                return int(lines[0]["run"]["pid"])
        time.sleep(0.05)
    raise app.SmokeError("the new client never showed the recovery banner")


def console_recovery(
    label: str, host: Path, library: Path, data: Path, env: dict[str, str]
) -> int:
    # freeze_install writes its unfinished game last. Prove that it normally resumes
    # before testing that both commands leave it suspended.
    folders = paths.WORKSPACE / "crates/vellum_client/tests/folders"
    with gzip.open(max(folders.glob("*.json.gz"))) as archive:
        files = json.load(archive)
    save = max(name for name in files if name.startswith("replays/"))
    (data / "replays").mkdir()
    (data / save).write_bytes(base64.b64decode(files[save]))
    command = [
        str(host),
        "--library",
        str(library),
        "--data-dir",
        str(data),
        "--offscreen",
        "--for",
        str(app.SMOKE_LIMIT_S * 1000),
    ]
    with (
        (data / "host.log").open("w+", encoding="utf-8") as output,
        subprocess.Popen(
            command,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=output,
            env=env,
        ) as process,
    ):
        pid = process.pid
        try:
            deadline = time.monotonic() + app.SMOKE_LIMIT_S
            while process.poll() is None and time.monotonic() < deadline:
                if list(data.glob(f"*-{pid}.jsonl")) and "game: #" in console_request(
                    pid, "run status"
                ):
                    break
                time.sleep(0.05)
            else:
                raise app.SmokeError("the desktop app did not resume the saved game")
            seen = set(data.glob("*-*.jsonl"))
            for action in ("reload", "restart"):
                status = console_request(pid, "run status")
                if "game: #" not in status:
                    raise app.SmokeError(
                        f"expected a live game before {action}: {status}"
                    )
                console_request(pid, f"run {action}")
                previous = pid
                pid = recovery_frame(data, seen)
                if (pid == previous) != (action == "reload"):
                    raise app.SmokeError(f"{action} changed PID {previous} to {pid}")
                lines = console_request(pid, "run status").splitlines()
                if not {"game: none", "recovery: asked", "screen: start"}.issubset(
                    lines
                ):
                    raise app.SmokeError(f"unexpected status after {action}: {lines}")
                marker = json.loads(
                    (data / "recovery.json").read_text(encoding="utf-8")
                )
                if marker["reason"] != "asked" or marker["detail"] != action:
                    raise app.SmokeError(f"unexpected marker after {action}: {marker}")
                if action == "reload":
                    console_request(pid, "run resume")
            console_request(pid, "quit")
            # The replacement inherits stdout. Wait for EOF so it can finish closing
            # the installation before the temporary folder goes away.
            process.communicate(timeout=app.SMOKE_LIMIT_S)
            if process.returncode != 0:
                raise app.SmokeError("the original process failed")
        except (app.SmokeError, OSError, subprocess.TimeoutExpired) as error:
            if process.poll() is None:
                process.kill()
            if pid != process.pid:
                try:
                    console_request(pid, "quit")
                except (OSError, app.SmokeError):
                    pass
            output.seek(0)
            print(f"{label}: FAILED: {error}\n{output.read()}")
            return 1
    print(f"{label}: passed")
    return 0
