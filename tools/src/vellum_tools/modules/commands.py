"""Run a module's contributor checks and preserve supplied save fixtures."""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import tempfile
from collections import defaultdict
from collections.abc import Callable
from functools import cache
from pathlib import Path

from .. import git_changes
from ..ignite import rust
from . import graph, manifest, saves, uncapped

Runner = Callable[[list[str], Path, dict[str, str]], subprocess.CompletedProcess[str]]
# Selecting this package gives third-party crates the features that the engine's own builds use.
# Without it, Cargo compiled `vellum_kernel` and everything below it a second time for a module.
FEATURES: tuple[str, ...] = ("-p", "vellum_workspace_hack")
TEST_RESULT: re.Pattern[str] = re.compile(
    r"^test result: ok\. \d+ passed;", re.MULTILINE
)


def run_cargo(
    command: list[str], root: Path, env: dict[str, str]
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=root, env=env, capture_output=True, text=True)


def validate(root: Path, module_id: str) -> manifest.Module:
    modules = root / "modules"
    manifest.validate_id(module_id, modules)
    return manifest.validate_module(
        modules / module_id, manifest.read_workspace(modules)
    )


class Setup:
    """The reads that the roles of one invocation share. Only a success is kept, so a failure is
    read again and reported for every role that meets it. Make a new one for each invocation,
    because a manifest can change between two."""

    def __init__(self, root: Path) -> None:
        root = root.resolve()
        self.root: Path = root
        modules = root / "modules"
        workspace = cache(lambda: manifest.read_workspace(modules))
        self.module: Callable[[str], manifest.Module] = cache(
            lambda module_id: manifest.validate_module(
                modules / manifest.validate_id(module_id, modules), workspace()
            )
        )
        self.history: Callable[[str], object] = cache(
            lambda module_id: saves.history(modules / module_id)
        )
        self.shape: Callable[[Path], str | None] = cache(dependency_shape)
        self.lock: Callable[[], graph.Lock] = cache(
            lambda: graph.lock_packages(manifest.table(root / "Cargo.lock"))
        )
        self.policy: Callable[[], graph.Policy] = cache(
            lambda: graph.Policy(reviewed=graph.reviews(root))
        )
        self.metadata: Callable[[], graph.Row] = cache(
            lambda: graph.read_metadata(root)
        )


def review_rules_dependencies(setup: Setup, module_id: str, package: str) -> None:
    lock = setup.lock()
    keys = [key for key in lock if key[0] == package and not key[2]]
    if len(keys) != 1:
        raise ValueError(f"{package}: expected one local package in Cargo.lock")
    if any(child[2] for child in lock[keys[0]]["dependencies"]):
        policy = setup.policy()
        graph.check_rules_reviews(
            setup.root, setup.metadata(), lock, policy, module_id=module_id
        )


def lint_reported(output: str, crate: Path) -> bool:
    artifact = False
    finished = False
    for line in output.splitlines():
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact":
            if message.get("manifest_path") == str(crate / "Cargo.toml"):
                artifact = True
        if message.get("reason") == "build-finished":
            finished = message.get("success") is True
    return artifact and finished


def lint_command(
    root: Path, package: str, config: Path
) -> tuple[list[str], Path, dict[str, str]]:
    """The Clippy command for one module crate, its directory and its environment."""
    env = dict(os.environ)
    selection = [
        "--all-features",
        "--message-format=json-render-diagnostics",
        "-p",
        package,
    ]
    if sys.platform == "win32":
        # Windows cannot start a Python script as a compiler wrapper, and a batch file refuses
        # long compiler commands. Check the crate and its dependencies in a build of their own.
        env["CLIPPY_CONF_DIR"] = str(config)
        command = ["cargo", "clippy", "--locked", "--all-targets", "--no-deps"]
        return [*command, *selection], root, env
    # Clippy finds `modules/clippy.toml` in the directories above the crate, and a module may not
    # hold a configuration of its own (`manifest.validate_tree`). Clippy records this variable for
    # every crate it lints, so setting it would check the engine again under the modules' rules.
    env.pop("CLIPPY_CONF_DIR", None)
    env[uncapped.PACKAGE] = package
    env[uncapped.NEXT] = env.get("RUSTC_WRAPPER", "")
    env["RUSTC_WRAPPER"] = uncapped.__file__
    # Run where the engine's Clippy runs, since its target directory is relative to `engine/`.
    return [*rust.clippy_command(FEATURES), *selection], root / "engine", env


class TestFailure(ValueError):
    """Cargo ran a test and reported an assertion failure."""


