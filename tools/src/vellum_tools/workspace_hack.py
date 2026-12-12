"""`workspace-hack`: writes `vellum_workspace_hack`'s manifest, which makes a build of any one
workspace package resolve every shared dependency with the whole workspace's features.

Cargo resolves features for the packages a command names, not for the whole workspace. So
`cargo test -p vellum_cards -p cards_1993` built serde without `rc`, serde_json without
`raw_value` and syn without `full`, which the whole workspace's build turns on for the Tauri
crates. Those units hash differently from the whole workspace's, so the subset compiled them
and every crate above them again. Ignite compares the two `cargo tree -e features` outputs
before it builds a subset of packages (`feature_differences` in
ignite/crates/ignite_daemon/src/build/cargo.rs), and when they differ it builds the whole
workspace instead: after a card edit, 35 crates' test binaries in 33-77 s.

`vellum_workspace_hack` depends on every external package whose features a package's own build
resolves differently, with the union of the features the whole workspace and the packages give
it. It lists them twice: as `[dependencies]` for the target side of the build and as
`[build-dependencies]` for the host side, which build scripts and proc macros use and which
Cargo resolves separately. Every workspace package names it as a dev-dependency, never a
normal one: the kernel, rules and card crates have no runtime dependencies, and the the client
workspace (client) depends on vellum_cli, whose normal dependencies it resolves with its
own versions. A plain build of the whole workspace still turns on what its tests do
(tools/tests/test_cli_build.py), because the hack crate is a workspace member. The reference
includes the iroh transport so its tests can run separately and share the other artifacts.
When a package is used on both sides, its features are shared too, so Cargo can reuse a
single artifact when both sides use the same compiler settings.
Cargo 1.98's `resolver.feature-unification = "workspace"` does the same, but needs nightly.

macOS and Windows each have their own pair of tables because `cargo tree` resolves for the
native platform. Regenerating the manifest replaces the native tables and preserves the other
platform's tables. The feature checks use the tables for the platform they run on.

Features of the workspace's own packages are not this crate's to fix: a package that the whole
workspace builds with a feature its own build lacks names itself or that package with the
feature among its dev-dependencies (the set crates turn on `scenarios`, for example). The
features that only the client's build turns on (`vellum_protocol/testing`,
`vellum_words/pseudo` and `vellum_table_session/iroh`) are turned on in the engine's builds by
`vellum_cli_main`'s dependencies, and in a build of a package alone by that package's
dev-dependencies. The hack crate names no workspace package, because every package depends on
it, and each build of one would then compile them.

The two workspaces compile each engine package and each third-party package they share, so the
hack crate of each also turns on every feature the other workspace's builds resolve for a
third-party package that it resolves too (`write`'s `other`).
tools/tests/test_workspace_hack.py fails when any package's features differ.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tomllib
from collections.abc import Mapping
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from . import paths

HACK = "vellum_workspace_hack"
MANIFEST: Path = paths.ENGINE / "crates" / HACK / "Cargo.toml"
CLIENT_HACK = "client_workspace_hack"
CLIENT_DIR: Path = paths.REPO / "client"
CLIENT_MANIFEST: Path = CLIENT_DIR / "crates" / CLIENT_HACK / "Cargo.toml"
NATIVE_TARGETS = {"darwin": "macos", "win32": "windows", "linux": "linux"}
PLATFORMS = ("macos", "windows", "linux")

HEADER_TEMPLATE = """# Written by `just workspace-hack` (tools/src/vellum_tools/workspace_hack.py), which says why
# this crate exists. Do not edit.

[package]
name = "{name}"
version = "0.1.0"
description = "Every shared dependency with the whole workspace's features, for builds of a subset"
edition.workspace = true
license.workspace = true
publish = false
build = "build.rs"

[lib]
path = "lib.rs"
test = false
doctest = false

