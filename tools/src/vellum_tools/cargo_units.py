"""Compare Cargo build units without compiling them."""

from __future__ import annotations

import json
import os
import subprocess
import tempfile
from pathlib import Path
from typing import Any

Unit = dict[str, Any]
# A unit's identity for comparing: package, target, compile mode and platform.
UnitKey = tuple[str, str, str, str, str | None]
Settings = tuple[str, ...]


def unit_graph(command: list[str], cwd: Path) -> list[Unit]:
    """The units that `command` would compile, from Cargo's unstable unit graph.

    A `config.toml` in Cargo's home directory overrides the manifests' profile settings (a cloud
    container's sets `debug` for `test`), so the graph is read through a home directory that holds
    the real one's registry and git sources but none of its configuration.
    """
    real = Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo")
    with tempfile.TemporaryDirectory() as home:
        for entry in real.iterdir() if real.is_dir() else []:
            if not entry.name.startswith("config"):
                (Path(home) / entry.name).symlink_to(entry)
        env = {**os.environ, "RUSTC_BOOTSTRAP": "1", "CARGO_HOME": home}
        graph = subprocess.run(
            [*command, "--unit-graph", "-Z", "unstable-options"],
            cwd=cwd,
            env=env,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    return json.loads(graph)["units"]


def package(pkg_id: str) -> tuple[str, str, str]:
    """A package's name, version and source from a `pkg_id`."""
    source, _, fragment = pkg_id.partition("#")
    name, at, version = fragment.partition("@")
    if not at:
        name, version = source.rstrip("/").rsplit("/", 1)[-1], fragment
    return name, version, source


def settings(unit: Unit) -> Settings:
    profile = unit["profile"]
    names = (
        "opt_level",
        "debuginfo",
        "codegen_units",
        "split_debuginfo",
        "lto",
        "incremental",
        "debug_assertions",
        "overflow_checks",
        "panic",
        "strip",
    )
    return (
        *[f"{name}={json.dumps(profile.get(name), sort_keys=True)}" for name in names],
        "features=" + ",".join(sorted(unit["features"])),
    )


def all_units(graph: list[Unit]) -> dict[UnitKey, set[Settings]]:
    """Every unit of `graph` by its identity, the client's own packages included."""
    found: dict[UnitKey, set[Settings]] = {}
    for unit in graph:
        name, version, source = package(unit["pkg_id"])
        identity = f"{name} {version}" if source.startswith("registry+") else name
        target = unit["target"]
        key = (
            identity,
            f"{','.join(target['kind'])}:{target['name']}",
            unit["mode"],
            unit["platform"] or "host",
            None,
        )
        found.setdefault(key, set()).add(settings(unit))
    return found


def differences(
    left: dict[UnitKey, set[Settings]],
    right: dict[UnitKey, set[Settings]],
    labels: tuple[str, str] = ("engine", "client"),
) -> list[str]:
    lines: list[str] = []
    for key in sorted(left.keys() & right.keys(), key=str):
        if left[key] == right[key]:
            continue
        a = sorted(left[key])
        b = sorted(right[key])
        for x, y in zip(a, b, strict=False):
            for one, two in zip(x, y, strict=True):
                if one != two:
                    lines.append(
                        f"{key[0]} {key[1]} ({key[2]}): {labels[0]} {one}, {labels[1]} {two}"
                    )
        if len(a) != len(b):
            lines.append(
                f"{key[0]} {key[1]} ({key[2]}): {len(a)} {labels[0]} units, {len(b)} {labels[1]}"
            )
    return lines
