"""Running the desktop host for the swap check (`native-swap`) and reading what its `test-hooks`
build prints."""

from __future__ import annotations

import json
import os
import re
import shlex
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any

BUNDLE_ID = "com.playvellum"

PROCESS_TIMEOUT_S = 60

SWAP_MS_RE: re.Pattern[str] = re.compile(
    r"swap: \S+ drew its first frame (\d+) ms after the request"
)


class SwapCheckError(RuntimeError):
    """Why a swap check case failed."""


@dataclass(frozen=True)
class Target:
    """The operating system whose binaries a swap check runs. `os` is `sys.platform`'s name for
    it (`darwin`, `win32` or `linux`). `wine` is set when the `win32` binaries run under Wine on
    another system, with `env` the environment Wine runs them in."""

    os: str
    wine: Path | None = None
    env: dict[str, str] | None = None

    @property
    def library_filename(self) -> str:
        return {"darwin": "libvellum_game.dylib", "win32": "vellum_game.dll"}.get(
            self.os, "libvellum_game.so"
        )

    @property
    def platform_name(self) -> str:
        return {"darwin": "macos-arm64", "win32": "windows-x64"}.get(
            self.os, "linux-x64"
        )

    def stub_filename(self, name: str) -> str:
        return {
            "darwin": f"libstub_{name}.dylib",
            "win32": f"stub_{name}.dll",
        }.get(self.os, f"libstub_{name}.so")

    def data_dir_for_home(self, home: Path) -> Path:
        """Matches `vellum_update::installed_base()` for a temporary `HOME` or `APPDATA`."""
        if self.os == "win32":
            return home / BUNDLE_ID
        if self.os == "darwin":
            return home / "Library" / "Application Support" / BUNDLE_ID
        return home / ".local" / "share" / BUNDLE_ID

    def windows_path(self, unix: Path) -> str:
        """`unix` as the Windows process under Wine names it."""
        assert self.wine is not None
        return subprocess.check_output(
            [str(self.wine), "winepath", "-w", str(unix)], env=self.env, text=True
        ).strip()

    def command(self, host: Path, home: Path, args: list[str]) -> list[str]:
        """The command line that runs `host` with `args`. Under Wine the value of `--public-key`
        is translated to a Windows path, and `--data-dir` names the data folder under `home`,
        because Wine gives a process its own `APPDATA` whatever the environment says."""
        if self.wine is None:
            return [str(host), *args]
        translated = [
            self.windows_path(Path(arg)) if before == "--public-key" else arg
            for before, arg in zip(["", *args], args)
        ]
        data = self.windows_path(self.data_dir_for_home(home))
        return [str(self.wine), str(host), "--data-dir", data, *translated]


NATIVE = Target(os=sys.platform if sys.platform in ("darwin", "win32") else "linux")


@dataclass(frozen=True)
class RunResult:
    returncode: int
    output: str
    build_info: dict[str, Any] | None
    handoff: dict[str, Any] | None
    handoff_before: dict[str, Any] | None
    settings_before: bytes | None
    closed_threads: list[int]
    swap_ms: int | None
    # Each closed library's threads at the end of the run. Its audio thread plays on after the
    # close until the next library's music starts.
    closed_threads_later: tuple[int, ...] = ()
    # Every request-to-first-frame time, in order, one for each swap the run made.
    swap_mss: tuple[int, ...] = ()
    # The `test-hook: resident` lines: (resident bytes, swaps completed, commit running).
    residents: tuple[tuple[int, int, str], ...] = ()


def host_stacks(pid: int, target: Target) -> str:
    """The stack of every thread of the hung host `pid`, from the platform's sampler, or why none
    could be taken. Under Wine `pid` is Wine's loader, so no stacks are taken."""
    if target.wine is not None:
        return "not taken: the host runs under Wine"
    tools = {
        "darwin": [["sample", str(pid), "2", "-file", "/dev/stdout"]],
        "linux": [
            ["eu-stack", "-p", str(pid)],
            ["gdb", "-p", str(pid), "-batch", "-ex", "thread apply all bt"],
        ],
    }.get(target.os, [])
    if not tools:
        return f"not taken: no sampler for {target.os}"
    notes = []
    for command in tools:
        try:
            done = subprocess.run(
                command,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT,
                encoding="utf-8",
                errors="replace",
                timeout=30,
            )
        except (OSError, subprocess.TimeoutExpired) as error:
            notes.append(f"{command[0]}: {error}")
            continue
        if done.returncode == 0 and done.stdout.strip():
            return done.stdout
        notes.append(
            f"{command[0]} exited {done.returncode}: {done.stdout.strip()[:500]}"
        )
    return "not taken: " + "; ".join(notes)