[lints]
workspace = true
"""
HEADER: str = HEADER_TEMPLATE.format(name=HACK)
CLIENT_HEADER: str = HEADER_TEMPLATE.format(name=CLIENT_HACK)

# A `cargo tree --format '{p}|{f}'` line's package: a name and a version, and a source in
# parentheses for a workspace or git package.
PACKAGE: re.Pattern[str] = re.compile(r"^(\S+) v(\S+)(?: \((.*)\))?$")

# Each package can resolve independently for the host (build scripts and proc macros)
# and the target (libraries, tests and binaries).
PackageSide = tuple[str, str]
Features = dict[PackageSide, str]


def feature_tree(
    selection: list[str],
    *,
    tests: bool = True,
    update_lock: bool = False,
    workspace: Path = paths.ENGINE,
    target: str = "host-tuple",
) -> Features:
    """Read Cargo's resolved features for each package on each side of a build."""
    edges = "normal,build,dev" if tests else "normal,build"
    # Explicitly select the target so Cargo does not fold identical host
    # and target nodes together when it deduplicates the tree.
    out = subprocess.run(
        [
            "cargo",
            "tree",
            "--offline" if update_lock else "--locked",
            "--target",
            target,
            "-e",
            edges,
            "--charset",
            "ascii",
            "--format",
            "{p}|{f}",
            *selection,
        ],
        cwd=workspace,
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    return parse_feature_tree(out)


# The ASCII tree prints four characters per level, including the branch to each
# package. A dependency heading is indented to the depth of its parent package.
INDENT: re.Pattern[str] = re.compile(r"^(?:[|]   |    )*(?:[|`]-- )?")


def parse_feature_tree(tree: str) -> Features:
    found: Features = {}
    host: dict[int, bool] = {-1: False}
    build_edges: dict[int, bool] = {-1: False}
    for line in tree.splitlines():
        indent = INDENT.match(line)
        assert indent is not None
        depth = indent.end() // 4
        node = line[indent.end() :]
        if "|" not in node:
            build_edges[depth] = node == "[build-dependencies]"
            continue
        package, features = node.split("|", 1)
        proc_macro = package.endswith(" (proc-macro)")
        package = package.removesuffix(" (proc-macro)")
        host[depth] = proc_macro or host[depth - 1] or build_edges[depth - 1]
        build_edges[depth] = False
        side = "host" if host[depth] else "target"
        features = features.removesuffix(" (*)").strip()
        existing = found.get((side, package))
        if existing is None:
            found[(side, package)] = features
        elif existing != features:
            merged = sorted(
                {f for s in (existing, features) for f in s.split(",") if f}
            )
            found[(side, package)] = ",".join(merged)
    return found


def members(workspace_dir: Path = paths.ENGINE) -> list[str]:
    """The names of the packages of the workspace that Cargo uses in `workspace_dir`, read from
    their manifests. Its root manifest is the nearest `Cargo.toml` with a `[workspace]` table
    there or above: the client's is the checkout's, above `client/`. The reads are recorded in
    data/pytest-reads.json so an edit to any manifest reruns the feature checks."""
    root = next(
        directory
        for directory in (workspace_dir, *workspace_dir.parents)
        if "workspace" in tomllib.loads(_read_or_empty(directory / "Cargo.toml"))
    )
    workspace = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]
    names: list[str] = []
    for pattern in workspace["members"]:
        for directory in sorted(root.glob(pattern)):
            manifest_path = directory / "Cargo.toml"
            if manifest_path.is_file():
                names.append(
                    tomllib.loads(manifest_path.read_text())["package"]["name"]
                )
    return sorted(names)


def _read_or_empty(manifest: Path) -> str:
    return manifest.read_text() if manifest.is_file() else ""


# Each shared package's features in a build and in the whole workspace, by side.
Difference = dict[PackageSide, tuple[str, str]]


def compare(build: Features, whole: Features) -> Difference:
    return {
        key: (features, whole[key])
        for key, features in build.items()
        if key in whole and features != whole[key]
    }


def differences(
    *,
    update_lock: bool = False,
    workspace: Path = paths.ENGINE,
    target: str = "host-tuple",
) -> dict[str, Difference]:
    """Compare the resolved features of the workspace, the check's scope, and single-package
    test builds. Include iroh in the reference without making it a regular build root.
    """
    whole: Features = feature_tree(
        ["--workspace"], update_lock=update_lock, workspace=workspace, target=target
    )

    def differ(package: str) -> tuple[str, Difference]:
        return package, compare(
            feature_tree(["-p", package], workspace=workspace, target=target), whole
        )

    threads = int(os.environ.get("IGNITE_CORES") or os.cpu_count() or 1)
    with ThreadPoolExecutor(max(1, threads)) as pool:
        found = dict(pool.map(differ, members(workspace)))
    found["workspace host vs. target"] = {
        (side, package): (host, target_feats)
        for (side, package), host in whole.items()
        if side == "host"
        and (target_feats := whole.get(("target", package))) is not None
        and host != target_feats
    }
    if workspace == paths.ENGINE:
        found["workspace without iroh"] = compare(
            feature_tree(paths.BUILD_SCOPE, workspace=workspace, target=target), whole
        )
        found["workspace libraries without iroh"] = compare(
            feature_tree(
                paths.BUILD_SCOPE, tests=False, workspace=workspace, target=target
            ),
            whole,
        )
    return {package: diff for package, diff in found.items() if diff}