def test_command(packages: list[str]) -> list[str]:
    return ["cargo", "test", *FEATURES, "--locked", "--all-features"] + [
        arg for package in packages for arg in ("-p", package)
    ]


def test_role(root: Path, package: str, runner: Runner) -> None:
    tests = runner(test_command([package]), root, dict(os.environ))
    if tests.returncode:
        error = f"{package}: tests failed\n{tests.stderr}\n{tests.stdout}"
        if re.search(r"^test result: FAILED\.", tests.stdout, re.MULTILINE):
            raise TestFailure(error)
        raise ValueError(error)
    if not TEST_RESULT.search(tests.stdout):
        raise ValueError(f"{package}: Cargo reported no test results")


def test_module(root: Path, module_id: str, runner: Runner = run_cargo) -> None:
    module = validate(root, module_id)
    for role in module.roles:
        package = manifest.package_name(module_id, role)
        test_role(root, package, runner)


def prepare(setup: Setup, module_id: str, role_only: str | None) -> tuple[str, ...]:
    """Validate everything about a module that must hold before its code compiles, and return
    the roles to check."""
    module = setup.module(module_id)
    if role_only is not None and role_only not in module.roles:
        raise ValueError(f"{module_id}: no {role_only} crate")
    roles = (role_only,) if role_only is not None else module.roles
    if "rules" in roles:
        config = setup.root / "modules" / "clippy.toml"
        if not config.is_file():
            raise ValueError(f"{config}: missing rules Clippy configuration")
        review_rules_dependencies(
            setup, module_id, manifest.package_name(module_id, "rules")
        )
    return roles


def dependency_shape(crate: Path) -> str | None:
    """Compare dependencies only for crates with no explicit features or target conditions."""
    path = crate / "Cargo.toml"
    data = manifest.table(path)
    if "features" in data or "target" in data:
        return None
    return json.dumps(manifest.dependency_tables(data, path), sort_keys=True)


def compatible_groups(
    setup: Setup, roles: list[tuple[str, str]]
) -> list[list[tuple[str, str]]]:
    """Find roles Cargo can select together without changing their dependency features."""
    modules = setup.root / "modules"
    groups: dict[str, list[tuple[str, str]]] = defaultdict(list)
    for module_id, role in dict.fromkeys(roles):
        if role not in manifest.ROLES:
            continue
        try:
            directory = modules / manifest.validate_id(module_id, modules)
            shape = setup.shape(directory / role)
        except (OSError, ValueError):
            continue
        if shape is not None:
            groups[shape].append((module_id, role))
    return [group for group in groups.values() if len(group) > 1]


def lint_together(
    root: Path,
    roles: list[tuple[str, str]],
    runner: Runner = run_cargo,
    setup: Setup | None = None,
) -> frozenset[str]:
    """Lint each compatible group in one Cargo run and return the packages that passed."""
    setup = setup or Setup(root)
    root = setup.root
    passed: set[str] = set()
    for group in compatible_groups(setup, roles):
        crates: dict[str, Path] = {}
        for module_id, role in group:
            directory = root / "modules" / module_id
            try:
                setup.history(module_id)
                prepare(setup, module_id, role)
            except (ValueError, OSError, KeyError, subprocess.CalledProcessError):
                continue
            crates[manifest.package_name(module_id, role)] = directory / role
        if len(crates) < 2:
            continue
        first, *rest = crates
        command, cwd, env = lint_command(root, first, root / "modules")
        for package in rest:
            command += ["-p", package]
        if uncapped.PACKAGE in env:
            env[uncapped.PACKAGE] = " ".join(crates)
        try:
            lint = runner(command, cwd, env)
            if not lint.returncode and all(
                lint_reported(lint.stdout, crate) for crate in crates.values()
            ):
                passed.update(crates)
        except (ValueError, OSError):
            continue
    # The caller checks roles individually when a batch cannot establish their verdicts.
    return frozenset(passed)


def run_test_batch(
    command: list[str], root: Path, env: dict[str, str]
) -> subprocess.CompletedProcess[str]:
    # Cargo writes target headers to stderr and libtest writes results to stdout.
    return subprocess.run(
        command,
        cwd=root,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )


