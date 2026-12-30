"""Check a module against the actual base and proposed Cargo workspaces.

Both roots must be materialized. Cargo resolves optional and platform edges in
metadata, then reports the features and units of each selected build without
compiling it. Cache those facts, never the verdict about a pair of trees.
"""

from __future__ import annotations

import hashlib
import json
import os
import platform
import subprocess
import tempfile
from collections.abc import Callable, Iterator
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Any

from .. import cargo_units, paths, workspace_hack
from . import manifest

Row = dict[str, Any]
Package = tuple[str, str, str]  # name, version, source (empty for a path)
Lock = dict[Package, Row]
Units = dict[cargo_units.UnitKey, set[cargo_units.Settings]]
REVIEW_FILE = "data/module-rules-dependencies.toml"
REGISTRIES: set[str] = {manifest.package_name("registry", r) for r in manifest.ROLES}


@dataclass(frozen=True)
class Policy:
    targets: tuple[str, ...] = (
        *workspace_hack.TRIPLES.values(),
        "aarch64-apple-ios",
        "aarch64-linux-android",
    )
    features: tuple[str, ...] = ()
    # Each approval names an exact external package and its resolved features.
    reviewed: tuple[tuple[Package, tuple[str, ...]], ...] = ()
    assemblies: tuple[str, ...] = (
        "client/crates/vellum_app",
        "client/crates/vellum_client_cdylib",
    )


def reviews(root: Path) -> tuple[tuple[Package, tuple[str, ...]], ...]:
    path = root / REVIEW_FILE
    records = manifest.table(path).get("package", [])
    if not isinstance(records, list):
        raise ValueError(f"{path}: expected package records")
    approved: dict[Package, tuple[str, ...]] = {}
    for record in records:
        if not isinstance(record, dict) or record.keys() != {
            "name",
            "version",
            "source",
            "features",
        }:
            raise ValueError(
                f"{path}: a review requires name, version, source and features"
            )
        key = identity(record)
        if any(not isinstance(value, str) or not value for value in key):
            raise ValueError(f"{path}: invalid package identity {key}")
        features = manifest.strings(record, "features", path)
        if key in approved or len(features) != len(set(features)):
            raise ValueError(f"{path}: duplicate package or feature in {key}")
        approved[key] = tuple(sorted(features))
    return tuple(sorted(approved.items()))


@dataclass
class Graph:
    metadata: Row
    trees: dict[str, workspace_hack.Features]
    units: dict[str, list[cargo_units.Unit]]


Reader = Callable[[Path, Policy], Graph]


def read_metadata(root: Path) -> Row:
    return json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--format-version=1", "--locked", "--all-features"],
            cwd=root,
        )
    )


def read_graph(root: Path, policy: Policy) -> Graph:
    metadata = read_metadata(root)
    selection = ["--workspace"]
    if policy.features:
        selection.extend(["--features", ",".join(policy.features)])
    trees: dict[str, workspace_hack.Features] = {}
    units: dict[str, list[cargo_units.Unit]] = {}
    for target in policy.targets:
        trees[target] = workspace_hack.feature_tree(
            selection, workspace=root, target=target
        )
        units[target] = cargo_units.unit_graph(
            [
                "cargo",
                "build",
                "--locked",
                "--profile",
                "test",
                "--all-targets",
                "--target",
                target,
                *selection,
            ],
            root,
        )
    return Graph(metadata, trees, units)


def identity(row: Row) -> Package:
    return row["name"], row["version"], row.get("source") or ""


def lock_packages(data: Row) -> Lock:
    """Resolve Cargo's abbreviated dependency names before comparing entries.

    Adding a second version can make Cargo qualify an existing name even
    though the package it refers to has not changed.
    """
    rows = {identity(p): p for p in data["package"]}
    if not rows or len(rows) != len(data["package"]):
        raise ValueError("empty or duplicate Cargo.lock entries")
    names: dict[str, list[Package]] = {}
    for key in rows:
        name, version, source = key
        for spelling in (name, f"{name} {version}", f"{name} {version} ({source})"):
            names.setdefault(spelling, []).append(key)
    result: Lock = {}
    for key, row in rows.items():
        deps: list[Package] = []
        for ref in row.get("dependencies", []):
            matches = names.get(ref, [])
            if len(matches) != 1:
                raise ValueError(f"unresolved Cargo.lock reference {ref!r}")
            deps.append(matches[0])
        result[key] = dict(row, dependencies=sorted(deps))
    return result


def reachable(lock: Lock, roots: set[Package]) -> set[Package]:
    found: set[Package] = set()
    todo = list(roots)
    while todo:
        key = todo.pop()
        if key not in found:
            found.add(key)
            todo.extend(lock[key]["dependencies"])
    return found


