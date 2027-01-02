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

from .. import git_changes, paths
from ..modules import boundary, commands, graph, manifest, policy, regressions
from . import Listed, Result, listed, report
from .rule_files import Incomplete, git

SHARED: tuple[str, ...] = (
    "Cargo.toml",
    "rust-toolchain.toml",
    policy.PATH,
    graph.REVIEW_FILE,
    "modules/clippy.toml",
    "ignite/checks/modules.toml",
)
# The Python that decides how a module crate is linted and tested. An edit to any other tool
# selects no crate: compiling every module for each edit under `tools/` cost more than the
# landings that edited a module's own dependencies.
TOOLS: tuple[str, ...] = (
    "tools/src/vellum_tools/__init__.py",
    "tools/src/vellum_tools/cargo_units.py",
    "tools/src/vellum_tools/git_changes.py",
    "tools/src/vellum_tools/ignite/__init__.py",
    "tools/src/vellum_tools/ignite/modules.py",
    "tools/src/vellum_tools/ignite/rule_files.py",
    "tools/src/vellum_tools/ignite/rust.py",
    "tools/src/vellum_tools/paths.py",
    "tools/src/vellum_tools/rustc_host.py",
    "tools/src/vellum_tools/workspace.py",
    "tools/src/vellum_tools/workspace_hack.py",
)
# Gives a module's build the features that the engine's builds use (`commands.FEATURES`).
FEATURES = "engine/crates/vellum_workspace_hack/Cargo.toml"
# Non-source inputs compiled by these crates and their dependents.
READERS: dict[str, set[str]] = {
    "data/set-groups.json": {"vellum_card_build", "vellum_cards"},
    "data/supplements.json": {"vellum_cards"},
    "data/card-store.tsv": {"vellum_card_store", "vellum_card_build"},
    "data/catalogs.json": {"vellum_card_store", "vellum_card_build"},
    "data/ui-conventions.json": {"vellum_protocol"},
    "data/save-breaks.json": {"vellum_session"},
    "data/words/**": {"vellum_words", "vellum_messages"},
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
    restored: frozenset[str] = frozenset(),
) -> list[Listed]:
    """List core checks at the tip and roles reached by the landing diff at the gate."""
    core = policy.core_ids(root, modules)
    if changed is not None and "Cargo.lock" in changed and before is None:
        raise Incomplete("missing base Cargo.lock")
    shared = changed is None or any(
        path in SHARED
        or path in TOOLS
        or path == FEATURES
        or path.startswith(
            (".cargo/", "engine/.cargo/", "tools/src/vellum_tools/modules/")
        )
        for path in changed
    )
    selected = []
    for item in modules:
        directory = f"modules/{item.id}"
        if changed is None and item.id not in core:
            continue
        edited = item.id in restored or (
            changed is not None and any(p.startswith(directory + "/") for p in changed)
        )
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
                    [f"{directory}/**", f"crate:{name}", FEATURES, *extra],
                    name,
                )
            )
    return selected


def explicit_targets(crate: Path) -> set[Path]:
    """Cargo also accepts target paths outside the crate's usual source directories."""
    data = manifest.table(crate / "Cargo.toml")
    targets = [data.get("lib", {})]
    for kind in ("bin", "example", "test", "bench"):
        targets.extend(data.get(kind, []))
    sources = {crate / target["path"] for target in targets if "path" in target}
    build = data.get("package", {}).get("build")
    if isinstance(build, str):
        sources.add(crate / build)
    return sources


def checkout_base(
    root: Path, old: Path, base: str, core: dict[str, str | None]
) -> None:
    """Keep the complete module and registry trees, including unexpected entries."""
    git(root, "clone", "--quiet", "--shared", "--no-checkout", str(root), str(old))
    patterns = ["/modules/", "Cargo.toml", "/Cargo.lock", ".gitattributes"]
    if not core:
        # Only an isolated dependency edit runs Cargo's workspace graph comparison.
        patterns.extend(["/.cargo/", "/rust-toolchain", "/rust-toolchain.toml"])
        patterns.extend(f"**/{path}" for path in graph.TARGET_FILES)
        patterns.extend(
            f"**/{folder}/{glob}"
            for folder in graph.TARGET_DIRS
            for glob in graph.TARGET_GLOBS
        )
    git(old, "sparse-checkout", "set", "--no-cone", *patterns)
    git(old, "checkout", "--quiet", "--detach", base)

    extra: set[str] = set()
    for crate in graph.workspace_crates(old):
        relative = crate.relative_to(old).as_posix()
        if relative.startswith("modules/"):
            continue
        if core:
            # core_evidence checks file existence on both sides, including the old
            # name of a renamed file. A new path has no blob in the base.
            extra.update(
                path
                for path, blob in core.items()
                if blob is not None and path.startswith(f"{relative}/")
            )
        else:
            for target in explicit_targets(crate):
                extra.add(target.resolve().relative_to(old.resolve()).as_posix())
    if extra:
        # These are literal Git names, possibly containing wildcards or newlines.
        git_changes.git(
            old,
            "--literal-pathspecs",
            "checkout",
            "--ignore-skip-worktree-bits",
            "--pathspec-from-file=-",
            "--pathspec-file-nul",
            stdin="".join(f"{path}\0" for path in sorted(extra)),
        )