def test_manifests(root: Path, output: str) -> set[Path]:
    """Find manifests with an attributable test result in a successful Cargo run."""
    sections = re.split(r"^[ \t]+(Running|Doc-tests) (.+)$", output, flags=re.MULTILINE)
    build, *tests = sections
    executables: dict[Path, set[Path]] = defaultdict(set)
    doctests: dict[str, set[Path]] = defaultdict(set)
    for line in build.splitlines():
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        if message.get("reason") != "compiler-artifact":
            continue
        crate = Path(message["manifest_path"])
        if message["profile"]["test"] and message["executable"]:
            executables[root / message["executable"]].add(crate)
        target = message["target"]
        if target["doctest"]:
            doctests[target["name"].replace("-", "_")].add(crate)

    reported = set()
    if TEST_RESULT.search(build):
        return reported
    for kind, header, result in zip(tests[::3], tests[1::3], tests[2::3], strict=True):
        if kind == "Running":
            # The source path or target name can be shared by multiple packages.
            # Cargo's artifact message names the executable and its owning manifest.
            _, marker, executable = header.rpartition(" (")
            if not marker or not executable.endswith(")"):
                return set()
            owners = executables.get(root / executable[:-1], set())
        else:
            owners = doctests.get(header, set())
        # If a result is missing or the streams arrived out of order, use individual runs.
        if len(owners) != 1 or not TEST_RESULT.search(result):
            return set()
        reported.update(owners)
    return reported


def test_together(
    root: Path,
    roles: list[tuple[str, str]],
    runner: Runner = run_test_batch,
    setup: Setup | None = None,
) -> frozenset[str]:
    """Share a Cargo test run for already linted roles with identical dependency features."""
    if len(roles) < 2:
        return frozenset()
    setup = setup or Setup(root)
    root = setup.root
    modules = root / "modules"
    passed: set[str] = set()
    for group in compatible_groups(setup, roles):
        packages = {
            modules
            / module_id
            / role
            / "Cargo.toml": manifest.package_name(module_id, role)
            for module_id, role in group
        }
        command = [
            *test_command(list(packages.values())),
            "--color=never",
            "--message-format=json",
        ]
        try:
            tests = runner(command, root, dict(os.environ))
            if tests.returncode:
                continue
            reported = test_manifests(root, tests.stdout)
        except (KeyError, OSError, ValueError):
            continue
        # A package with no test target cannot borrow another package's result.
        passed.update(packages[crate] for crate in reported & packages.keys())
    return frozenset(passed)


def lint_role(root: Path, module_id: str, role: str, runner: Runner) -> str:
    crate = root / "modules" / module_id / role
    package = manifest.package_name(module_id, role)
    lint = runner(*lint_command(root, package, root / "modules"))
    if lint.returncode:
        raise ValueError(f"{package}: Clippy failed\n{lint.stderr or lint.stdout}")
    if not lint_reported(lint.stdout, crate):
        raise ValueError(
            f"{package}: Clippy reported no successful build for the crate"
        )
    return package


def check(
    root: Path,
    module_id: str,
    runner: Runner = run_cargo,
    *,
    role_only: str | None = None,
    run_tests: bool = True,
    base: str | None = None,
    setup: Setup | None = None,
) -> None:
    """Check one module before compiling any of its code."""
    setup = setup or Setup(root)
    root = setup.root
    setup.module(module_id)
    if base is None:
        setup.history(module_id)
    else:
        commit = (
            git_changes.git(
                root, "rev-parse", "--verify", "--end-of-options", f"{base}^{{commit}}"
            )
            .decode()
            .strip()
        )
        saves.check_change(root, module_id, git_changes.changed_paths(root, commit))
    roles = prepare(setup, module_id, role_only)

    for role in roles:
        package = lint_role(root, module_id, role, runner)
        if not run_tests:
            continue
        test_role(root, package, runner)
        print(f"{package}: Clippy and tests passed")


def freeze(root: Path, module_id: str, sample: Path) -> Path:
    """Copy a small supplied file into saves, publishing it only once."""
    validate(root, module_id)
    directory = root / "modules" / module_id / "saves"
    destination = directory / sample.name
    if sample.name.casefold() in saves.METADATA:
        raise ValueError(f"{sample}: reserved save metadata filename")
    if destination.exists():
        raise ValueError(f"{destination}: frozen sample already exists")

    data = saves.read_bytes(sample)
    schema = saves.read_schema(directory / saves.SCHEMA)
    saves.read_sample(sample, data, schema)
    # Stage beside saves so a simultaneous check sees only published samples.
    with tempfile.NamedTemporaryFile(
        dir=directory.parent, delete_on_close=False
    ) as staging:
        staging.write(data)
        staging.close()
        try:
            os.link(staging.name, destination)
        except FileExistsError as error:
            raise ValueError(f"{destination}: frozen sample already exists") from error
    return destination
