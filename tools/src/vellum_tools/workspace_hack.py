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

The repository is one workspace with two sides, the engine's packages under `engine/` and the
client's under `client/`, and each side has a hack crate: `vellum_workspace_hack` for the
engine's and `client_workspace_hack` for the client's. A hack crate depends on every external
package whose features a build of that side (a package alone, the side's whole selection, the
CLI build or the client's shared build) resolves differently from the whole workspace, with the
union of the features the whole workspace and those builds give it. So every build of either
side resolves each third-party package as the whole workspace does, and the engine's and the
client's builds compile each package they share once, into the build directory they share.
A hack crate lists only packages its side resolves anyway, so it adds no dependency to that
side's builds. It lists them twice: as `[dependencies]` for the target side of the build and as
`[build-dependencies]` for the host side, which build scripts and proc macros use and which
Cargo resolves separately. Every package names its side's hack crate as a dev-dependency, never
a normal one: the kernel, rules and card crates have no runtime dependencies. A plain build of a
side still turns on what its tests do (tools/tests/test_cli_build.py), because the hack crate is
a member that the build selects. The reference includes the iroh transport so its tests can run
separately and share the other artifacts. When a package is used on both the host and the target, its
features are made the same too, so Cargo can reuse a single artifact when both use the same
compiler settings.
Cargo 1.101's `resolver.feature-unification = "workspace"` does the same, but needs nightly.

macOS, Windows and Linux each have their own pair of tables because `cargo tree` resolves for
one platform. `just workspace-hack` writes all of them from any machine: for a platform other than
its own, it gives Cargo a `rustc` that claims that platform as its host (`rustc_host`), since
`--target` alone leaves build scripts and proc macros resolved for the real host. The feature
checks use the tables for the platform they run on.

Features of the workspace's own packages are not this crate's to fix: a package that the whole
workspace builds with a feature its own build lacks names itself or that package with the
feature among its dev-dependencies (the set crates turn on `scenarios`, for example). The
features that only the client's build turns on (`vellum_protocol/testing`,
and `vellum_words/pseudo`) are turned on in the engine's builds by
`vellum_cli_main`'s dependencies, and in a build of a package alone by that package's
dev-dependencies. The hack crate names no workspace package, because every package depends on
it, and each build of one would then compile them.

tools/tests/test_workspace_hack.py fails when any package's features differ.
"""

from __future__ import annotations

import argparse
import os
import re
import shlex
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Iterator, Mapping
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from pathlib import Path

from . import paths, rustc_host
from . import workspace as workspace_

HACK = "vellum_workspace_hack"
MANIFEST: Path = paths.ENGINE / "crates" / HACK / "Cargo.toml"
CLIENT_HACK = "client_workspace_hack"
CLIENT_DIR: Path = paths.CLIENT
CLIENT_MANIFEST: Path = CLIENT_DIR / "crates" / CLIENT_HACK / "Cargo.toml"
NATIVE_TARGETS = {"darwin": "macos", "win32": "windows", "linux": "linux"}
PLATFORMS = ("macos", "windows", "linux")
# The host whose resolution writes each platform's tables on a machine of another platform.
TRIPLES = {
    "macos": "aarch64-apple-darwin",
    "windows": "x86_64-pc-windows-msvc",
    "linux": "x86_64-unknown-linux-gnu",
}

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
bench = false
doctest = false

# No code here uses a dependency, by design, so Cargo would warn about every one. A package that
# inherits the workspace's lints cannot set one of its own.
[lints.cargo]
unused_dependencies = "allow"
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


def module_test_features(
    package: str, *, workspace: Path = paths.ENGINE, target: str = "host-tuple"
) -> Features:
    """Resolve a module as a test root, including its test helper's dev edges."""
    return feature_tree(["-p", package], workspace=workspace, target=target)


@contextmanager
def as_host(platform: str) -> Iterator[str]:
    """Make every Cargo command run inside this block resolve as on a `platform` machine, and
    give the `--target` for it. The real host needs no stand-in.
    """
    if NATIVE_TARGETS.get(sys.platform) == platform:
        yield "host-tuple"
        return
    windows = sys.platform == "win32"
    with tempfile.TemporaryDirectory() as directory:
        launcher = Path(directory) / ("rustc.cmd" if windows else "rustc")
        command = [sys.executable, "-I", rustc_host.__file__]
        launcher.write_text(
            (
                f"@{subprocess.list2cmdline(command)} %*\n"
                if windows
                else f'#!/bin/sh\nexec {shlex.join(command)} "$@"\n'
            ),
            encoding="utf-8",
        )
        launcher.chmod(0o755)
        changed = {
            "RUSTC": str(launcher),
            rustc_host.RUSTC_VARIABLE: os.environ.get("RUSTC", "rustc"),
            rustc_host.HOST_VARIABLE: TRIPLES[platform],
            # Cargo would otherwise record the false `rustc -vV` in the build directory.
            "CARGO_CACHE_RUSTC_INFO": "0",
        }
        previous = {name: os.environ.get(name) for name in changed}
        os.environ.update(changed)
        try:
            # `host-tuple` resolved wrong tables under the stand-in, so name the triple.
            yield TRIPLES[platform]
        finally:
            for name, value in previous.items():
                if value is None:
                    del os.environ[name]
                else:
                    os.environ[name] = value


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


