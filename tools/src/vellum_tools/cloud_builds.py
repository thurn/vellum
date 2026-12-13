"""The builds `vl cloud-pack` runs for a pack (`cloud_pack.py`): every product the landing gate
needs on Linux whose outputs the pack holds, with its command as Ignite fills it in.

`cloud_pack.py` runs from a clone as a script with the standard library alone, and imports this
file beside it, so this file imports nothing of the package's either.
"""

from __future__ import annotations

import shlex
import tomllib
from collections.abc import Iterable, Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import Any

REPO: Path = Path(__file__).resolve().parents[3]
# The folders the pack holds: each `[product.*]` whose outputs are all under one is built for it.
# `target` is the build directory of Cargo's units, which the engine's and the client's builds
# share, and each side's own folder holds its binaries.
# `ignite/target` is not packed: Ignite changes need `fleet`, which the cloud does not offer.
PACKED: tuple[str, ...] = ("target", "engine/target", "client/target")


@dataclass(frozen=True)
class Build:
    """One product's build: its name, the directory it runs in relative to the checkout, and
    its command with `{packages}` filled in."""

    product: str
    dir: str
    command: list[str]
    outputs: tuple[str, ...]


def under_packed(output: str) -> bool:
    return any(output == p or output.startswith(p + "/") for p in PACKED)


def side_scope(root: Path, directory: str, exclude: Iterable[str] = ()) -> list[str]:
    """Cargo's arguments that select the packages of the workspace at `root` under
    `directory`, less `exclude`, as Ignite fills in `{packages}` for a product whose `dir` is a
    part of a workspace (`workspace.side_scope`; this script imports nothing of the package's).
    """
    excluded: list[str] = list(exclude)
    path = root / "Cargo.toml"
    manifest = tomllib.loads(path.read_text()) if path.is_file() else {}
    for pattern in manifest.get("workspace", {}).get("members", []):
        for member in sorted(root.glob(pattern)):
            # A member's package is named as its directory is (`workspace.side_packages`).
            if (member / "Cargo.toml").is_file() and not member.is_relative_to(
                root / directory
            ):
                excluded.append(member.name)
    return ["--workspace", *(arg for name in excluded for arg in ("--exclude", name))]


def builds(
    products: dict[str, dict[str, Any]],
    families: dict[str, dict[str, Any]],
    skips: Mapping[str, object],
    root: Path = REPO,
) -> list[Build]:
    """The builds a container would run, from the `[product.*]` and `[family.*]` tables of
    `ignite/checks/*.toml` and `[pool.cloud] skips` of `ignite.toml`: every product whose
    outputs are all under a packed folder (`PACKED`) and that an unskipped Linux regression
    family needs. Exploration families such as `fuzz` run on idle cores, outside the landing
    gate.

    `{packages}` stands for the packages under the product's `dir`, less its `exclude` list, as
    Ignite fills it in when a caller names no packages, so that the features Cargo resolves (and so
    the fingerprints) are the ones a container's build of the whole workspace gets."""
    needed: set[str] = set()
    for name, family in families.items():
        platforms = family.get("platforms", "any")
        linux = platforms == "any" or "linux" in platforms
        if linux and family.get("kind") == "regression" and name not in skips:
            needed.update(family.get("needs", []))
    out = []
    for name in sorted(needed):
        product = products.get(name)
        if product is None or not product.get("outputs"):
            continue
        if not all(under_packed(o) for o in product["outputs"]):
            continue
        packages = side_scope(root, product.get("dir", "."), product.get("exclude", []))
        command = []
        for word in shlex.split(product["build"]):
            command += packages if word == "{packages}" else [word]
        out.append(
            Build(name, product.get("dir", "."), command, tuple(product["outputs"]))
        )
    return out


def declared_builds(root: Path) -> list[Build]:
    """[`builds`] from the check files and `ignite.toml` of the checkout at `root`."""
    products: dict[str, dict[str, Any]] = {}
    families: dict[str, dict[str, Any]] = {}
    for path in sorted((root / "ignite/checks").glob("*.toml")):
        declared = tomllib.loads(path.read_text())
        products.update(declared.get("product", {}))
        families.update(declared.get("family", {}))
    ignite = tomllib.loads((root / "ignite.toml").read_text())
    skips = ignite.get("pool", {}).get("cloud", {}).get("skips", {})
    return builds(products, families, skips, root)