def protected(lock: Lock, module_id: str) -> Lock:
    """Remove just this module, its registration and its private dependencies."""
    names = {manifest.package_name(module_id, role) for role in manifest.ROLES}
    owned = {k for k in lock if not k[2] and k[0] in names}
    rest = dict(lock)
    for key, row in lock.items():
        if not key[2] and key[0] in REGISTRIES:
            deps = [d for d in row["dependencies"] if d not in owned]
            rest[key] = dict(row, dependencies=deps)
    other = {k for k in lock if not k[2]} - owned
    private = reachable(lock, owned) - reachable(rest, other)
    return {k: row for k, row in rest.items() if k not in private}


def local_path(root: Path, package: Row) -> str:
    path = Path(package["manifest_path"]).resolve()
    directory = path.parent.relative_to(root).as_posix()
    name = package["name"]
    if path.name != "Cargo.toml" or not path.is_file():
        raise ValueError(f"{name}: missing Cargo manifest at {path}")
    if directory.startswith("modules/"):
        parts = directory.split("/")
        if (
            len(parts) != 3
            or parts[2] not in manifest.ROLES
            or name != manifest.package_name(parts[1], parts[2])
        ):
            raise ValueError(f"{name}: unexpected module path {directory}")
    elif name != path.parent.name or not directory.startswith(("engine/", "client/")):
        raise ValueError(f"{name}: unexpected workspace path {directory}")
    return directory


def check_local(owner: str, dest: str, kind: str | None, policy: Policy) -> None:
    """Use canonical directories, independently of the import or dependency key."""
    if owner in policy.assemblies and kind is None:
        if dest.startswith("modules/registry/"):
            return
        # The recovery smoke wraps the production assembly in a test-profile cdylib.
        if (
            owner == "client/crates/vellum_client_cdylib"
            and dest == "client/crates/vellum_app"
        ):
            return
    if dest in policy.assemblies:
        raise ValueError(f"{owner}: dependency on final assembly {dest}")
    if owner.startswith("modules/"):
        _, module_id, role = owner.split("/")
        api = "vellum_module" if role == "rules" else "vellum_module_client"
        if kind is None and dest == manifest.API_PATHS[api]:
            return
        if module_id == "registry":
            if role == "rules" and kind == "build" and dest == manifest.BUILD_PATH:
                return
            if (
                kind is None
                and dest.startswith("modules/")
                and dest.endswith("/" + role)
            ):
                return
        elif kind == "build" and dest == manifest.BUILD_PATH:
            return
        elif kind == "dev" and dest in (
            manifest.API_PATHS[api],
            manifest.API_PATHS[api + "_testing"],
        ):
            return
    elif owner and not dest.startswith("modules/"):
        return
    raise ValueError(
        f"{owner or 'external package'}: prohibited {kind or 'normal'} dependency on {dest}"
    )


def check_metadata(root: Path, metadata: Row, lock: Lock, policy: Policy) -> None:
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    local = {i: local_path(root, p) for i, p in packages.items() if p["source"] is None}
    if (
        not local
        or set(local) != set(metadata["workspace_members"])
        or nodes.keys() != packages.keys()
        or {identity(p) for p in packages.values()} != lock.keys()
        or len(packages) != len(lock)
    ):
        raise ValueError("incomplete locked Cargo resolution")
    by_path = {root / path: i for i, path in local.items()}
    for pkg_id, node in nodes.items():
        owner = local.get(pkg_id, "")
        registry = owner.startswith("modules/registry/")
        # Metadata declarations include inactive and inherited path dependencies.
        # Resolve every one as well as the actual edges, including aliases.
        for dep in packages[pkg_id]["dependencies"]:
            if "path" in dep:
                dest_id = by_path.get(Path(dep["path"]).resolve())
                if dest_id is None or packages[dest_id]["name"] != dep["name"]:
                    raise ValueError(
                        f"{owner}: unexpected local dependency {dep['name']}"
                    )
                check_local(owner, local[dest_id], dep["kind"], policy)
        resolved: set[Package] = set()
        for edge in node["deps"]:
            child = edge["pkg"]
            if child not in packages or not edge["dep_kinds"]:
                raise ValueError(f"{owner}: incomplete resolved dependency")
            resolved.add(identity(packages[child]))
            if child in local:
                for info in edge["dep_kinds"]:
                    check_local(owner, local[child], info["kind"], policy)
            elif registry:
                raise ValueError(f"{owner}: unexpected registry dependency")
        key = identity(packages[pkg_id])
        if resolved != set(lock[key]["dependencies"]):
            raise ValueError(f"{key[0]}: incomplete locked dependencies")

    check_rules_reviews(root, metadata, lock, policy)