def run_host(
    host: Path,
    home: Path,
    args: list[str],
    target: Target = NATIVE,
    timeout_s: int = PROCESS_TIMEOUT_S,
    *,
    label: str = "",
) -> RunResult:
    """Starts `vellum_desktop` with `home` as `HOME` (or `APPDATA` on Windows) and parses its
    `test-hooks` output lines. Raises `SwapCheckError` if the runner's deadline expires.
    """
    base = os.environ if target.env is None else target.env
    env = {k: v for k, v in base.items() if k != "VELLUM_PROFILE"}
    if target.os == "win32":
        env["APPDATA"] = str(home)
    else:
        env["HOME"] = str(home)
        if target.os == "linux":
            env.pop("XDG_DATA_HOME", None)
    env["VELLUM_NO_DIALOG"] = "1"

    command = target.command(host, home, args)
    process = subprocess.Popen(
        command,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        encoding="utf-8",
        errors="replace",
        env=env,
    )
    try:
        stdout, _ = process.communicate(timeout=timeout_s)
    except subprocess.TimeoutExpired as error:
        # Take the stacks while the host is still hung: once it is killed, nothing records which
        # call it was stuck in.
        stacks = host_stacks(process.pid, target)
        process.kill()
        rest, _ = process.communicate()
        partial = error.stdout or ""
        if isinstance(partial, bytes):
            partial = partial.decode("utf-8", errors="replace")
        name = f"host ({label})" if label else "host"
        raise SwapCheckError(
            f"{name} timed out after {timeout_s}s:\n"
            f"command: {shlex.join(command)}\n"
            f"{partial}{rest or ''}\n"
            f"host stacks at the deadline:\n{stacks}"
        ) from error

    output = (stdout or "").removesuffix("\n")

    build_info: dict[str, Any] | None = None
    handoff: dict[str, Any] | None = None
    handoff_before: dict[str, Any] | None = None
    settings_before: bytes | None = None
    closed_threads: list[int] = []
    closed_threads_later: list[int] = []
    swap_ms: int | None = None
    swap_mss: list[int] = []
    residents: list[tuple[int, int, str]] = []
    for line in output.split("\n"):
        if line.startswith("test-hook: build-info "):
            build_info = json.loads(line.removeprefix("test-hook: build-info "))
        elif line.startswith("test-hook: handoff "):
            handoff = json.loads(line.removeprefix("test-hook: handoff "))
        elif line.startswith("test-hook: handoff-before "):
            handoff_before = json.loads(line.removeprefix("test-hook: handoff-before "))
        elif line.startswith("test-hook: settings-before "):
            hexed = line.removeprefix("test-hook: settings-before ")
            settings_before = None if hexed == "none" else bytes.fromhex(hexed)
        elif line.startswith("test-hook: closed-threads-later "):
            closed_threads_later.append(
                int(line.removeprefix("test-hook: closed-threads-later "))
            )
        elif line.startswith("test-hook: closed-threads "):
            closed_threads.append(int(line.removeprefix("test-hook: closed-threads ")))
        elif line.startswith("test-hook: resident "):
            fields = line.removeprefix("test-hook: resident ").split()
            residents.append((int(fields[0]), int(fields[2]), fields[4]))
        elif match := SWAP_MS_RE.search(line):
            swap_ms = int(match.group(1))
            swap_mss.append(swap_ms)
    return RunResult(
        returncode=process.returncode,
        output=output,
        build_info=build_info,
        handoff=handoff,
        handoff_before=handoff_before,
        settings_before=settings_before,
        closed_threads=closed_threads,
        swap_ms=swap_ms,
        closed_threads_later=tuple(closed_threads_later),
        swap_mss=tuple(swap_mss),
        residents=tuple(residents),
    )


def check_cutover(result: RunResult, label: str) -> None:
    """Both workers wait for a real input and present. Timings are observations only."""
    events = [
        "test-hook: input and present during preparation",
        "swap: preparation ",
        "test-hook: handoff-before ",
        "swap: handoff ",
        "swap: first present ",
        "test-hook: first-state ",
        "test-hook: input and present during retirement",
    ]
    positions = [result.output.find(event) for event in events]
    if positions != sorted(positions) or any(
        result.output.count(event) != 1 for event in events
    ):
        raise SwapCheckError(
            f"{label} swap: unexpected order or missing present\n{result.output}"
        )
    first = json.loads(
        result.output.split("test-hook: first-state ", 1)[1].splitlines()[0]
    )
    if (
        result.handoff_before is None
        or not result.handoff_before.get("focus")
        or first.get("focus") != result.handoff_before.get("focus")
        or first.get("start") != result.handoff_before.get("start")
    ):
        raise SwapCheckError(f"{label} swap: Start focus changed\n{result.output}")
    timings = [
        line
        for line in result.output.splitlines()
        if line.startswith(
            ("swap: preparation ", "swap: handoff ", "swap: first present ")
        )
    ]
    print(f"{label} (16.7 ms handoff target) " + ", ".join(timings), flush=True)
