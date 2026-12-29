"""Run a module's contributor checks and preserve supplied save fixtures."""

from __future__ import annotations

import json
import os
import re
import subprocess
import tempfile
from collections.abc import Callable
from pathlib import Path

from .. import draft_scope
from . import graph, manifest, saves

Runner = Callable[[list[str], Path, dict[str, str]], subprocess.CompletedProcess[str]]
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


def review_rules_dependencies(root: Path, module_id: str, package: str) -> None:
    lock = graph.lock_packages(manifest.table(root / "Cargo.lock"))
    keys = [key for key in lock if key[0] == package and not key[2]]
    if len(keys) != 1:
        raise ValueError(f"{package}: expected one local package in Cargo.lock")
    if any(child[2] for child in lock[keys[0]]["dependencies"]):
        policy = graph.Policy(reviewed=graph.reviews(root))
        graph.check_rules_reviews(
            root, graph.read_metadata(root), lock, policy, module_id=module_id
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


class TestFailure(ValueError):
    """Cargo ran a test and reported an assertion failure."""


def test_role(
    root: Path, package: str, runner: Runner, env: dict[str, str], options: list[str]
) -> None:
    tests = runner(["cargo", "test", *options], root, env)
    if tests.returncode:
        error = f"{package}: tests failed\n{tests.stderr}\n{tests.stdout}"
        if re.search(r"^test result: FAILED\.", tests.stdout, re.MULTILINE):
            raise TestFailure(error)
        raise ValueError(error)
    if not TEST_RESULT.search(tests.stdout):
        raise ValueError(f"{package}: Cargo reported no test results")


def test_module(root: Path, module_id: str, runner: Runner = run_cargo) -> None:
    module = validate(root, module_id)
    env = dict(os.environ)
    for role in module.roles:
        package = manifest.package_name(module_id, role)
        test_role(
            root, package, runner, env, ["--locked", "--all-features", "-p", package]
        )


def check(
    root: Path,
    module_id: str,
    runner: Runner = run_cargo,
    *,
    role_only: str | None = None,
    run_tests: bool = True,
    base: str | None = None,
) -> None:
    """Check one module before compiling any of its code."""
    root = root.resolve()
    module = validate(root, module_id)
    if base is None:
        saves.history(root / "modules" / module_id)
    else:
        commit = (
            draft_scope.git(
                root, "rev-parse", "--verify", "--end-of-options", f"{base}^{{commit}}"
            )
            .decode()
            .strip()
        )
        saves.check_change(root, module_id, draft_scope.changed_paths(root, commit))
    env = dict(os.environ)
    if role_only is not None and role_only not in module.roles:
        raise ValueError(f"{module_id}: no {role_only} crate")
    roles = (role_only,) if role_only is not None else module.roles
    if "rules" in roles:
        config = root / "modules" / "clippy.toml"
        if not config.is_file():
            raise ValueError(f"{config}: missing rules Clippy configuration")
        review_rules_dependencies(
            root, module_id, manifest.package_name(module_id, "rules")
        )

    for role in roles:
        crate = root / "modules" / module_id / role
        package = manifest.package_name(module_id, role)
        options = ["--locked", "--all-features", "-p", package]
        lint_env = (
            {**env, "CLIPPY_CONF_DIR": str(crate.parent.parent)}
            if role == "rules"
            else env
        )
        lint = runner(
            [
                "cargo",
                "clippy",
                "--all-targets",
                "--no-deps",
                "--message-format=json-render-diagnostics",
                *options,
            ],
            root,
            lint_env,
        )
        if lint.returncode:
            raise ValueError(f"{package}: Clippy failed\n{lint.stderr or lint.stdout}")
        if not lint_reported(lint.stdout, crate):
            raise ValueError(
                f"{package}: Clippy reported no successful build for the crate"
            )

        if not run_tests:
            continue
        test_role(root, package, runner, env, options)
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
