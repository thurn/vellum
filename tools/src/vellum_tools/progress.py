"""Progress lines for `ignite run`.

`ignite run --hang-limit` counts a command as stuck when the file that `IGNITE_PROGRESS_FILE`
names gains no line for 30 minutes, and shows the last line as the command's step in
`ignite status` and in the stuck message. A long command calls `say` whenever it starts a
new part of its work. Run by hand, with the variable unset, `say` does nothing.

A command whose work runs in a shell script, possibly in a virtual machine that cannot see
that file, starts it with [`run`], and the script prints a line starting with [`MARK`] on
stderr for each new part. Only real advances are marked: a message that repeats while nothing
moves must not be, or a wedged command would never be noticed.
"""

from __future__ import annotations

import os
import subprocess
import sys
import threading
import time
from pathlib import Path
from typing import IO

ENV = "IGNITE_PROGRESS_FILE"
MARK = "bench-progress: "
# Cargo's status lines, each of which it prints once, as a build advances.
CARGO_STEPS = ("Compiling ", "Finished ", "Running ")


def say(line: str) -> None:
    """Appends `line` to the progress file when `IGNITE_PROGRESS_FILE` is set."""
    target = os.environ.get(ENV)
    if target:
        with Path(target).open("a", encoding="utf-8") as out:
            out.write(f"{line}\n")


def step(line: str) -> str | None:
    """The progress that a line of a command's stderr reports, or `None` if it reports none."""
    if line.startswith(MARK):
        return line[len(MARK) :].strip()
    said = line.strip()
    return f"cargo: {said}" if said.startswith(CARGO_STEPS) else None


# Like Ignite's allowance for Cargo lock waits, a queue without an advance gets
# at most two hours of wait reports. The normal idle limit then applies.
QUEUE_REPORT_SECONDS = 2 * 60 * 60


class CountProgress:
    """What the check watchdog sees. It watches the log's size, not IGNITE_PROGRESS_FILE.
    Show bounded lock waits there, but never let Lima's connection probes keep a hung
    compiler alive. Report time in the queue separately from work under the lock.
    """

    def __init__(self) -> None:
        self.began: float = time.monotonic()
        self.queued: float | None = None
        self.waited = 0.0
        self.building: float | None = None
        self.built = 0.0
        self.counting: float | None = None
        self.counted = 0.0
        self.advanced: float = self.began
        self.last: str | None = None

    def relay(self, line: str) -> bool:
        now = time.monotonic()
        found = step(line)
        if found is None:
            return (
                self.queued is not None
                and line.startswith("bench: still waiting ")
                and now - self.advanced < QUEUE_REPORT_SECONDS
            )
        if self.last == found:
            return False
        self.last = found
        self.advanced = now
        if found.startswith("VM queue:"):
            if self.queued is None:
                self.queued = now
        elif self.queued is not None:
            self.waited += now - self.queued
            self.queued = None
        if found.startswith("build:"):
            self.building = now
        elif found.startswith("count:") and self.building is not None:
            self.built += now - self.building
            self.building = None
            self.counting = now
        elif found == "measurement finished" and self.counting is not None:
            self.counted += now - self.counting
            self.counting = None
        return True

    def timing(self) -> str:
        now = time.monotonic()
        queued = self.waited + (now - self.queued if self.queued is not None else 0)
        build = self.built + (now - self.building if self.building is not None else 0)
        count = self.counted + (now - self.counting if self.counting is not None else 0)
        return f"bench: queue {queued:.1f} s, build {build:.1f} s, count {count:.1f} s"


def watch_count(command: list[str], root: Path) -> tuple[int, str]:
    """Stream advances while the verifier works. Return the other diagnostics on exit."""
    watch = CountProgress()
    with subprocess.Popen(
        command,
        cwd=root,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        errors="replace",
    ) as process:
        output = process.stdout
        assert output is not None
        diagnostics: list[str] = []
        for line in output:
            if watch.relay(line):
                print(line, file=sys.stderr, end="", flush=True)
            else:
                diagnostics.append(line)
        print(watch.timing(), file=sys.stderr, flush=True)
        return process.wait(), "".join(diagnostics)


def _relay(stderr: IO[str]) -> None:
    for line in stderr:
        sys.stderr.write(line)
        sys.stderr.flush()
        found = step(line)
        if found:
            say(found)


def run(
    command: list[str],
    *,
    cwd: str | None,
    stdout: int | None,
    stdin: IO[bytes] | None = None,
) -> subprocess.CompletedProcess[str]:
    """`subprocess.run` of `command`, whose progress lines on stderr also go to the progress
    file. Its stderr still reaches ours."""
    if not os.environ.get(ENV):
        return subprocess.run(
            command, cwd=cwd, stdin=stdin, stdout=stdout, text=True, check=False
        )
    with subprocess.Popen(
        command,
        cwd=cwd,
        stdin=stdin,
        stdout=stdout,
        stderr=subprocess.PIPE,
        text=True,
        errors="replace",
    ) as child:
        assert child.stderr is not None
        relay = threading.Thread(target=_relay, args=(child.stderr,), daemon=True)
        relay.start()
        try:
            out = child.stdout.read() if child.stdout is not None else None
            code = child.wait()
        except BaseException:
            child.kill()
            raise
        relay.join()
    return subprocess.CompletedProcess(command, code, out)