def external(package: str) -> tuple[str, str] | None:
    """A crates.io package's name and version, from its `{p}` text; None for a workspace or git
    package."""
    found = PACKAGE.match(package)
    if not found or found[3]:
        return None
    return found[1], found[2]


def table_header(target_os: str, kind: str) -> str:
    return f"\n[target.'cfg(target_os = \"{target_os}\")'.{kind}]\n"


def locked_versions(lock: Path) -> dict[str, int]:
    """How many versions of each crates.io package a lock file holds. A package with several
    gets keys that name the version in every platform's table, so a table written on one
    platform never names a package differently from another's (Cargo refuses one package
    under two names)."""
    counts: dict[str, set[str]] = {}
    for entry in tomllib.loads(lock.read_text(encoding="utf-8"))["package"]:
        if "source" in entry:
            counts.setdefault(entry["name"], set()).add(entry["version"])
    return {name: len(versions) for name, versions in counts.items()}


def dependency_key(
    name: str, version: str, locked: Mapping[str, int]
) -> tuple[str, str]:
    """The key a package has in a hack crate's tables, and the `package = ` rename it needs.
    A package with several versions in the lock file is named by the series of versions Cargo
    treats as compatible (`3` for 3.0.10, `0_22` for 0.22.1), so that a patch update changes no
    key, and a table written on another platform before it still names the package alike.
    """
    if locked.get(name, 1) <= 1:
        return name, ""
    numbers = re.split(r"[.+-]", version.split("+", 1)[0])
    major = int(numbers[0])
    series = str(major) if major else f"0_{numbers[1]}"
    return f"{name}_{series}", f'package = "{name}", '


# A line of a table: its key, an optional rename, and the version requirement.
TABLE_LINE: re.Pattern[str] = re.compile(
    r'^(?P<key>[\w-]+) = \{ (?:package = "(?P<package>[^"]+)", )?version = "(?P<version>[^"]+)"',
)


def rekey(tables: str, locked: Mapping[str, int]) -> str:
    """Name each package of tables that an earlier run wrote as `dependency_key` does now."""
    lines: list[str] = []
    for line in tables.splitlines(keepends=True):
        found = TABLE_LINE.match(line)
        if found:
            name = found["package"] or found["key"]
            key, rename = dependency_key(name, found["version"], locked)
            line = (
                f'{key} = {{ {rename}version = "{found["version"]}"'
                + line[found.end() :]
            )
        lines.append(line)
    return "".join(lines)


def dependency_tables(
    target_os: str,
    unions: Mapping[tuple[str, str], set[str]],
    locked: Mapping[str, int] | None = None,
) -> str:
    """List each package with its features, by name and version, for the host and target."""
    counts = locked or {}
    lines: list[str] = []
    for (name, version), features in sorted(unions.items()):
        requirement = version.split("+", 1)[0]
        key, rename = dependency_key(name, requirement, counts)
        listed = ", ".join(f'"{f}"' for f in sorted(features))
        lines.append(
            f'{key} = {{ {rename}version = "{requirement}", default-features = false,'
            f" features = [{listed}] }}"
        )
    body = "".join(f"{line}\n" for line in lines)
    return "".join(
        table_header(target_os, kind) + body
        for kind in ("dependencies", "build-dependencies")
    )


def manifest(
    previous: str,
    target_os: str,
    unions: Mapping[tuple[str, str], set[str]],
    *,
    header: str = HEADER,
    locked: Mapping[str, int] | None = None,
) -> str:
    """Replace one platform's tables and keep the other platforms' generated text."""
    positions: list[tuple[int, str]] = []
    for platform in PLATFORMS:
        idx = previous.find(table_header(platform, "dependencies"))
        if idx != -1:
            positions.append((idx, platform))
    positions.sort()
    tables: dict[str, str] = {platform: "" for platform in PLATFORMS}
    for i, (start, platform) in enumerate(positions):
        end = positions[i + 1][0] if i + 1 < len(positions) else len(previous)
        tables[platform] = rekey(previous[start:end], locked or {})
    tables[target_os] = dependency_tables(target_os, unions, locked)
    return header + "".join(tables[platform] for platform in PLATFORMS)


