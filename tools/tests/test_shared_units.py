"""The client's shared build and the engine's builds compile each shared package with the same
profile settings and features.

Cargo shares a compiled unit between two builds only when the package's path relative to the
workspace root, its profile settings, its features, its dependencies' units and the lock-file
versions are all equal. The engine and the client are two workspaces for now, so their paths
differ and nothing is shared yet; this test keeps everything else equal, so that merging the two
workspaces changes only the layout. `cargo build --unit-graph` builds nothing, and prints the units
a command would compile.
"""

import json
import os
import subprocess
import tempfile
import tomllib
from pathlib import Path
from typing import Any


from vellum_tools import paths
from vellum_tools.ignite import client

from .test_cli_build import cli_commands, package_selection

# What `rust-tests` builds, with every kind of target (`cargo nextest run --no-run` builds them).
RUST_TESTS_BUILD: list[str] = [
    *["cargo", "build", "--locked", "-q", "--profile", "test", "--all-targets"],
    *paths.BUILD_SCOPE,
]
CLIENT_DIR: Path = paths.REPO / "client"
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


def is_shared(pkg_id: str) -> bool:
    """Whether a package is an engine package or comes from a registry."""
    source = package(pkg_id)[2]
    if source.startswith("registry+"):
        return True
    return source.startswith("path+file://") and "/engine/" in source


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


def shared_units(graph: list[Unit]) -> dict[UnitKey, set[Settings]]:
    found: dict[UnitKey, set[Settings]] = {}
    for unit in graph:
        if not is_shared(unit["pkg_id"]):
            continue
        name, version, source = package(unit["pkg_id"])
        if source.startswith("registry+"):
            identity = f"{name} {version}"
        else:
            identity = name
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
    left: dict[UnitKey, set[Settings]], right: dict[UnitKey, set[Settings]]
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
                        f"{key[0]} {key[1]} ({key[2]}): engine {one}, client {two}"
                    )
        if len(a) != len(b):
            lines.append(
                f"{key[0]} {key[1]} ({key[2]}): {len(a)} engine units, {len(b)} client"
            )
    return lines


def package_versions(units: dict[UnitKey, set[Settings]]) -> dict[str, set[str]]:
    """The versions of each registry package that a build compiles."""
    found: dict[str, set[str]] = {}
    for key in units:
        name, _, version = key[0].partition(" ")
        if version:
            found.setdefault(name, set()).add(version)
    return found


def engine_units() -> dict[UnitKey, set[Settings]]:
    found: dict[UnitKey, set[Settings]] = {}
    commands = [cli_commands()["engine-bins"], RUST_TESTS_BUILD]
    for command in commands:
        for key, value in shared_units(unit_graph(command, paths.ENGINE)).items():
            found.setdefault(key, set()).update(value)
    return found


def test_the_shared_build_and_the_engines_builds_compile_shared_packages_alike() -> (
    None
):
    engine = engine_units()
    shared = shared_units(unit_graph(client.SHARED_BUILD, CLIENT_DIR))
    assert shared, "the client's build has no shared package"
    found = differences(engine, shared)
    for name in sorted(
        package_versions(engine).keys() & package_versions(shared).keys()
    ):
        left, right = package_versions(engine)[name], package_versions(shared)[name]
        if not (left <= right or right <= left):
            found.append(
                f"{name}: engine builds {sorted(left)}, client builds {sorted(right)}"
            )
    assert not found, (
        "the engine's and the client's builds give these packages different profile settings or"
        " features, so merging the workspaces would compile them twice:\n"
        + "\n".join(found)
    )


def versions(lock: Path) -> dict[str, set[str]]:
    found: dict[str, set[str]] = {}
    for entry in tomllib.loads(lock.read_text())["package"]:
        if "source" in entry:
            found.setdefault(entry["name"], set()).add(entry["version"])
    return found


def test_the_lock_files_agree_on_every_shared_package() -> None:
    engine = versions(paths.ENGINE / "Cargo.lock")
    client_versions = versions(CLIENT_DIR / "Cargo.lock")
    # The client's lock file may hold more versions of a package for platforms the engine lacks
    # (a second `hashbrown`); each package both hold must have the same version in both.
    differ = {
        name: (sorted(engine[name]), sorted(client_versions[name]))
        for name in engine.keys() & client_versions.keys()
        if not (
            engine[name] <= client_versions[name]
            or client_versions[name] <= engine[name]
        )
    }
    assert not differ, f"lock files differ (engine, client): {differ}"


def test_the_unit_graph_reader_names_packages() -> None:
    assert package("registry+https://x#adler2@2.0.1")[:2] == ("adler2", "2.0.1")
    assert package("path+file:///a/engine/crates/vellum_kernel#0.1.0")[:2] == (
        "vellum_kernel",
        "0.1.0",
    )
    assert not is_shared("path+file:///a/client/crates/kit_base#0.1.0")
    assert is_shared("path+file:///a/engine/cards/cards_1993#0.1.0")
