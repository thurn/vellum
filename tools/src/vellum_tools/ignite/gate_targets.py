"""Select Cargo test targets before nextest applies the Ignite gate's test filter.

Run as a standalone script from ignite/. Keep the exact package arguments that
Ignite checked against the workspace's unified features, including its fallback
to --workspace. Cargo discovers new test files even without a manifest edit.
Express spells out the wrapped command after -- so the daemon can account for
it as nextest. The target selector and nextest share one workspace inventory
in every mode, so each invocation runs one `cargo metadata`, not two.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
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

    # Cargo applies a target's name to every selected package, so members that
    # share a name need its flag once. The dict keeps the first-seen order.
    flags: dict[tuple[str, ...], None] = {}
    for package in packages:
        if package["name"] not in selected:
            continue
        for target in package["targets"]:
            if not target["test"]:
                continue
            name = target["name"]
            if target["kind"] == ["lib"]:
                flags["--lib",] = None
            elif target["kind"] == ["bin"]:
                flags["--bin", name] = None
            elif target["kind"] == ["test"]:
                if (package["name"], name) != ("ignite_cli", "integration"):
                    flags["--test", name] = None
            else:
                # Let Cargo handle unfamiliar kinds rather than losing tests.
                return ["--tests"]
    return [word for flag in flags for word in flag] or ["--tests"]


def _integration_run_binaries(args: list[str]) -> set[str]:
    """Read the exact test filters Ignite appends to a nextest run command."""
    if "--" in args or any(
        arg.startswith(("-E", "--filterset=")) and arg != "-E" for arg in args
    ):
        return set()
    binaries: set[str] = set()
    for flag, expression in zip(args, args[1:]):
        if flag not in ("-E", "--filterset"):
            continue
        for term in expression.split(" | "):
            match = re.fullmatch(
                r"\(binary_id\(=(ignite_cli::integration|ignite_daemon)\)"
                r" & test\(=[\w:]+\)\)",
                term,
            )
            if match is None:
                return set()
            binaries.add(match[1])
    return binaries


def integration_command(args: list[str], packages: list[dict[str, Any]]) -> list[str]:
    """Build the CLI integration suite and daemon unit tests needed by this command."""
    subcommand, rest = args[0], args[1:]
    prebuild = subcommand == "build"
    if prebuild:
        subcommand = "run"
        rest = ["--no-run", *rest]

    selected = _selected(rest, packages)
    has_cli = "ignite_cli" in selected
    has_daemon = "ignite_daemon" in selected
    if not has_cli and not has_daemon:
        if prebuild:
            return []
        return ["cargo", "nextest", subcommand, "--tests", *rest]

    target_flags: list[str] = []
    pkg_flags: list[str] = []
    if has_daemon:
        pkg_flags.extend(["-p", "ignite_daemon"])
    if has_cli:
        pkg_flags.extend(["-p", "ignite_cli"])
    # The package scope can widen to the workspace for feature unification.
    # Keep both packages in that case and narrow only Cargo's test targets.
    binaries = (
        _integration_run_binaries(rest)
        if has_cli and has_daemon and subcommand == "run" and not prebuild
        else set()
    )
    if has_daemon and (not binaries or "ignite_daemon" in binaries):
        target_flags.append("--lib")
    if has_cli and (not binaries or "ignite_cli::integration" in binaries):
        target_flags.extend(["--test", "integration"])
    return [
        "cargo",
        "nextest",
        subcommand,
        *target_flags,
        *pkg_flags,
        *_strip_package_args(rest),
    ]


def command(args: list[str], packages: list[dict[str, Any]]) -> list[str]:
    integration = False
    if args[:1] == ["integration"]:
        integration = True
        args = args[1:]
    if args[:3] == ["--", "cargo", "nextest"]:
        args = args[3:]
    if integration:
        return integration_command(args, packages)
    flags = targets(args, packages)
    return ["cargo", "nextest", args[0], *flags, *args[1:]]


def main(args: list[str]) -> int:
    # One metadata query serves target selection and nextest. Nextest would
    # otherwise run its own `cargo metadata --all-features` for every build,
    # list and run of a landing. The command builds for the host, and nextest
    # resolves all features for its package graph independently of the
    # features Cargo builds with.
    inventory = subprocess.check_output(
        [
            "cargo",
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--all-features",
            "--filter-platform",
            "host-tuple",
        ]
    )
    metadata = json.loads(inventory)
    # Full metadata also lists packages from outside the workspace and in a
    # different order from --no-deps, so select the members by id.
    by_id = {package["id"]: package for package in metadata["packages"]}
    packages = [by_id[member] for member in metadata["workspace_members"]]
    nextest = command(args, packages)
    if not nextest:
        return 0

    # Supply the package graph only. Nextest still asks Cargo to build the
    # selected tests so Cargo checks whether all its outputs are current.
    with TemporaryDirectory(prefix="ignite-nextest-") as directory:
        path = Path(directory) / "cargo-metadata.json"
        path.write_bytes(inventory)
        return subprocess.call(
            [*nextest[:3], "--cargo-metadata", str(path), *nextest[3:]]
        )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
