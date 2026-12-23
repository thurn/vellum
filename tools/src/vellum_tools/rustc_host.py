"""A stand-in for `rustc` that tells Cargo it runs on another host, so that `cargo tree` can
resolve another platform's build scripts and proc macros (`workspace_hack.as_host` runs it as
`RUSTC`). `--target` alone changes only the target side of Cargo's resolution.
"""

from __future__ import annotations

import os
import subprocess
import sys

# The triple to claim as the host, and the compiler that does the work.
HOST_VARIABLE = "VELLUM_RUSTC_HOST"
RUSTC_VARIABLE = "VELLUM_REAL_RUSTC"


def arguments(args: list[str], host: str) -> list[str]:
    """`rustc`'s arguments: a call that names no target asks about the host, so it gets one."""
    named = any(a == "--target" or a.startswith("--target=") for a in args)
    return args if named or "-vV" in args else [*args, "--target", host]


def version(text: str, host: str) -> str:
    """`rustc -vV`'s output with its `host:` line naming `host`."""
    return "".join(
        f"host: {host}\n" if line.startswith("host: ") else line
        for line in text.splitlines(keepends=True)
    )


def main() -> int:
    host, rustc = os.environ[HOST_VARIABLE], os.environ[RUSTC_VARIABLE]
    args = sys.argv[1:]
    command = [rustc, *arguments(args, host)]
    if "-vV" not in args:
        return subprocess.run(command).returncode
    done = subprocess.run(command, stdout=subprocess.PIPE, text=True)
    sys.stdout.write(version(done.stdout, host))
    return done.returncode


if __name__ == "__main__":
    sys.exit(main())
