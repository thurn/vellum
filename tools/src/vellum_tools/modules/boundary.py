"""Classify the entire proposed diff against the current landing base."""

from __future__ import annotations

import os
import re
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

from .. import git_changes
from ..ignite import rule_files
from . import graph, manifest, saves, sync

LOCK = "Cargo.lock"
REGISTRY_GENERATOR = "tools/src/vellum_tools/modules/sync.py"
TRAILER = "Adapts-Modules"


@dataclass(frozen=True)
class Classification:
    gate: Literal["core", "module"]
    modules: tuple[str, ...] = ()


def declared_modules(root: Path, base: str) -> set[str]:
    trailer_format = f"%(trailers:key={TRAILER},unfold)"
    lines = rule_files.git(
        root, "log", f"--format={trailer_format}", f"{base}..HEAD"
    ).splitlines()
    declared: set[str] = set()
    for line in filter(None, lines):
        value = line.partition(":")[2].strip()
        match = re.fullmatch(r"([^:]+):\s*(\S.*)", value)
        if match is None:
            raise ValueError(f"{TRAILER} requires module IDs followed by ': reason'")
        ids, _ = match.groups()
        for name in re.split(r"[,\s]+", ids.strip()):
            manifest.validate_id(name, root)
            if name in declared:
                raise ValueError(f"{TRAILER}: duplicate module {name}")
            declared.add(name)
    return declared


def core_evidence(root: Path, ids: set[str], paths: set[str]) -> set[str]:
    """Find changed local inputs reachable in this side's locked graph."""
    if not ids:
        return set()
    lock = graph.lock_packages(manifest.table(root / LOCK))
    changed_packages: set[str] = set()
    for directory in graph.workspace_crates(root):
        relative = directory.relative_to(root).as_posix()
        if relative.startswith("modules/"):
            continue
        if any(
            path.startswith(f"{relative}/") and (root / path).is_file()
            for path in paths
        ):
            package = manifest.table(directory / "Cargo.toml")["package"]
            changed_packages.add(package["name"])
    affected = set()
    for module_id in ids:
        names = {manifest.package_name(module_id, role) for role in manifest.ROLES}
        owned = {key for key in lock if not key[2] and key[0] in names}
        if any(
            not key[2] and key[0] in changed_packages
            for key in graph.reachable(lock, owned)
        ):
            affected.add(module_id)
    return affected


def registry_outputs(
    root: Path, modules: list[manifest.Module] | None = None
) -> set[str]:
    """The generated registry's paths, or raise when one is stale.

    A caller that has discovered the modules of this tree passes them as `modules`.
    """
    expected = sync.wanted(root / "modules", modules)
    stale = sync.changes(root / "modules", expected)
    if stale:
        raise ValueError(f"stale generated registry: {', '.join(map(str, stale))}")
    return {path.relative_to(root).as_posix() for path in expected}


def require_base_tree(base_tree: Path | None, base: str) -> Path:
    if base_tree is None:
        raise ValueError("module boundary requires a materialized landing base")
    if rule_files.git(base_tree, "rev-parse", "HEAD").strip() != base or rule_files.git(
        base_tree, "status", "--porcelain"
    ):
        raise ValueError("materialized landing base must be clean at the gate commit")
    return base_tree


def check(
    root: Path,
    base_tree: Path | None = None,
    *,
    base: str | None = None,
    changes: dict[str, str | None] | None = None,
) -> Classification:
    """Return the gate and edited module IDs, or raise on an invalid proposal.

    A caller that supplies a materialized base must use the current gate commit.
    One that already has `git_changes.changed_paths` of `root` against `base` passes
    it as `changes`. It vouches that `base` is the full ID of an ancestor of `HEAD` and
    that any `base_tree` is a checkout of `base` it has just made, so Git is not asked
    again and neither tree is scanned again.
    Dependency validation runs Cargo resolution and unit planning without builds.
    """
    ref = base or os.environ.get("IGNITE_BASE")
    if not ref:
        raise ValueError("IGNITE_BASE names no landing base")
    # The base checkout of a caller that listed the diff needs no second look.
    made = base_tree if changes is not None else None
    if changes is None:
        base = rule_files.git(
            root, "rev-parse", "--verify", f"{ref}^{{commit}}"
        ).strip()
        rule_files.git(root, "merge-base", "--is-ancestor", base, "HEAD")
        changes = git_changes.changed_paths(root, base)
    else:
        base = ref
    root = root.resolve()

    changed = set(changes)
    declared = declared_modules(root, base)

    owned: dict[str, set[str]] = {}
    generated = set()
    for path in changed:
        parts = path.split("/")
        if parts[:2] == ["modules", "registry"]:
            generated.add(path)
        elif parts[0] == "modules" and len(parts) >= 3:
            module_id = manifest.validate_id(parts[1], root / path)
            owned.setdefault(module_id, set()).add(path)

    ids = set(owned)
    if generated:
        if not ids and REGISTRY_GENERATOR not in changed:
            raise ValueError(
                "generated registry changes require an edited module or generator"
            )
        if generated - registry_outputs(root):
            raise ValueError("unexpected generated registry changes")
    if not ids:
        if declared:
            raise ValueError(f"{TRAILER} requires edited modules")
        return Classification("core")

    if not generated:
        registry_outputs(root)
    for module_id, paths in sorted(owned.items()):
        saves.check_change(root, module_id, {path: changes[path] for path in paths})
    core = changed - set().union(*owned.values()) - generated - {LOCK}
    if not core:
        if len(ids) != 1 or declared:
            raise ValueError(
                "an isolated change requires one module and no adaptation trailer"
            )
        (module_id,) = ids
        if not (root / "modules" / module_id / "module.toml").is_file():
            raise ValueError("removing a module requires a core migration")
        needs_graph = (
            bool(generated)
            or LOCK in changed
            or any(
                path.endswith(("/Cargo.toml", "/module.toml"))
                for path in owned[module_id]
            )
        )
        if needs_graph:
            old = made or require_base_tree(base_tree, base)
            if generated:
                registry_outputs(old)
            if not (old / "modules" / module_id / "module.toml").is_file():
                raise ValueError(
                    "introducing a module requires a core registration change"
                )
            lock = root / LOCK
            if lock.is_symlink() or lock.is_junction():
                raise ValueError("Cargo.lock must be a regular file")
            graph.check(
                old, root, module_id, policy=graph.Policy(reviewed=graph.reviews(root))
            )
        return Classification("module", (module_id,))

    if declared != ids:
        raise ValueError(
            f"{TRAILER} must name exactly the edited modules: {', '.join(sorted(ids))}"
        )
    old = made or require_base_tree(base_tree, base)
    # The base's registry is its own generator's output, which this one can't reproduce
    # once the change edits the generator.
    if generated and REGISTRY_GENERATOR not in changed:
        registry_outputs(old)
    before = {item.id: item for item in manifest.discover(old / "modules")}
    after = {item.id: item for item in manifest.discover(root / "modules")}
    adapted = core_evidence(old, ids & before.keys(), core)
    adapted |= core_evidence(root, ids & after.keys(), core)
    if generated:
        for module_id in ids & (before.keys() ^ after.keys()):
            module = before.get(module_id) or after[module_id]
            if any(module.registers(role) for role in manifest.ROLES):
                adapted.add(module_id)
    if unrelated := ids - adapted:
        raise ValueError(
            f"{TRAILER} has no changed core input for {', '.join(sorted(unrelated))}"
        )
    return Classification("core", tuple(sorted(ids)))