def check_rules_reviews(
    root: Path,
    metadata: Row,
    lock: Lock,
    policy: Policy,
    *,
    module_id: str | None = None,
) -> None:
    """Match external rules dependencies and their closure to reviewed Cargo facts."""
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    reviewed_features = dict(policy.reviewed)
    reviewed = {
        identity(p)
        for i, p in packages.items()
        if p["source"] is not None
        and reviewed_features.get(identity(p)) == tuple(sorted(nodes[i]["features"]))
    }
    for pkg_id, package in packages.items():
        if package["source"] is not None or package["name"] in REGISTRIES:
            continue
        directory = Path(package["manifest_path"]).parent.relative_to(root)
        if len(directory.parts) != 3 or directory.parts[0::2] != ("modules", "rules"):
            continue
        if module_id is not None and directory.parts[1] != module_id:
            continue
        planned = {identity(packages[edge["pkg"]]) for edge in nodes[pkg_id]["deps"]}
        if planned != set(lock[identity(package)]["dependencies"]):
            raise ValueError(f"{directory}: incomplete locked dependencies")
        for direct in sorted(key for key in planned if key[2]):
            missing = reachable(lock, {direct}) - reviewed
            if missing:
                key = direct if direct in missing else min(missing)
                raise ValueError(f"{directory}: unreviewed rules dependency {key}")


# The base checkout and the graph cache must see the same implicit Cargo targets.
TARGET_FILES = ("build.rs", "src/main.rs", "src/lib.rs")
TARGET_DIRS = ("src/bin", "tests", "examples", "benches")
TARGET_GLOBS = ("*.rs", "*/main.rs")


def workspace_crates(root: Path) -> Iterator[Path]:
    members = manifest.table(root / "Cargo.toml")["workspace"]["members"]
    for pattern in members:
        for crate in root.glob(pattern):
            if (crate / "Cargo.toml").is_file():
                yield crate


def cache_key(root: Path, policy: Policy) -> str:
    """Hash workspace inputs and Cargo's implicit target names, never Rust bodies."""
    home = Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo")
    digest = hashlib.sha256()
    settings = {
        "schema": 2,
        "api_paths": manifest.API_PATHS,
        "host": (platform.system(), platform.machine()),
        "policy": asdict(policy),
        "environment": {
            k: v
            for k, v in os.environ.items()
            if k.startswith(("CARGO_PROFILE_", "CARGO_TARGET_", "CARGO_BUILD_", "RUST"))
        },
    }
    digest.update(json.dumps(settings, sort_keys=True).encode())
    inputs = ["Cargo.toml", "Cargo.lock"]
    inputs.extend(
        name
        for name in ("rust-toolchain", "rust-toolchain.toml")
        if (root / name).is_file()
    )
    for directory in (root, *root.parents):
        for name in ("config", "config.toml"):
            config = directory / ".cargo" / name
            if config.is_file():
                inputs.append(os.path.relpath(config, root))
    for name in ("config", "config.toml"):
        if (home / name).is_file():
            digest.update((home / name).read_bytes())
    for crate in workspace_crates(root):
        inputs.append((crate / "Cargo.toml").relative_to(root).as_posix())
        for target in TARGET_FILES:
            if (crate / target).is_file():
                inputs.append((crate / target).relative_to(root).as_posix())
        for folder in TARGET_DIRS:
            for glob in TARGET_GLOBS:
                for path in (crate / folder).glob(glob):
                    inputs.append(path.relative_to(root).as_posix())
    for path in sorted(inputs):
        digest.update(json.dumps(path).encode())
        if not path.endswith(".rs"):
            digest.update(hashlib.sha256((root / path).read_bytes()).digest())
    return digest.hexdigest()


@dataclass
class Build:
    features: workspace_hack.Features
    units: Units

    def encode(self) -> Row:
        return {
            "features": list(self.features.items()),
            "units": [(key, sorted(values)) for key, values in self.units.items()],
        }

    @staticmethod
    def decode(data: Row) -> Build:
        return Build(
            {(side, name): value for (side, name), value in data["features"]},
            {tuple(key): {tuple(row) for row in rows} for key, rows in data["units"]},
        )


