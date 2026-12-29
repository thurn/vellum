"""Select module roles from the landing diff and their locked dependencies."""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

from .. import draft_scope, paths
from ..modules import boundary, commands, graph, manifest
from . import Listed, Result, listed, report
from .rule_files import Incomplete, git, landing_changes

POLICY = "data/modules.json"
SHARED: tuple[str, ...] = (
    "Cargo.toml",
    "rust-toolchain.toml",
    POLICY,
    graph.REVIEW_FILE,
    "modules/clippy.toml",
    "ignite/checks/modules.toml",
)
# Non-source inputs compiled by these crates and their dependents.
READERS: dict[str, set[str]] = {
    "data/set-groups.json": {"vellum_card_build", "vellum_cards"},
    "data/card-store.tsv": {"vellum_card_store", "vellum_card_build"},
    "data/catalogs.json": {"vellum_card_store", "vellum_card_build"},
    "data/ui-conventions.json": {"vellum_protocol"},
    "data/save-breaks.json": {"vellum_session"},
    "data/words/**": {"vellum_words", "vellum_messages"},
}


def core_ids(root: Path) -> set[str]:
    path = root / POLICY
    # The activation feature supplies this file. Until then the two built-in
    # modes are the core modules named by docs/modules.md.
    if not path.exists():
        return {"dandan", "commander"}
    data = json.loads(path.read_text())
    if not isinstance(data, dict) or "core" not in data:
        raise ValueError(f"{path}: expected core module IDs")
    return {
        manifest.validate_id(name, path)
        for name in manifest.strings(data, "core", path)
    }


def closure(lock: graph.Lock, package: str) -> graph.Lock:
    keys = {k for k in lock if not k[2] and k[0] == package}
    if len(keys) != 1:
        raise ValueError(f"{package}: expected one local package in Cargo.lock")
    return {k: lock[k] for k in graph.reachable(lock, keys)}


def select(
    root: Path,
    modules: list[manifest.Module],
    changed: set[str] | None,
    lock: graph.Lock,
    before: graph.Lock | None = None,
) -> list[Listed]:
    """An edited module runs all its roles. Core edits follow even test and build edges."""
    core = core_ids(root)
    if changed is not None and "Cargo.lock" in changed and before is None:
        raise Incomplete("missing base Cargo.lock")
    shared = changed is None or any(
        path in SHARED or path.startswith((".cargo/", "tools/src/vellum_tools/"))
        for path in changed
    )
    selected = []
    for item in modules:
        directory = f"modules/{item.id}"
        edited = changed is None or any(p.startswith(directory + "/") for p in changed)
        for role in item.roles:
            name = manifest.package_name(item.id, role)
            deps = closure(lock, name)
            local = {k[0] for k in deps if not k[2]}
            extra = [path for path, readers in READERS.items() if readers & local]
            if not (shared or edited):
                # Core package names match their directories (test_shared_units).
                touched = any(
                    (
                        p.startswith(
                            ("engine/crates/", "engine/cards/", "client/crates/")
                        )
                        and p.split("/")[2] in local
                    )
                    or any(Path(p).full_match(pattern) for pattern in extra)
                    for p in changed or ()
                )
                if not touched and (before is None or deps == closure(before, name)):
                    continue
            action = "test" if edited or item.id in core else "lint"
            selected.append(
                Listed(
                    f"module:{item.id}:{role}:{action}",
                    [f"{directory}/**", f"crate:{name}", *extra],
                    name,
                )
            )
    return selected


def verify(root: Path, base: str, changed: set[str]) -> None:
    owned = [p for p in changed if p.startswith("modules/") and p.count("/") >= 2]
    # Only dependency changes and core adaptations need a second checkout.
    if not owned or (
        len(owned) == len(changed)
        and not any(
            p.startswith("modules/registry/")
            or p.endswith(("/Cargo.toml", "/module.toml"))
            for p in owned
        )
    ):
        boundary.check(root, base=base)
        return
    with tempfile.TemporaryDirectory(prefix="module-base-", dir=root.parent) as temp:
        old = Path(temp)
        git(root, "clone", "--quiet", "--shared", "--no-checkout", str(root), str(old))
        git(old, "checkout", "--quiet", "--detach", base)
        boundary.check(root, old, base=base)


def listing(root: Path, stage: str) -> list[Listed]:
    changed = None
    before = None
    digest = ""
    if stage == "gate":
        base = os.environ.get("IGNITE_BASE")
        if not base:
            raise Incomplete("missing IGNITE_BASE")
        base = git(root, "rev-parse", "--verify", f"{base}^{{commit}}").strip()
        # Staging can advance after the checkout was prepared. Compare both
        # the boundary and the locked packages from the same fork point.
        forks = git(root, "merge-base", "--all", base, "HEAD").splitlines()
        if len(forks) != 1:
            raise Incomplete("expected one common ancestor with staging")
        base = forks[0]
        diff = landing_changes(root, exact_base=base)
        if diff is None:
            raise Incomplete("missing landing diff")
        changed = set(diff)
        verify(root, base, changed)
        head = git(root, "rev-parse", "HEAD").strip()
        digest = hashlib.sha256(f"{base}:{head}".encode()).hexdigest()
        if "Cargo.lock" in changed:
            before = graph.lock_packages(
                tomllib.loads(git(root, "show", f"{base}:Cargo.lock"))
            )
    items = manifest.discover(root / "modules")
    checks = [Listed("module:boundary", ["modules/**", "Cargo.lock"], digest=digest)]
    if items:
        lock = graph.lock_packages(manifest.table(root / "Cargo.lock"))
        checks.extend(select(root, items, changed, lock, before))
    if (root / POLICY).is_file():
        for entry in checks:
            entry.inputs.append(POLICY)
    return checks


def run(root: Path, check: str) -> Result:
    try:
        if check == "module:boundary":
            boundary.registry_outputs(root)
        else:
            family, module_id, role, action = check.split(":")
            if family != "module" or action not in ("lint", "test"):
                raise Incomplete(f"unknown check {check}")
            commands.check(root, module_id, role_only=role, run_tests=action == "test")
    except (Incomplete, OSError, subprocess.CalledProcessError, KeyError) as error:
        return Result(check, "incomplete", str(error))
    except ValueError as error:
        return Result(check, "fail", str(error))
    return Result(check, "pass")


def main(args: list[str]) -> int:
    match args:
        case ["list", stage]:
            try:
                listed(listing(paths.REPO, stage))
            except (
                Incomplete,
                draft_scope.GitFailed,
                KeyError,
                OSError,
                ValueError,
                subprocess.CalledProcessError,
            ) as error:
                print(f"module boundary: {error}", file=sys.stderr)
                return 2
            return 0
        case ["run", _, *names] if names:
            results = [
                run(paths.REPO, n if n.startswith("module:") else f"module:{n}")
                for n in names
            ]
            report(results)
            return int(any(r.outcome != "pass" for r in results))
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