def members(side: Path = paths.ENGINE) -> list[str]:
    """The names of the workspace's packages under `side`, read from the root manifest's
    member paths. The shared unit tests check these names against the package manifests.
    """
    return list(workspace_.side_packages(side))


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
    """Compare the resolved features of the builds of one side of the workspace, `workspace`
    (`paths.ENGINE` or `CLIENT_DIR`), with the core workspace's: each of its packages alone,
    the side's whole selection, and the side's own builds (the engine's test scope and libraries
    without iroh, the client's shared build). The reference includes iroh without making it a
    regular build root. Modules and final apps are outside the reference.
    """
    whole: Features = feature_tree(
        workspace_.core_scope(workspace.parent), update_lock=update_lock, target=target
    )

    def differ(package: str) -> tuple[str, Difference]:
        return package, compare(feature_tree(["-p", package], target=target), whole)

    threads = int(os.environ.get("IGNITE_CORES") or os.cpu_count() or 1)
    with ThreadPoolExecutor(max(1, threads)) as pool:
        found = dict(pool.map(differ, members(workspace)))
    side = feature_tree(workspace_.side_scope(workspace), target=target)
    found["side"] = compare(side, whole)
    # The hack crate gives a package the same features on the host and the target. Only a
    # package this side resolves is its hack crate's to list.
    found["workspace host vs. target"] = {
        (kind, package): (host, target_feats)
        for (kind, package), host in whole.items()
        if kind == "host"
        and (target_feats := whole.get(("target", package))) is not None
        and host != target_feats
        and (("host", package) in side or ("target", package) in side)
    }
    if workspace == paths.ENGINE:
        found["workspace without iroh"] = compare(
            feature_tree(workspace_.build_scope(), target=target), whole
        )
        found["workspace libraries without iroh"] = compare(
            feature_tree(workspace_.build_scope(), tests=False, target=target), whole
        )
    else:
        found["shared build"] = compare(client_features(target, core_only=True), whole)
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
) -> dict[str, Difference]:
    """Start with empty tables for `target_os` in the hack crate of one side, `workspace`, then
    add the crates.io features its builds lack until they agree with the whole workspace's.
    Features only grow in each round, so the rounds end. Starting with empty tables drops
    packages and versions that no longer differ. Return any differences left."""
    previous = manifest_path.read_text(encoding="utf-8")
    unions: dict[tuple[str, str], set[str]] = {}
    while True:
        manifest_path.write_text(
            manifest(
                previous,
                target_os,
                unions,
                header=header,
                locked=locked_versions(paths.LOCK),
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
    # Cargo's offline trees need every platform's packages downloaded, not only this one's.
    subprocess.run(["cargo", "fetch"], cwd=paths.ENGINE, check=True)
    # Each side's hack crate changes what the whole workspace resolves, which is the other side's
    # reference, so write each side again until neither manifest changes.
    left: dict[str, list[str]] = {}
    before: tuple[str, str] | None = None
    for _ in range(8):
        for platform in PLATFORMS:
            with as_host(platform) as target:
                engine = write(platform, target=target)
                client = write(
                    platform,
                    workspace=CLIENT_DIR,
                    manifest_path=CLIENT_MANIFEST,
                    header=CLIENT_HEADER,
                    target=target,
                )
            left[platform] = describe(engine) + describe(client)
        after = (MANIFEST.read_text(), CLIENT_MANIFEST.read_text())
        if after == before:
            break
        before = after
    for platform, lines in left.items():
        for line in lines:
            print(f"{platform}: {line}")
    if any(left.values()):
        print(
            "a package that differs in a crates.io package lacks its side's hack crate among"
            " its dev-dependencies; for a workspace package's own feature, name that package with"
            " the feature among the dev-dependencies of the package built alone",
            file=sys.stderr,
        )
        return 1
    return 0


def client_features(target: str = "host-tuple", *, core_only: bool = False) -> Features:
    """The features the client's shared build resolves (`shared_build` in `ignite/client_build.py`), which
    builds no tests and so turns on no dev-dependency's features."""
    # Imported here so the manifest writer does not load Ignite's client module for other uses.
    from .ignite import client_build

    selection = workspace_.side_scope(CLIENT_DIR) if core_only else []
    words = iter(client_build.shared_build())
    for word in words:
        if word in {"--features", "-F"}:
            selection += [word, next(words)]
        elif word == "--exclude":
            package = next(words)
            if not core_only:
                selection += [word, package]
        elif word == "--workspace" and not core_only:
            selection.append(word)
    return feature_tree(selection, tests=False, update_lock=True, target=target)


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    c = commands.add_parser(
        "workspace-hack",
        help="write vellum_workspace_hack's manifest from the workspace's feature trees",
    )
    c.set_defaults(func=run)
