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


def smoke_recovery_reload(
    *, no_build: bool = False, frame_hang: bool = False, console: bool = False
) -> int:
    """Exercise the desktop panic reload or watchdog relaunch with a real offscreen frame."""
    label = "smoke --frame-hang" if frame_hang else "smoke --recovery-reload"
    if console:
        label = "smoke --console-recovery"
    ext = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    exe_ext = ".exe" if sys.platform == "win32" else ""
    target_dir = paths.WORKSPACE / "target" / "debug"
    lib_prefix = "" if sys.platform == "win32" else "lib"
    library: Path | None = target_dir / f"{lib_prefix}vellum_client{ext}"
    if not no_build:
        lib_cmd = [
            "cargo",
            "rustc",
            "-p",
            "vellum_client",
            "--features",
            "tools",
            "--lib",
            "--crate-type",
            "cdylib",
            "--message-format",
            "json-render-diagnostics",
        ]
        lib_proc = subprocess.run(
            lib_cmd,
            cwd=paths.WORKSPACE,
            capture_output=True,
            text=True,
        )
        if lib_proc.returncode != 0:
            sys.stderr.write(lib_proc.stderr)
            return deps.CANNOT_RUN
        library = None
        for line in lib_proc.stdout.splitlines():
            try:
                msg = json.loads(line)
            except json.JSONDecodeError:
                continue
            if msg.get("reason") == "compiler-artifact":
                for filename in msg.get("filenames", ()):
                    if (
                        filename.endswith(ext)
                        and "vellum_client" in Path(filename).name
                    ):
                        library = Path(filename)
        built = subprocess.run(
            [
                "cargo",
                "build",
                "--profile",
                "test",
                "-p",
                "vellum_desktop",
                "--features",
                "test-hooks",
            ],
            cwd=paths.WORKSPACE,
        ).returncode
        if built != 0:
            return deps.CANNOT_RUN
    host = target_dir / f"vellum_desktop{exe_ext}"
    if library is None or not library.is_file() or not host.is_file():
        print(f"{label}: FAILED: missing {host} or {library}")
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