def write(
    target_os: str,
    *,
    workspace: Path = paths.ENGINE,
    manifest_path: Path = MANIFEST,
    header: str = HEADER,
    target: str = "host-tuple",
    other: Features | None = None,
) -> dict[str, Difference]:
    """Start with empty tables for `target_os`, then add differing crates.io features until they
    agree. Features only grow in each round, so the rounds end. Starting with empty tables
    drops packages and versions that no longer differ. Return any differences left.

    `other` is the other workspace's resolved features (`feature_tree`). Each crates.io package
    that this workspace resolves as well gets the union of both, because Cargo compiles a package
    once for both workspaces only when the features are equal."""
    previous = manifest_path.read_text(encoding="utf-8")
    lock = (CLIENT_DIR if workspace == CLIENT_DIR else paths.ENGINE) / "Cargo.lock"
    unions: dict[tuple[str, str], set[str]] = {}
    while True:
        manifest_path.write_text(
            manifest(
                previous,
                target_os,
                unions,
                header=header,
                locked=locked_versions(lock),
            ),
            encoding="utf-8",
            newline="\n",
        )
        # Let the first tree record the manifest's dependencies in Cargo.lock at
        # the versions it already holds. The other trees use that lockfile unchanged.
        found = differences(update_lock=True, workspace=workspace, target=target)
        grown = False
        for diff in found.values():
            for (_, package), (alone, whole) in diff.items():
                key = external(package)
                if key is None:
                    continue
                features = {
                    f for selection in (alone, whole) for f in selection.split(",") if f
                }
                if key not in unions or not features <= unions[key]:
                    unions.setdefault(key, set()).update(features)
                    grown = True
        if other:
            # The features this workspace's own whole-workspace build already gives each package
            # it shares with the other side; only what is missing needs the hack crate.
            own: dict[tuple[str, str], dict[str, set[str]]] = {}
            tree = feature_tree(
                ["--workspace"], update_lock=True, workspace=workspace, target=target
            )
            for (side, package), features in tree.items():
                if (key := external(package)) is not None:
                    own.setdefault(key, {}).setdefault(side, set()).update(
                        f for f in features.split(",") if f
                    )
            # The hack crate gives a package the same features on the host and the target.
            wanted_by_key: dict[tuple[str, str], set[str]] = {}
            for (_, package), features in other.items():
                if (key := external(package)) is not None and key in own:
                    wanted_by_key.setdefault(key, set()).update(
                        f for f in features.split(",") if f
                    )
            for key, wanted in wanted_by_key.items():
                if any(not wanted <= have for have in own[key].values()):
                    unions.setdefault(key, set()).update(wanted)
                    grown = True
        if not grown:
            return found


def describe(found: Mapping[str, Difference]) -> list[str]:
    """A line for each package that differs, for a person to read."""
    return [
        f"{package}: {dependency} has {side} features [{alone}], [{whole}] in the reference"
        for package, diff in sorted(found.items())
        for (side, dependency), (alone, whole) in sorted(diff.items())
    ]


def run(args: argparse.Namespace) -> int:
    del args
    target_os = NATIVE_TARGETS.get(sys.platform)
    if target_os is None:
        print("run `just workspace-hack` on macOS, Windows or Linux", file=sys.stderr)
        return 1
    # Each side's hack crate also turns on what the other side's builds resolve, and the other
    # side's tree then changes, so write each side again until neither manifest changes.
    left: dict[str, Difference] = {}
    client_left: dict[str, Difference] = {}
    before: tuple[str, str] | None = None
    for _ in range(8):
        left = write(target_os, other=client_features())
        client_left = write(
            target_os,
            workspace=CLIENT_DIR,
            manifest_path=CLIENT_MANIFEST,
            header=CLIENT_HEADER,
            other=feature_tree(["--workspace"], update_lock=True),
        )
        after = (MANIFEST.read_text(), CLIENT_MANIFEST.read_text())
        if after == before:
            break
        before = after
    for line in describe(left) + describe(client_left):
        print(line)
    if left or client_left:
        print(
            "a package that differs in a crates.io package lacks its workspace hack crate among"
            " its dev-dependencies; for a workspace package's own feature, name that package with"
            " the feature among the dev-dependencies of the package built alone",
            file=sys.stderr,
        )
    return 1 if (left or client_left) else 0


def client_features(target: str = "host-tuple") -> Features:
    """The features the client's shared build resolves (`SHARED_BUILD` in `ignite/client.py`), which
    builds no tests and so turns on no dev-dependency's features."""
    # Imported here so the manifest writer does not load Ignite's client module for other uses.
    from .ignite import client

    selection: list[str] = []
    words = iter(client.SHARED_BUILD)
    for word in words:
        if word in {"--features", "-F"}:
            selection += [word, next(words)]
        elif word == "--workspace":
            selection.append(word)
    return feature_tree(
        selection, tests=False, update_lock=True, workspace=CLIENT_DIR, target=target
    )


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    c = commands.add_parser(
        "workspace-hack",
        help="write vellum_workspace_hack's manifest from the workspace's feature trees",
    )
    c.set_defaults(func=run)
