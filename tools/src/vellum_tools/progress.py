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
