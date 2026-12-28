"""The repository's one Cargo workspace and its two sides: the engine's packages under `engine/`
and the client's under `client/`.

Cargo runs from `engine/` for the engine and from `client/` for the client, and a build of one
side selects that side's packages: the whole workspace less the other side's, as Ignite selects
a product's `dir` (`dir_packages` in Ignite). Feature resolution then sees one side's packages,
as it did when each side was a workspace of its own.

The scopes are functions, not constants, because each reads the root manifest and lock file. A
file that a module reads while it is imported is an input of every test that reaches the module
(data/pytest-reads.json), so no test should pay for a scope it does not use.

They read those two files and never list the members' directories: a listing of `engine/cards`
is recorded as a read of the whole folder, which made every card edit rerun each test that built
a Cargo command.
"""

from __future__ import annotations

import re
import tomllib
from functools import cache
from pathlib import Path

from . import paths

# Module package names use the id and role instead of the final directory name.
MODULE_PACKAGE: re.Pattern[str] = re.compile(
    r"vellum_module_[a-z][a-z0-9_]*_(?:rules|client)"
)


@cache
def local_packages(root: Path) -> frozenset[str]:
    lock = tomllib.loads((root / "Cargo.lock").read_text())
    return frozenset(p["name"] for p in lock["package"] if "source" not in p)


def module_packages(root: Path) -> set[str]:
    return {name for name in local_packages(root) if MODULE_PACKAGE.fullmatch(name)}


@cache
def side_packages(side: Path) -> tuple[str, ...]:
    """The names of the workspace's packages under `side` (`paths.ENGINE` or `paths.CLIENT`).
    The root manifest lists each client member by its path, and `Cargo.lock` lists every member
    by name (the packages with no `source`), so the engine's are the rest of the core. A core
    member's package is named as its directory is (tools/tests/test_shared_units.py holds each manifest to that,
    and tools/tests/test_ignite_commands.py holds these names to the directories)."""
    root = side.parent
    members = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["members"]
    client = {Path(m).name for m in members if m.startswith(f"{paths.CLIENT.name}/")}
    if side == paths.CLIENT:
        return tuple(sorted(client))
    return tuple(sorted(local_packages(root) - client - module_packages(root)))


def side_scope(side: Path, *, exclude: tuple[str, ...] = ()) -> list[str]:
    """Cargo's arguments that select every package under `side` but `exclude`: the whole
    workspace less the other side's packages and the modules."""
    other = paths.CLIENT if side == paths.ENGINE else paths.ENGINE
    left_out = [*side_packages(other), *sorted(module_packages(side.parent)), *exclude]
    return ["--workspace", *(arg for name in left_out for arg in ("--exclude", name))]


def build_scope() -> list[str]:
    """What the rust-tests product builds. The frozen opponent has no tests of its own, and the
    iroh transport and its test relay (`paths.NIGHTLY_PACKAGES`) have a family of their own.
    """
    return side_scope(
        paths.ENGINE, exclude=("vellum_search_frozen", *paths.NIGHTLY_PACKAGES)
    )


def client_scope() -> list[str]:
    """Select client packages. Cargo compiles engine packages they depend on."""
    return side_scope(paths.CLIENT)
