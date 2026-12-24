"""The repository's one Cargo workspace and its two sides: the engine's packages under `engine/`
and the client's under `client/`.

Cargo runs from `engine/` for the engine and from `client/` for the client, and a build of one
side selects that side's packages: the whole workspace less the other side's, as Ignite selects
a product's `dir` (`dir_packages` in Ignite). Feature resolution then sees one side's packages,
as it did when each side was a workspace of its own.

The scopes are functions, not constants, because each reads the root manifest and lists the
members' directories. A file that a module reads while it is imported is an input of every test
that reaches the module (data/pytest-reads.json), so a constant here made every engine change
rerun the tests of the card tools.
"""

from __future__ import annotations

import tomllib
from functools import cache
from pathlib import Path

from . import paths


@cache
def side_packages(side: Path) -> tuple[str, ...]:
    """The names of the workspace's packages under `side` (`paths.ENGINE` or `paths.CLIENT`),
    from the root manifest's members. A member's package is named as its directory is
    (tools/tests/test_shared_units.py holds each manifest to that), so no member's manifest is
    read."""
    root = side.parent
    found: list[str] = []
    for pattern in tomllib.loads((root / "Cargo.toml").read_text())["workspace"][
        "members"
    ]:
        for directory in sorted(root.glob(pattern)):
            # `engine/cards/*` also matches that directory's `AGENTS.md`. Cargo skips files.
            if directory.is_dir() and directory.is_relative_to(side):
                found.append(directory.name)
    return tuple(sorted(found))


def side_scope(side: Path, *, exclude: tuple[str, ...] = ()) -> list[str]:
    """Cargo's arguments that select every package under `side` but `exclude`: the whole
    workspace less the other side's packages."""
    other = paths.CLIENT if side == paths.ENGINE else paths.ENGINE
    left_out = [*side_packages(other), *exclude]
    return ["--workspace", *(arg for name in left_out for arg in ("--exclude", name))]


def build_scope() -> list[str]:
    """What the rust-tests product builds. The frozen opponent has no tests of its own, and the
    iroh transport and its test relay (`paths.NIGHTLY_PACKAGES`) have a family of their own.
    """
    return side_scope(
        paths.ENGINE, exclude=("vellum_search_frozen", *paths.NIGHTLY_PACKAGES)
    )


def client_scope() -> list[str]:
    """What the client's builds name: the client's packages of the one workspace, every member
    but the engine's, which a client command compiles only as dependencies."""
    return side_scope(paths.CLIENT)
