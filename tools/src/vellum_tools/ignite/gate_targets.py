"""Select Cargo test targets before nextest applies the Ignite gate's test filter.

Run as a standalone script from ignite/. Keep the exact package arguments that
Ignite checked against the workspace's unified features, including its fallback
to --workspace. Cargo discovers new test files even without a manifest edit.
Express spells out the wrapped command after -- so the daemon can account for
it as nextest.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from typing import Any


def _selected(args: list[str], packages: list[dict[str, Any]]) -> set[str]:
    selected = {value for flag, value in zip(args, args[1:]) if flag == "-p"}
    if "--workspace" in args:
        selected = {p["name"] for p in packages}
        selected -= {
            value for flag, value in zip(args, args[1:]) if flag == "--exclude"
        }
    return selected


def _strip_package_args(args: list[str]) -> list[str]:
    out: list[str] = []
    i = 0
    while i < len(args):
        if args[i] == "--workspace":
            i += 1
        elif args[i] in ("-p", "--exclude") and i + 1 < len(args):
            i += 2
        else:
            out.append(args[i])
            i += 1
    return out


def targets(args: list[str], packages: list[dict[str, Any]]) -> list[str]:
    """The test targets of the selected packages, except the CLI integration suite."""
    selected = _selected(args, packages)
    if "ignite_cli" not in selected:
        return ["--tests"]

    flags: list[str] = []
    for package in packages:
        if package["name"] not in selected:
            continue
        for target in package["targets"]:
            if not target["test"]:
                continue
            name = target["name"]
            if target["kind"] == ["lib"]:
                if "--lib" not in flags:
                    flags.append("--lib")
            elif target["kind"] == ["bin"]:
                flags.extend(["--bin", name])
            elif target["kind"] == ["test"]:
                if (package["name"], name) != ("ignite_cli", "integration"):
                    flags.extend(["--test", name])
            else:
                # Let Cargo handle unfamiliar kinds rather than losing tests.
                return ["--tests"]
    return flags or ["--tests"]


def integration_command(args: list[str], packages: list[dict[str, Any]]) -> list[str]:
    """Select only the targets that `ignite-integration` runs (`ignite_cli::integration`
    and `ignite_daemon`'s unit tests), avoiding compiling the other ~60 workspace test binaries.
    """
    subcommand, rest = args[0], args[1:]
    selected = _selected(rest, packages)
    has_cli = "ignite_cli" in selected
    has_daemon = "ignite_daemon" in selected
    if not has_cli and not has_daemon:
        return ["cargo", "nextest", subcommand, "--tests", *rest]

    target_flags: list[str] = []
    pkg_flags: list[str] = []
    if has_daemon:
        target_flags.append("--lib")
        pkg_flags.extend(["-p", "ignite_daemon"])
    if has_cli:
        target_flags.extend(["--test", "integration"])
        pkg_flags.extend(["-p", "ignite_cli"])
    return [
        "cargo",
        "nextest",
        subcommand,
        *target_flags,
        *pkg_flags,
        *_strip_package_args(rest),
    ]


def command(args: list[str]) -> list[str]:
    integration = False
    if args[:1] == ["integration"]:
        integration = True
        args = args[1:]
    if args[:3] == ["--", "cargo", "nextest"]:
        args = args[3:]
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
    )
    packages = json.loads(metadata)["packages"]
    if integration:
        return integration_command(args, packages)
    flags = targets(args, packages)
    return ["cargo", "nextest", args[0], *flags, *args[1:]]


if __name__ == "__main__":
    os.execvp("cargo", command(sys.argv[1:]))