def builds(
    root: Path, lock: Lock, policy: Policy, cache: Path, reader: Reader
) -> dict[str, Build]:
    key = cache_key(root, policy)
    path = cache / f"{key}.json"
    if path.is_file():
        try:
            record = json.loads(path.read_bytes())
            if record["key"] == key:
                saved = {t: Build.decode(record["builds"][t]) for t in policy.targets}
                if all(b.features and b.units for b in saved.values()):
                    return saved
        except (KeyError, TypeError, ValueError):
            pass

    graph = reader(root, policy)
    check_metadata(root, graph.metadata, lock, policy)
    result: dict[str, Build] = {}
    for target in policy.targets:
        if not graph.trees.get(target) or not graph.units.get(target):
            raise ValueError(f"{target}: incomplete feature or unit graph")
        # Cargo tree prints absolute paths for local packages. Two worktrees
        # with the same relative package must compare equal.
        features = {
            (side, package.replace(f"({root}{os.sep}", "(")): value
            for (side, package), value in graph.trees[target].items()
        }
        result[target] = Build(features, cargo_units.all_units(graph.units[target]))
    if key != cache_key(root, policy):
        raise ValueError("Cargo resolution inputs changed during the check")
    cache.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=cache, delete=False, mode="w") as out:
        json.dump(
            {"key": key, "builds": {t: b.encode() for t, b in result.items()}}, out
        )
    Path(out.name).replace(path)
    return result


def compare_builds(
    before: Build, after: Build, shared: set[Package], target: str
) -> None:
    packages: set[tuple[str, str]] = {(n, v) for n, v, _ in shared}
    identities: set[str] = {
        f"{n} {v}" if s.startswith("registry+") else n for n, v, s in shared
    }

    def core_features(build: Build) -> workspace_hack.Features:
        result: workspace_hack.Features = {}
        for key, value in build.features.items():
            match = workspace_hack.PACKAGE.fullmatch(key[1])
            if not match:
                raise ValueError(f"{target}: unknown Cargo package {key[1]}")
            if (match[1], match[2]) in packages:
                result[key] = value
        return result

    def core_units(build: Build) -> Units:
        return {k: v for k, v in build.units.items() if k[0] in identities}

    left, right = core_features(before), core_features(after)
    # Both comparison helpers examine intersections. Also catch a unit that
    # moved between host and target, disappeared or appeared for a core crate.
    for side, package in sorted(left.keys() ^ right.keys()):
        raise ValueError(f"{target}: changed {side} feature set for {package}")
    for (side, package), (old, new) in workspace_hack.compare(left, right).items():
        raise ValueError(
            f"{target}: {side} features changed for {package}: {old!r} to {new!r}"
        )
    old_units, new_units = core_units(before), core_units(after)
    for key in sorted(old_units.keys() ^ new_units.keys(), key=str):
        raise ValueError(f"{target}: changed core unit {key}")
    if not left or not old_units:
        raise ValueError(f"{target}: missing core features or units")
    differences = cargo_units.differences(old_units, new_units, ("base", "proposed"))
    if differences:
        raise ValueError(f"{target}: changed build unit: {differences[0]}")


def check_lock(old: Row, new: Row, module_id: str) -> tuple[Lock, Lock]:
    left, right = lock_packages(old), lock_packages(new)
    core = protected(left, module_id)
    other = protected(right, module_id)
    if "version" not in old or "version" not in new:
        raise ValueError("missing Cargo.lock version")
    old_metadata = {key: value for key, value in old.items() if key != "package"}
    new_metadata = {key: value for key, value in new.items() if key != "package"}
    if old_metadata != new_metadata or core != other:
        changed = sorted(
            k[0] for k in core.keys() | other.keys() if core.get(k) != other.get(k)
        )
        raise ValueError(
            f"unrelated Cargo.lock changes: {', '.join(changed) or 'metadata'}"
        )
    for key in left.keys() & right.keys():
        if left[key].get("checksum") != right[key].get("checksum"):
            raise ValueError(f"unrelated Cargo.lock checksum change for {key[0]}")
    return left, right


def check(
    base: Path,
    proposed: Path,
    module_id: str,
    *,
    policy: Policy = Policy(),
    cache: Path | None = None,
    reader: Reader = read_graph,
) -> None:
    """Raise ValueError for a boundary violation. Missing Cargo inputs fail closed."""
    manifest.validate_id(module_id, proposed)
    if not policy.targets:
        raise ValueError("no Cargo targets to check")
    base, proposed = base.resolve(), proposed.resolve()
    if cache is None:
        cache = paths.cache_root() / "module-graph"
    old = manifest.table(base / "Cargo.lock")
    new = manifest.table(proposed / "Cargo.lock")
    left, right = check_lock(old, new, module_id)
    before = builds(base, left, policy, cache, reader)
    after = builds(proposed, right, policy, cache, reader)
    for target in policy.targets:
        compare_builds(
            before[target], after[target], set(protected(left, module_id)), target
        )
