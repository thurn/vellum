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


def targets(args: list[str], packages: list[dict[str, Any]]) -> list[str]:
    """The test targets of the selected packages, except the CLI integration suite."""
    selected = {value for flag, value in zip(args, args[1:]) if flag == "-p"}
    if "--workspace" in args:
        selected = {p["name"] for p in packages}
        selected -= {
            value for flag, value in zip(args, args[1:]) if flag == "--exclude"
        }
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


def command(args: list[str]) -> list[str]:
    if args[:3] == ["--", "cargo", "nextest"]:
        args = args[3:]
    metadata = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"]
    )
    flags = targets(args, json.loads(metadata)["packages"])
    return ["cargo", "nextest", args[0], *flags, *args[1:]]


if __name__ == "__main__":
    os.execvp("cargo", command(sys.argv[1:]))
