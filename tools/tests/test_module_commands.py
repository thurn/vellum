from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

import pytest

from vellum_tools import modules
from vellum_tools.modules import commands, manifest, saves, sync


def fixture_module(root: Path, module_id: str, roles: tuple[str, ...]) -> Path:
    directory = root / "modules" / module_id
    directory.mkdir(parents=True)
    (directory / "module.toml").write_text(f'id = "{module_id}"\n')
    for role in roles:
        crate = directory / role
        (crate / "src").mkdir(parents=True)
        (crate / "src/lib.rs").write_text("")
        name = manifest.package_name(module_id, role)
        (crate / "Cargo.toml").write_text(
            f'[package]\nname = "{name}"\n'
            + (sync.scaffold_lints(role, root / "modules") if role == "rules" else "")
        )
    return directory


@pytest.fixture
def module_root(tmp_path: Path) -> Path:
    (tmp_path / "Cargo.toml").write_text("[workspace]\n")
    fixture_module(tmp_path, "sample", ("rules", "client"))
    fixture_module(tmp_path, "unrelated", ("rules",))
    (tmp_path / "modules/clippy.toml").write_text("")
    (tmp_path / "Cargo.lock").write_text(
        '[[package]]\nname = "vellum_module_sample_rules"\nversion = "0.1.0"\n'
    )
    return tmp_path


class RecordingRunner:
    def __init__(self, missing: str = "", failure: str = "") -> None:
        self.calls: list[tuple[list[str], Path, dict[str, str]]] = []
        self.missing = missing
        self.failure = failure

    def __call__(
        self, command: list[str], root: Path, env: dict[str, str]
    ) -> subprocess.CompletedProcess[str]:
        self.calls.append((command, root, env))
        verb = command[1]
        if verb == self.failure:
            return subprocess.CompletedProcess[str](command, 1, "", "example failure")
        if verb == self.missing:
            return subprocess.CompletedProcess[str](command, 0, "", "")
        if verb == "clippy":
            role = command[-1].rsplit("_", 1)[1]
            output = "\n".join(
                (
                    json.dumps(
                        {
                            "reason": "compiler-artifact",
                            "manifest_path": str(
                                root / "modules/sample" / role / "Cargo.toml"
                            ),
                        }
                    ),
                    '{"reason":"build-finished","success":true}',
                )
            )
        else:
            output = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured"
        return subprocess.CompletedProcess[str](command, 0, output, "")


def test_check_selects_only_named_crates(module_root: Path) -> None:
    runner = RecordingRunner()
    commands.check(module_root, "sample", runner)
    assert [(args[1], args[-2:]) for args, _, _ in runner.calls] == [
        ("clippy", ["-p", "vellum_module_sample_rules"]),
        ("test", ["-p", "vellum_module_sample_rules"]),
        ("clippy", ["-p", "vellum_module_sample_client"]),
        ("test", ["-p", "vellum_module_sample_client"]),
    ]
    assert all(directory == module_root for _, directory, _ in runner.calls)
    assert runner.calls[0][2]["CLIPPY_CONF_DIR"] == str(module_root / "modules")
    assert all("--locked" in args for args, _, _ in runner.calls)


def test_boundary_failure_stops_before_cargo(module_root: Path) -> None:
    manifest_path = module_root / "modules/sample/module.toml"
    manifest_path.write_text('id = "sample"\nneeds = ["unrelated"]\n')
    runner = RecordingRunner()
    with pytest.raises(ValueError, match="needs must be empty"):
        commands.check(module_root, "sample", runner)
    assert runner.calls == []


@pytest.mark.parametrize(
    ("missing", "reason"),
    [("clippy", "no successful build"), ("test", "no test results")],
)
def test_check_requires_results(module_root: Path, missing: str, reason: str) -> None:
    with pytest.raises(ValueError, match=reason):
        commands.check(module_root, "sample", RecordingRunner(missing=missing))


@pytest.mark.parametrize("verb", ["clippy", "test"])
def test_check_reports_runner_failure(module_root: Path, verb: str) -> None:
    with pytest.raises(ValueError, match="example failure"):
        commands.check(module_root, "sample", RecordingRunner(failure=verb))


