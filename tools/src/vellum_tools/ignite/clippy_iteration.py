"""Lint engine packages against the target prepared for Ignite's Clippy gate."""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from collections.abc import Sequence
from typing import cast

from .. import paths, workspace
from . import rust


def _as_error(text: str) -> str:
    """Promote a leading warning header so capped diagnostics match `-D warnings`."""
    if text.startswith("warning:"):
        return "error:" + text[len("warning:") :]
    if text.startswith("warning["):
        return "error[" + text[len("warning[") :]
    return text


def _parse_prepared_output(
    output: str,
) -> tuple[bool, list[str], set[str], bool] | None:
    """Read Cargo's JSON stream for a prepared check of some packages.

    Returns `(finished, diagnostics, warned_or_failed_packages, has_error)`,
    or `None` if the stream contains a non-JSON line.
    """
    finished = False
    diagnostics: list[str] = []
    reported: set[str] = set()
    has_error = False
    for line in output.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            return None
        if not isinstance(message, dict):
            return None
        reason = message.get("reason")
        if reason == "build-finished":
            finished = message.get("success") is True
        elif reason == "compiler-message":
            body = cast(dict[str, object], message.get("message") or {})
            level = body.get("level")
            if level not in ("warning", "error"):
                continue
            rendered = str(body.get("rendered") or body.get("message") or "").rstrip()
            if level == "warning":
                rendered = _as_error(rendered)
            else:
                has_error = True
            # A library and its test target report the same diagnostic.
            if rendered and rendered not in diagnostics:
                diagnostics.append(rendered)
            reported.add(rust.package_name(cast(dict[str, object], message)))
    return finished, diagnostics, reported, has_error


def _scope(packages: Sequence[str]) -> list[str]:
    return [argument for package in packages for argument in ("-p", package)]


def _lint_prepared(
    packages: Sequence[str], members: Sequence[str], env: dict[str, str]
) -> int | None:
    """The status of one check against the Clippy gate's prepared units, or `None` if the
    prepared wrapper is unavailable or could not confirm the diagnostics on its own.
    """
    prepared = rust.clippy_command(_scope(packages), env=env)
    if prepared[1] != "check":
        return None
    run = subprocess.run(
        [*prepared, "--keep-going", "--message-format=json", "--color=never"],
        cwd=paths.ENGINE,
        env=env,
        capture_output=True,
        text=True,
        errors="replace",
        check=False,
    )
    parsed = _parse_prepared_output(run.stdout)
    if parsed is None:
        return None
    finished, diagnostics, reported, has_error = parsed
    stderr_has_warning = any(
        line.startswith("warning:") for line in run.stderr.splitlines()
    )
    if run.returncode == 0 and finished and not reported and not stderr_has_warning:
        sys.stderr.write(run.stderr)
        return 0
    # Print diagnostics from the prepared check directly instead of running a cold uncached
    # `cargo clippy` pass on a second target directory. A warning in any workspace package is
    # denied, so it is as conclusive in a dependency as in a named package. Fall back when
    # only a package outside the workspace warned or Cargo exited without a compiler
    # diagnostic.
    if diagnostics and (
        reported.intersection(members) or (has_error and run.returncode != 0)
    ):
        sys.stderr.write(run.stderr)
        for text in diagnostics:
            sys.stderr.write(text + "\n")
        return run.returncode or 101
    return None


def lint(packages: Sequence[str]) -> int:
    """Run Clippy on all targets of the packages, failing on denied warnings.

    Naming several packages checks them in one Cargo run. Every run uses `--keep-going`, so
    that a target that does not compile does not hide the diagnostics of the targets that do
    not depend on it.
    """
    env = paths.cargo_env()
    # The gate builds a different registry in vellum_cards under `lint_only`
    # and prepares the nightly packages with a separate check.
    excluded = ("vellum_cards", *rust.LEFT_OUT)
    members = workspace.side_packages(paths.ENGINE)
    prepared = [p for p in packages if p in members and p not in excluded]
    rest = [p for p in packages if p not in prepared]
    status = 0
    if prepared:
        confirmed = _lint_prepared(prepared, members, env)
        if confirmed is None:
            rest = list(packages)
        else:
            status = confirmed
    if not rest:
        return status
    # Standard Clippy, for the packages that the prepared check does not cover.
    standard = subprocess.run(
        [
            "cargo",
            "clippy",
            *_scope(rest),
            "--all-targets",
            "--keep-going",
            "--",
            "-D",
            "warnings",
        ],
        cwd=paths.ENGINE,
        env=env,
        check=False,
    ).returncode
    return status or standard


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("packages", nargs="+", help="Engine Cargo packages to lint")
    return lint(parser.parse_args().packages)


if __name__ == "__main__":
    sys.exit(main())
