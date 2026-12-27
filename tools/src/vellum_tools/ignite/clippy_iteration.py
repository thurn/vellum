"""Lint one engine package against the target prepared for Ignite's Clippy gate."""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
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
    output: str, package: str
) -> tuple[bool, list[str], bool, bool, bool] | None:
    """Read Cargo's JSON stream for a prepared single-package check.

    Returns `(finished, diagnostics, has_package_diag, has_other_diag, has_error)`,
    or `None` if the stream contains a non-JSON line.
    """
    finished = False
    diagnostics: list[str] = []
    has_package_diag = False
    has_other_diag = False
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
            if rendered:
                diagnostics.append(rendered)
            if rust.package_name(cast(dict[str, object], message)) == package:
                has_package_diag = True
            else:
                has_other_diag = True
    return finished, diagnostics, has_package_diag, has_other_diag, has_error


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
            parsed = _parse_prepared_output(run.stdout, package)
            stderr_has_warning = any(
                line.startswith("warning:") for line in run.stderr.splitlines()
            )
            if parsed is not None:
                (
                    finished,
                    diagnostics,
                    has_package_diag,
                    has_other_diag,
                    has_error,
                ) = parsed
                if (
                    run.returncode == 0
                    and finished
                    and not diagnostics
                    and not has_package_diag
                    and not has_other_diag
                    and not stderr_has_warning
                ):
                    sys.stderr.write(run.stderr)
                    return 0
                # Print diagnostics from the prepared check directly instead of
                # running a cold uncached `cargo clippy` pass on a second target
                # directory. Fall back when only a dependency warned or Cargo
                # exited without a compiler diagnostic.
                if diagnostics and (
                    has_package_diag or (has_error and run.returncode != 0)
                ):
                    sys.stderr.write(run.stderr)
                    for text in diagnostics:
                        sys.stderr.write(text + "\n")
                    return run.returncode or 101

    # Fall back to standard Clippy when the prepared wrapper is unavailable,
    # the package is excluded, or the prepared check could not confirm the
    # package diagnostic on its own.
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