def test_freeze_copies_bytes_and_preserves_the_existing_sample(
    module_root: Path,
) -> None:
    sample = module_root / "old.save"
    directory = module_root / "modules/sample/saves"
    directory.mkdir()
    (directory / "schema.toml").write_text("version = 1\n")
    sample.write_bytes(b'{"version":1,"data":{}}\n')
    destination = commands.freeze(module_root, "sample", sample)
    assert destination == module_root / "modules/sample/saves/old.save"
    original = destination.read_bytes()
    assert original == sample.read_bytes()

    sample.write_bytes(b'{"version":2}')
    with pytest.raises(ValueError, match="frozen sample already exists"):
        commands.freeze(module_root, "sample", sample)
    assert destination.read_bytes() == original
    assert {path.name for path in directory.iterdir()} == {"old.save", "schema.toml"}


@pytest.mark.parametrize("size", [0, saves.MAX_SAMPLE_BYTES + 1])
def test_freeze_rejects_invalid_sample_size(module_root: Path, size: int) -> None:
    sample = module_root / "invalid.save"
    sample.write_bytes(b"x" * size)
    with pytest.raises(ValueError, match="expected 1 to"):
        commands.freeze(module_root, "sample", sample)
    assert not (module_root / "modules/sample/saves").exists()


def test_module_parser_dispatches_check_and_freeze() -> None:
    parser = argparse.ArgumentParser()
    modules.register(parser.add_subparsers())
    check = parser.parse_args(["module", "check", "sample"])
    freeze = parser.parse_args(["module", "freeze", "sample", "old.save"])
    assert (check.func, check.id, check.base) == (modules.check, "sample", "HEAD")
    assert (freeze.func, freeze.id, freeze.sample) == (
        modules.freeze,
        "sample",
        Path("old.save"),
    )


@pytest.mark.parametrize(
    ("name", "payload", "reason"),
    [
        ("breaks.json", "{}", "reserved save metadata filename"),
        ("corrupt.json", "{", "unreadable save sample"),
        ("newer.json", '{"version":2}', "outside the declared range"),
    ],
)
def test_freeze_validates_before_publishing(
    module_root: Path, name: str, payload: str, reason: str
) -> None:
    directory = module_root / "modules/sample/saves"
    directory.mkdir()
    schema = directory / "schema.toml"
    schema.write_text("version = 1\n")
    sample = module_root / name
    sample.write_text(payload)
    with pytest.raises(ValueError, match=reason):
        commands.freeze(module_root, "sample", sample)
    assert list(directory.iterdir()) == [schema]


def test_check_reports_incomplete_save_history_before_cargo(module_root: Path) -> None:
    directory = module_root / "modules/sample/saves"
    directory.mkdir()
    (directory / "schema.toml").write_text("first_version = 22\nversion = 22\n")
    runner = RecordingRunner()
    with pytest.raises(ValueError, match="missing sample for save version 22"):
        commands.check(module_root, "sample", runner)
    assert runner.calls == []

    sample = module_root / "old-replay.json"
    sample.write_text('{"formatVersion":22,"log":[]}')
    commands.freeze(module_root, "sample", sample)
    commands.check(module_root, "sample", runner)
    assert runner.calls


def test_check_compares_frozen_samples_with_the_requested_base(
    module_root: Path,
) -> None:
    directory = module_root / "modules/sample/saves"
    directory.mkdir()
    (directory / "schema.toml").write_text("version = 1\n")
    sample = directory / "first.json"
    sample.write_text('{"version":1}')
    for args in (
        ["init", "-q"],
        ["add", "."],
        [
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "test: original sample",
        ],
    ):
        subprocess.run(["git", *args], cwd=module_root, check=True)
    sample.write_text('{"version":1,"data":{}}')

    runner = RecordingRunner()
    with pytest.raises(ValueError, match="frozen save sample was changed or removed"):
        commands.check(module_root, "sample", runner, base="HEAD")
    assert runner.calls == []