def verify(
    root: Path, base: str, changes: dict[str, str | None]
) -> boundary.Classification:
    """Run the boundary on the listing's own diff, so that Git scans the tree once."""
    changed = set(changes)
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
        return boundary.check(root, base=base, changes=changes)
    with tempfile.TemporaryDirectory(prefix="module-base-", dir=root.parent) as temp:
        old = Path(temp)
        core = {p: changes[p] for p in changed.difference(owned, {boundary.LOCK})}
        checkout_base(root, old, base, core)
        return boundary.check(root, old, base=base, changes=changes)


def listing(root: Path, stage: str) -> list[Listed]:
    changed = None
    before = None
    digest = ""
    restored: frozenset[str] = frozenset()
    items = manifest.discover(root / "modules")
    if stage == "gate":
        base = os.environ.get("IGNITE_BASE")
        if not base:
            raise Incomplete("missing IGNITE_BASE")
        # Staging can advance after the checkout was prepared. Compare both
        # the boundary and the locked packages from the same fork point.
        forks = git(root, "merge-base", "--all", base, "HEAD").splitlines()
        if len(forks) != 1:
            raise Incomplete("expected one common ancestor with staging")
        base = forks[0]
        diff = git_changes.changed_paths(root, base)
        changed = set(diff)
        verify(root, base, diff)
        head = git(root, "rev-parse", "HEAD").strip()
        digest = hashlib.sha256(f"{base}:{head}".encode()).hexdigest()
        if "Cargo.lock" in changed:
            before = graph.lock_packages(
                tomllib.loads(git(root, "show", f"{base}:Cargo.lock"))
            )
        if policy.PATH in changed:
            # Use the old policy's IDs without validating them against the new manifests.
            previous = json.loads(git(root, "show", f"{base}:{policy.PATH}"))
            current = policy.read(root, items)
            restored = frozenset(previous["switched_off"]) - set(
                current["switched_off"]
            )
    checks = [
        Listed(
            "module:boundary", ["modules/**", "Cargo.lock", policy.PATH], digest=digest
        )
    ]
    if items:
        lock = graph.lock_packages(manifest.table(root / "Cargo.lock"))
        checks.extend(select(root, items, changed, lock, before, restored))
    for entry in checks[1:]:
        entry.inputs.append(policy.PATH)
    return checks


def linted_together(
    root: Path,
    checks: list[str],
    runner: commands.Runner = commands.run_cargo,
    setup: commands.Setup | None = None,
) -> frozenset[str]:
    """The packages of `checks` whose Clippy batches passed."""
    roles = [
        (parts[1], parts[2])
        for parts in (check.split(":") for check in checks)
        if len(parts) == 4 and parts[0] == "module" and parts[3] in ("lint", "test")
    ]
    return commands.lint_together(root, roles, runner, setup)


def run(
    root: Path,
    check: str,
    linted: frozenset[str] = frozenset(),
    *,
    run_tests: bool = True,
    setup: commands.Setup | None = None,
) -> Result:
    """Run one check, optionally stopping after Clippy or reusing its verdict."""
    try:
        if check == "module:boundary":
            items = manifest.discover(root / "modules")
            policy.core_ids(root, items)
            boundary.registry_outputs(root, items)
        else:
            family, module_id, role, action = check.split(":")
            if family != "module" or action not in ("lint", "test"):
                raise Incomplete(f"unknown check {check}")
            package = manifest.package_name(module_id, role)
            if package not in linted:
                commands.check(
                    root,
                    module_id,
                    role_only=role,
                    run_tests=run_tests and action == "test",
                    setup=setup,
                )
            elif run_tests and action == "test":
                commands.test_role(root.resolve(), package, commands.run_cargo)
                print(f"{package}: Clippy and tests passed")
    except (Incomplete, OSError, subprocess.CalledProcessError, KeyError) as error:
        return Result(check, "incomplete", str(error))
    except ValueError as error:
        return Result(check, "fail", str(error))
    return Result(check, "pass")


