"""Run a module's contributor checks and preserve supplied save fixtures."""

from __future__ import annotations

import json
import os
import re
import stat
import subprocess
import tempfile
from collections.abc import Callable
from pathlib import Path

from . import graph, manifest

Runner = Callable[[list[str], Path, dict[str, str]], subprocess.CompletedProcess[str]]
MAX_SAMPLE_BYTES = 256 * 1024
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


def check(
    root: Path,
    module_id: str,
    runner: Runner = run_cargo,
    *,
    role_only: str | None = None,
    run_tests: bool = True,
) -> None:
    """Check one module before compiling any of its code."""
    root = root.resolve()
    module = validate(root, module_id)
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
        tests = runner(["cargo", "test", *options], root, env)
        if tests.returncode:
            raise ValueError(f"{package}: tests failed\n{tests.stderr}\n{tests.stdout}")
        if not TEST_RESULT.search(tests.stdout):
            raise ValueError(f"{package}: Cargo reported no test results")
        print(f"{package}: Clippy and tests passed")


def freeze(root: Path, module_id: str, sample: Path) -> Path:
    """Copy a small supplied file into saves, publishing it only once."""
    validate(root, module_id)
    if not stat.S_ISREG(sample.stat().st_mode):
        raise ValueError(f"{sample}: expected a regular file")
    with sample.open("rb") as source:
        data = source.read(MAX_SAMPLE_BYTES + 1)
    if not data or len(data) > MAX_SAMPLE_BYTES:
        raise ValueError(f"{sample}: expected 1 to {MAX_SAMPLE_BYTES} bytes")

    directory = root / "modules" / module_id / "saves"
    directory.mkdir(exist_ok=True)
    destination = directory / sample.name
    # Publish a complete file and let the filesystem refuse an occupied name.
    with tempfile.NamedTemporaryFile(dir=directory, delete_on_close=False) as staging:
        staging.write(data)
        staging.close()
        try:
            os.link(staging.name, destination)
        except FileExistsError as error:
            raise ValueError(f"{destination}: frozen sample already exists") from error
    return destination
