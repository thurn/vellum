"""Recovery-mode smoke checks for desktop (`just smoke --recovery-reload`) and phones."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

from .. import deps
from . import paths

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


def smoke_recovery_reload(*, no_build: bool = False) -> int:
    """Builds `vellum_desktop` (`test-hooks`) and `vellum_client` (`tools`), arms
    `panic_on_next_call` after frame 2 in offscreen mode, and verifies that the host reloads
    the library into recovery mode, writes `recovery.json` (`client-failed`), and opens the
    debug console on the first drawn frame.
    """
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
        print(f"smoke --recovery-reload: FAILED: missing {host} or {library}")
        return 1
    env = {k: v for k, v in os.environ.items() if k != "VELLUM_PROFILE"}
    env["VELLUM_NO_DIALOG"] = "1"
    with tempfile.TemporaryDirectory(prefix="vellum-smoke-recovery-") as tmp:
        data_dir = Path(tmp)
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
                "--panic-after-frames",
                "2",
            ],
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            timeout=120,
            env=env,
        )
        out = proc.stdout + "\n" + proc.stderr
        if proc.returncode != 0:
            print(f"smoke --recovery-reload: FAILED: exit {proc.returncode}\n{out}")
            return 1
        if "test-hook: reloaded-recovery" not in out:
            print(
                f"smoke --recovery-reload: FAILED: host did not reload into recovery\n{out}"
            )
            return 1
        if "test-hook: console-open-on-first-frame true" not in out:
            print(
                f"smoke --recovery-reload: FAILED: console was not open on first frame\n{out}"
            )
            return 1
        marker_path = data_dir / "recovery.json"
        if not marker_path.is_file():
            print(f"smoke --recovery-reload: FAILED: missing {marker_path}\n{out}")
            return 1
        marker = json.loads(marker_path.read_text(encoding="utf-8"))
        if marker.get("reason") != "client-failed":
            print(f"smoke --recovery-reload: FAILED: unexpected marker {marker}\n{out}")
            return 1
    print("smoke --recovery-reload: passed")
    return 0