def run_checks(root: Path, checks: list[str]) -> list[Result]:
    setup = commands.Setup(root)
    linted = linted_together(root, checks, setup=setup)
    results = [
        run(root, check, linted, run_tests=False, setup=setup) for check in checks
    ]
    # Individual Clippy retries have also finished. Cargo tests use the root target.
    if done := os.environ.get("IGNITE_OUTPUTS_DONE"):
        with Path(done).open("a", encoding="utf-8", newline="\n") as output:
            output.write("engine/target/clippy\n")

    pending: dict[int, tuple[str, str]] = {}
    for index, result in enumerate(results):
        if result.outcome == "pass" and result.check.endswith(":test"):
            _, module_id, role, _ = result.check.split(":")
            pending[index] = (module_id, role)

    tested = commands.test_together(root, list(pending.values()), setup=setup)
    for index, (module_id, role) in pending.items():
        package = manifest.package_name(module_id, role)
        if package in tested:
            print(f"{package}: Clippy and tests passed")
        else:
            results[index] = run(
                root, results[index].check, frozenset({package}), setup=setup
            )
    return results


# Ignite marks a scheduled sweep incomplete when its listing is empty. Emit this
# placeholder while every module is core; underscores are invalid module IDs.
EMPTY_OUTSIDE = f"{regressions.FAMILY}:_none"


def outside_listing(root: Path) -> list[Listed]:
    modules = manifest.discover(root / "modules")
    core = policy.core_ids(root, modules)
    checks = []
    if not modules:
        return [Listed(EMPTY_OUTSIDE, [policy.PATH])]
    lock = graph.lock_packages(manifest.table(root / "Cargo.lock"))
    for item in modules:
        if item.id in core:
            continue
        packages = [manifest.package_name(item.id, role) for role in item.roles]
        local = {
            key[0] for name in packages for key in closure(lock, name) if not key[2]
        }
        checks.append(
            Listed(
                regressions.check_name(item.id),
                [
                    f"modules/{item.id}/**",
                    *(f"crate:{name}" for name in packages),
                    FEATURES,
                    *(path for path, readers in READERS.items() if readers & local),
                ],
            )
        )
    if not checks:
        return [Listed(EMPTY_OUTSIDE, [policy.PATH])]
    return checks


def run_outside(
    root: Path, check: str, runner: commands.Runner = commands.run_cargo
) -> Result:
    if check == EMPTY_OUTSIDE:
        return Result(check, "pass")
    try:
        module_id = regressions.module_id(check)
    except ValueError as error:
        return Result(check, "incomplete", str(error))
    try:
        commands.test_module(root, module_id, runner)
    except commands.TestFailure as error:
        message = (
            f"{error}\nOutside module: {module_id}\n"
            f"Repair and run ignite test {check}. When verification passes, "
            f"run just module restore {module_id} if the module was switched off.\n"
            f"After 14 days of a pending regression, the scheduled policy ticket runs "
            f"just module switch-off {module_id}."
        )
        return Result(check, "fail", message)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        return Result(check, "incomplete", str(error))
    return Result(check, "pass")


def main(args: list[str]) -> int:
    match args:
        case ["list", ("module" | "module-outside") as family, stage]:
            try:
                checks = (
                    outside_listing(paths.REPO)
                    if family == regressions.FAMILY
                    else listing(paths.REPO, stage)
                )
                listed(checks)
            except (
                Incomplete,
                git_changes.GitFailed,
                KeyError,
                OSError,
                ValueError,
                subprocess.CalledProcessError,
            ) as error:
                print(f"module boundary: {error}", file=sys.stderr)
                return 2
            return 0
        case ["run", ("module" | "module-outside") as family, *names] if names:
            checks = [
                n if n.startswith(f"{family}:") else f"{family}:{n}" for n in names
            ]
            if family == regressions.FAMILY:
                results = [run_outside(paths.REPO, n) for n in checks]
            else:
                results = run_checks(paths.REPO, checks)
            report(results)
            return int(any(r.outcome != "pass" for r in results))
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
