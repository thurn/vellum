"""Lint one engine package against the target prepared for Ignite's Clippy gate."""

from __future__ import annotations

import argparse
import json
import subprocess
import sys

from .. import paths, workspace
from . import rust


def _finished_without_diagnostics(output: str) -> bool:
    finished = False
    for line in output.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            return False
        if not isinstance(message, dict) or message.get("reason") == "compiler-message":
            return False
        if message.get("reason") == "build-finished":
            finished = message.get("success") is True
    return finished


def lint(package: str) -> int:
    """Run Clippy on all targets of one package, failing on denied warnings."""
    env = paths.cargo_env()
    scope = ["-p", package]
    # The gate builds a different registry in vellum_cards under `lint_only`
    # and prepares the nightly packages with a separate check.
    excluded = ("vellum_cards", *rust.LEFT_OUT)
    if package not in excluded and package in workspace.side_packages(paths.ENGINE):
        prepared = rust.clippy_command(scope, env=env)
        if prepared[1] == "check":
            run = subprocess.run(
                [*prepared, "--message-format=json", "--color=never"],
                cwd=paths.ENGINE,
                env=env,
                capture_output=True,
                text=True,
                errors="replace",
                check=False,
            )
            if (
                run.returncode == 0
                and _finished_without_diagnostics(run.stdout)
                and not any(
                    line.startswith("warning:") for line in run.stderr.splitlines()
                )
            ):
                sys.stderr.write(run.stderr)
                return 0

    # The gate caps diagnostics so Cargo can cache them. Let standard Clippy
    # print the original severity and exit status when the prepared check
    # reports a diagnostic or the matching wrapper is unavailable.
    return subprocess.run(
        ["cargo", "clippy", *scope, "--all-targets", "--", "-D", "warnings"],
        cwd=paths.ENGINE,
        env=env,
        check=False,
    ).returncode


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", help="Engine Cargo package to lint")
    return lint(parser.parse_args().package)


if __name__ == "__main__":
    sys.exit(main())
