from __future__ import annotations

import argparse
import io
import json
import shutil
import subprocess
import sys
import tarfile
from collections import Counter
from collections.abc import Callable
from datetime import UTC, datetime, timedelta
from pathlib import Path

import pytest

from vellum_tools import modules
from vellum_tools.ignite import modules as module_checks
from vellum_tools.ignite import rust
from vellum_tools.modules import (
    commands,
    contribution,
    graph,
    manifest,
    policy,
    regressions,
    saves,
    sync,
    uncapped,
)

ON_WINDOWS: bool = sys.platform == "win32"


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
        "".join(
            f'[[package]]\nname = "{manifest.package_name(name, role)}"\nversion = "0.1.0"\n'
            for name, role in (
                ("sample", "rules"),
                ("sample", "client"),
                ("unrelated", "rules"),
            )
        )
    )
    return tmp_path


def lints(command: list[str]) -> bool:
    return "--all-targets" in command


class RecordingRunner:
    def __init__(self, missing: str = "", failure: str = "") -> None:
        self.calls: list[tuple[list[str], Path, dict[str, str]]] = []
        self.missing = missing
        self.failure = failure

    def __call__(
        self, command: list[str], root: Path, env: dict[str, str]
    ) -> subprocess.CompletedProcess[str]:
        self.calls.append((command, root, env))
        verb = "clippy" if lints(command) else command[1]
        if verb == self.failure:
            return subprocess.CompletedProcess[str](command, 1, "", "example failure")
        if verb == self.missing:
            return subprocess.CompletedProcess[str](command, 0, "", "")
        if verb == "clippy":
            role = command[-1].rsplit("_", 1)[1]
            checkout = root.parent if root.name == "engine" else root
            output = "\n".join(
                (
                    json.dumps(
                        {
                            "reason": "compiler-artifact",
                            "manifest_path": str(
                                checkout / "modules/sample" / role / "Cargo.toml"
                            ),
                        }
                    ),
                    '{"reason":"build-finished","success":true}',
                )
            )
        else:
            output = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured"
        return subprocess.CompletedProcess[str](command, 0, output, "")


@pytest.mark.parametrize("announce_outputs", [False, True])
@pytest.mark.parametrize("lint_fails", [False, True])
def test_module_adapter_releases_clippy_before_testing(
    module_root: Path,
    monkeypatch: pytest.MonkeyPatch,
    announce_outputs: bool,
    lint_fails: bool,
) -> None:
    done: Path = module_root / "outputs-done"
    if announce_outputs:
        monkeypatch.setenv("IGNITE_OUTPUTS_DONE", str(done))
        done.write_bytes(b"other-output\n")
    else:
        monkeypatch.delenv("IGNITE_OUTPUTS_DONE", raising=False)

    recording: RecordingRunner = RecordingRunner()
    rules = "vellum_module_sample_rules"
    client: str = "vellum_module_sample_client"

    def run(
        command: list[str], *, cwd: Path, env: dict[str, str], **_: object
    ) -> subprocess.CompletedProcess[str]:
        if lints(command):
            if announce_outputs:
                assert done.read_bytes() == b"other-output\n"
        elif announce_outputs:
            assert done.read_bytes() == b"other-output\nengine/target/clippy\n"
        result = recording(command, cwd, env)
        if lint_fails and lints(command) and client in command:
            return subprocess.CompletedProcess[str](command, 1, "", "example failure")
        return result

    monkeypatch.setattr(subprocess, "run", run)
    checks = ["module:sample:rules:test", "module:sample:client:test"]
    results = module_checks.run_checks(module_root, checks)

    assert [result.check for result in results] == checks
    assert [result.outcome for result in results] == [
        "pass",
        "fail" if lint_fails else "pass",
    ]
    if lint_fails:
        assert "Clippy failed" in results[1].message
    calls = [lints(command) for command, _, _ in recording.calls]
    assert calls == sorted(calls, reverse=True)
    tested = {
        package
        for command, _, _ in recording.calls
        if not lints(command)
        for package in (rules, client)
        if package in command
    }
    assert tested == ({rules} if lint_fails else {rules, client})
    assert done.exists() == announce_outputs


def test_check_selects_only_named_crates(module_root: Path) -> None:
    runner = RecordingRunner()
    commands.check(module_root, "sample", runner)
    assert [
        ("clippy" if lints(args) else args[1], args[-2:]) for args, _, _ in runner.calls
    ] == [
        ("clippy", ["-p", "vellum_module_sample_rules"]),
        ("test", ["-p", "vellum_module_sample_rules"]),
        ("clippy", ["-p", "vellum_module_sample_client"]),
        ("test", ["-p", "vellum_module_sample_client"]),
    ]
    assert all("--locked" in args for args, _, _ in runner.calls)


@pytest.mark.skipif(ON_WINDOWS, reason="Windows lints in its own build")
def test_check_shares_the_engine_builds(
    module_root: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Without the shared features and Clippy flags, Cargo compiled the kernel twice more for
    each landing that edited a package below a module."""
    monkeypatch.setenv("CLIPPY_CONF_DIR", "elsewhere")
    monkeypatch.setenv("RUSTC_WRAPPER", "/ignite/rustc-wrap")
    runner = RecordingRunner()
    commands.check(module_root, "sample", runner, role_only="rules")
    (lint, lint_directory, lint_env), (test, test_directory, _) = runner.calls
    shared = rust.clippy_command(commands.FEATURES)
    assert lint[: len(shared)] == shared
    assert lint_directory == module_root / "engine"
    assert "CLIPPY_CONF_DIR" not in lint_env
    assert lint_env["RUSTC_WRAPPER"] == uncapped.__file__
    assert lint_env[uncapped.NEXT] == "/ignite/rustc-wrap"
    assert lint_env[uncapped.PACKAGE] == "vellum_module_sample_rules"
    assert test_directory == module_root
    assert test[2:4] == ["-p", "vellum_workspace_hack"]


def test_only_the_module_is_compiled_without_the_lint_cap() -> None:
    compile_unit = ["clippy-driver", "rustc", uncapped.CAP, "src/lib.rs"]
    env = {uncapped.PACKAGE: "module", "CARGO_PKG_NAME": "vellum_kernel"}
    assert uncapped.command(compile_unit, env) == compile_unit
    env["CARGO_PKG_NAME"] = "module"
    env[uncapped.NEXT] = "/ignite/rustc-wrap"
    expected = ["/ignite/rustc-wrap", "clippy-driver", "rustc", "src/lib.rs"]
    assert uncapped.command(compile_unit, env) == expected
    with pytest.raises(SystemExit, match="expected --cap-lints=warn"):
        uncapped.command(expected, env)
    # The wrapper removes the cap by its exact spelling in the shared flags.
    assert any(uncapped.CAP in argument for argument in rust.clippy())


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


def test_different_feature_selections_do_not_share_a_cargo_run(
    module_root: Path,
) -> None:
    roles = [("sample", "rules"), ("unrelated", "rules")]
    for (module_id, role), platform in zip(roles, ("unix", "windows"), strict=True):
        path = module_root / "modules" / module_id / role / "Cargo.toml"
        with path.open("a") as manifest_file:
            manifest_file.write(
                f"\n[target.'cfg({platform})'.dev-dependencies]\n"
                'api = { version = "1", features = ["fixture"] }\n'
            )
    runner = RecordingRunner()
    assert not commands.lint_together(module_root, roles, runner)
    assert not commands.test_together(module_root, roles, runner)
    assert runner.calls == []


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


@pytest.fixture
def outside_module(module_root: Path) -> Path:
    declared = module_root / "modules/sample/module.toml"
    declared.write_text(declared.read_text() + 'kind = ["mode"]\n')
    (module_root / "data").mkdir()
    (module_root / policy.PATH).write_text(
        '{"legacy_built_in":["commander"],"core":["commander"],'
        '"main_menu":["commander"],"on_by_default":[],"switched_off":[]}'
    )
    return module_root


def test_outside_tests_report_one_regression_for_both_roles(
    outside_module: Path,
) -> None:
    root = outside_module
    inventory = module_checks.outside_listing(root)
    check = next(entry for entry in inventory if entry.check == "module-outside:sample")
    assert check.inputs[:3] == [
        "modules/sample/**",
        "crate:vellum_module_sample_rules",
        "crate:vellum_module_sample_client",
    ]
    assert not any(
        entry.check.startswith("module:sample:")
        for entry in module_checks.listing(root, "candidate")
    )
    gate = module_checks.select(
        root,
        manifest.discover(root / "modules"),
        {"rust-toolchain.toml"},
        module_checks.graph.lock_packages(manifest.table(root / "Cargo.lock")),
    )
    assert [
        entry.check for entry in gate if entry.check.startswith("module:sample:")
    ] == [
        "module:sample:rules:lint",
        "module:sample:client:lint",
    ]
    recording = RecordingRunner()
    assert module_checks.run_outside(root, check.check, recording).outcome == "pass"
    assert [command[-1] for command, _, _ in recording.calls] == [
        "vellum_module_sample_rules",
        "vellum_module_sample_client",
    ]
    assert all(command[1] == "test" for command, _, _ in recording.calls)

    def fail_test(
        command: list[str], _: Path, __: dict[str, str]
    ) -> subprocess.CompletedProcess[str]:
        if command[-1].endswith("_client"):
            return subprocess.CompletedProcess[str](
                command, 101, "test result: FAILED. 0 passed; 1 failed\n", ""
            )
        return subprocess.CompletedProcess[str](
            command, 0, "test result: ok. 1 passed; 0 failed\n", ""
        )

    result = module_checks.run_outside(root, check.check, fail_test)
    assert result.outcome == "fail"
    assert "vellum_module_sample_client" in result.message
    assert "just module switch-off sample" in result.message
    assert "just module restore sample" in result.message

    missing = RecordingRunner(missing="test")
    assert module_checks.run_outside(root, check.check, missing).outcome == "incomplete"


def test_outside_listing_passes_when_only_core_modules_exist(
    outside_module: Path,
) -> None:
    root = outside_module
    shutil.rmtree(root / "modules/unrelated")
    policy_path = root / policy.PATH
    data = json.loads(policy_path.read_text())
    data["core"] = sorted({*data["core"], "sample"})
    policy_path.write_text(json.dumps(data), encoding="utf-8")
    inventory = module_checks.outside_listing(root)
    assert [entry.check for entry in inventory] == [module_checks.EMPTY_OUTSIDE]
    assert inventory[0].inputs == [policy.PATH]
    recording = RecordingRunner()
    assert (
        module_checks.run_outside(root, inventory[0].check, recording).outcome == "pass"
    )
    assert recording.calls == []


def test_switch_off_and_restore_only_change_the_module_policy(
    outside_module: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root = outside_module
    monkeypatch.setattr(sync, "ROOT", root / "modules")
    parser: argparse.ArgumentParser = argparse.ArgumentParser()
    modules.register(parser.add_subparsers())

    def switch(verb: str, name: str) -> int:
        args = parser.parse_args(["module", verb, name])
        return args.func(args)

    directory = root / "modules/sample"
    saves_dir = directory / "saves"
    saves_dir.mkdir()
    sample = saves_dir / "existing.json"
    sample.write_bytes(b'{"version":1}')
    existing = {
        path: path.read_bytes() for path in directory.rglob("*") if path.is_file()
    }

    data = root / policy.PATH
    original = json.loads(data.read_text())
    assert switch("switch-off", "commander") == 1
    assert switch("switch-off", "unrelated") == 1
    assert json.loads(data.read_text()) == original
    assert switch("switch-off", "sample") == 0
    switched = data.read_bytes()
    assert json.loads(switched) == {**original, "switched_off": ["sample"]}
    assert switch("switch-off", "sample") == 0
    assert data.read_bytes() == switched

    # Switched-off modules still report their tests, so the repair can verify.
    assert "module-outside:sample" in {
        entry.check for entry in module_checks.outside_listing(root)
    }
    assert switch("restore", "sample") == 0
    assert json.loads(data.read_text()) == original
    assert {path: path.read_bytes() for path in existing} == existing

    lock = module_checks.graph.lock_packages(manifest.table(root / "Cargo.lock"))
    checks = module_checks.select(
        root,
        manifest.discover(root / "modules"),
        {policy.PATH},
        lock,
        restored=frozenset({"sample"}),
    )
    assert {entry.check for entry in checks} == {
        "module:sample:rules:test",
        "module:sample:client:test",
        "module:unrelated:rules:lint",
    }


def test_pending_outside_regression_schedules_one_checked_policy_edit() -> None:
    initial: datetime = datetime(2026, 12, 1, 12, tzinfo=UTC)
    check = "module-outside:sample"
    ticket_id: str = "B1234"
    row: dict[str, object] = {"check": check, "ticket": ticket_id, "off": False}
    ticket: dict[str, object] = {
        "created_at": initial.isoformat(),
        "status": "in_progress",
        "version": 42,
        "history": [],
        "comments": [],
    }
    opened: list[dict[str, object]] = [row]

    def read(path: str) -> dict[str, object]:
        if path == "/regressions/open":
            return {"regressions": opened}
        assert path == f"/tickets/{ticket_id}?history=1&comments=1"
        return ticket

    def plan(days: int) -> list[dict[str, object]]:
        return regressions.pending_changes(
            {"sample"}, initial + timedelta(days=days), read
        )

    assert plan(13) == []
    first = plan(14)
    assert first == plan(15)
    (batch,) = first
    assert batch["if"] == [{"id": ticket_id, "version": 42}]
    operations = batch["ops"]
    assert isinstance(operations, list)
    (operation,) = operations
    assert operation["op"] == "create"
    assert operation["request_key"] == (
        f"module-switch-off:sample:{ticket_id}:{initial.isoformat()}"
    )
    assert operation["deps"] == [{"on": ticket_id, "kind": "discovered-from"}]
    assert operation["fields"]["status"] == "open"
    body = operation["fields"]["body"]
    assert f"ignite test {check}" in body
    assert "just module switch-off sample" in body
    assert "ignite land" in body

    # The regression is still associated with its ticket, but the hub has verified a pass.
    opened.clear()
    assert plan(30) == []

    # A later cycle on a reused ticket starts a new window and has its own request key.
    opened.append(row)
    reopened = initial + timedelta(days=20)
    ticket["history"] = [
        {"at": reopened.isoformat(), "change": {"status": ["closed", "open"]}}
    ]
    assert plan(33) == []
    assert plan(34) != first

    # Grouping onto an older ticket also starts the clock for this check.
    added = initial + timedelta(days=40)
    ticket["comments"] = [
        {
            "at": added.isoformat(),
            "text": f"Another check fails: {check}. Ignite groups failing checks on few regression tickets.",
        },
    ]
    assert plan(53) == []
    assert len(plan(54)) == 1
    ticket["status"] = "closed"
    assert plan(54) == []


def test_module_workflow_runs_the_contributor_command() -> None:
    workflow = Path(__file__).resolve().parents[2] / ".github/workflows/module.yml"
    text = workflow.read_text(encoding="utf-8")
    assert "\non: pull_request\n" in text
    assert "\npermissions:\n  contents: read\n" in text
    assert "persist-credentials: false" in text
    assert "secrets." not in text
    assert "pull_request_target" not in text
    assert "github.event.pull_request.head.sha" in text
    assert "github.event.pull_request.base.sha" in text
    assert 'run: just module check --pull-request --base "$BASE_COMMIT"' in text


REVIEWED = "a" * 40
MOVED_HEAD = "b" * 40
PARENT = "c" * 40
LANDED = "d" * 40


class AdoptionRunner:
    def __init__(self, root: Path, paths: list[str], approved: str = REVIEWED) -> None:
        self.calls: list[tuple[str, ...]] = []
        self.root = root
        self.paths = paths
        self.approved = approved

    def api(self, *args: str) -> bytes:
        self.calls.append(args)
        if args[0] == "--paginate":
            assert args == (
                "--paginate",
                "--slurp",
                "repos/example/vellum/pulls/17/reviews",
            )
            return json.dumps(
                [
                    [
                        {
                            "user": {"login": "maintainer"},
                            "state": "APPROVED",
                            "commit_id": self.approved,
                        }
                    ]
                ]
            ).encode()
        assert args == ("repos/example/vellum/collaborators/maintainer/permission",)
        return b'{"permission":"write"}'

    def git(self, root: Path, *args: str) -> bytes:
        assert root == self.root
        self.calls.append(args)
        if args == ("merge-base", PARENT, "HEAD"):
            return f"{PARENT}\n".encode()
        if args[0] in {"status", "merge-base", "merge-tree", "cherry-pick", "fetch"}:
            return b""
        if args[0] == "remote":
            return b"https://github.com/example/vellum.git\n"
        if args[0] == "rev-list":
            return f"{REVIEWED} {PARENT}\n".encode()
        if args[0] == "diff":
            return "".join(
                f":100644 100644 0000000 1111111 M\0{path}\0" for path in self.paths
            ).encode()
        if args[0] == "archive":
            data = io.BytesIO()
            with tarfile.open(fileobj=data, mode="w") as archive:
                for path in args[2:]:
                    archive.add(root / path, arcname=path)
            return data.getvalue()
        if args == ("show", "-s", "--format=%B", LANDED):
            return f"Module update\n\n(cherry picked from commit {REVIEWED})\n".encode()
        raise AssertionError(args)


def test_adopt_applies_the_exact_approved_commit_and_produces_a_landed_link(
    module_root: Path,
) -> None:
    sync.write(sync.wanted(module_root / "modules"))
    runner = AdoptionRunner(module_root, ["modules/sample/rules/src/lib.rs"])
    message = contribution.adopt(module_root, 17, REVIEWED, runner.git, runner.api)
    assert runner.calls[2][0] == "--paginate"
    assert next(call for call in runner.calls if call[0] == "fetch")[-1] == REVIEWED
    assert (
        "diff",
        "--raw",
        "--no-renames",
        "-z",
        PARENT,
        REVIEWED,
        "--",
    ) in runner.calls
    assert runner.calls[-1] == ("cherry-pick", "-x", REVIEWED)
    assert "https://github.com/example/vellum/pull/17" in message
    assert contribution.adoption_link(module_root, REVIEWED, LANDED, runner.git) == (
        f"Landed in https://github.com/example/vellum/commit/{LANDED}"
    )


def test_adopt_does_not_fetch_a_moved_head_without_its_own_approval(
    module_root: Path,
) -> None:
    runner = AdoptionRunner(module_root, ["modules/sample/rules/src/lib.rs"])
    with pytest.raises(ValueError, match="no maintainer approval"):
        contribution.adopt(module_root, 17, MOVED_HEAD, runner.git, runner.api)
    assert not any(
        call[0] in {"fetch", "archive", "cherry-pick"} for call in runner.calls
    )


def test_adopt_rejects_edits_outside_the_reviewed_module(module_root: Path) -> None:
    sync.write(sync.wanted(module_root / "modules"))
    runner = AdoptionRunner(
        module_root, ["modules/sample/rules/src/lib.rs", "justfile"]
    )
    with pytest.raises(ValueError, match="justfile: unrelated change"):
        contribution.adopt(module_root, 17, REVIEWED, runner.git, runner.api)
    assert not any(call[0] == "cherry-pick" for call in runner.calls)


def test_pull_request_scope_selects_one_module_before_running_checks(
    module_root: Path,
) -> None:
    sync.write(sync.wanted(module_root / "modules"))
    path = "modules/sample/rules/src/lib.rs"
    runner = AdoptionRunner(module_root, [path])
    assert contribution.pull_request_scope(module_root, PARENT, runner.git) == "sample"
    runner.paths.append("modules/unrelated/rules/src/lib.rs")
    with pytest.raises(ValueError, match="exactly one module"):
        contribution.pull_request_scope(module_root, PARENT, runner.git)


def commit_all(root: Path) -> str:
    author = ("-c", "user.name=Test", "-c", "user.email=test@example.invalid")
    module_checks.git(root, "add", ".")
    module_checks.git(root, *author, "commit", "-qm", "test: fixture")
    return module_checks.git(root, "rev-parse", "HEAD").strip()


@pytest.mark.parametrize("edit", ["engine", "lock", "forbidden"])
def test_gate_listing_scans_the_tree_once(
    module_root: Path, monkeypatch: pytest.MonkeyPatch, edit: str
) -> None:
    (module_root / "data").mkdir()
    (module_root / policy.PATH).write_text(
        '{"legacy_built_in":[],"core":[],"main_menu":[],"on_by_default":[],'
        '"switched_off":[]}'
    )
    module_checks.git(module_root, "init", "-q")
    base = commit_all(module_root)
    sync.write(sync.changes(module_root / "modules"))
    base = commit_all(module_root)
    lock = module_root / "Cargo.lock"
    if edit == "engine":
        source = module_root / "engine/crates/vellum_kernel/src/lib.rs"
        source.parent.mkdir(parents=True)
        source.write_text("")
    elif edit == "lock":
        entry = 'name = "vellum_module_sample_rules"\nversion = "0.1.0"\n'
        added = '[[package]]\nname = "added"\nversion = "1.0.0"\n'
        text = lock.read_text().replace(entry, f'{entry}dependencies = ["added"]\n')
        lock.write_text(text + added)
    else:
        manifest_path = module_root / "modules/sample/rules/Cargo.toml"
        manifest_path.write_text(
            manifest_path.read_text()
            + '[dependencies]\nvellum_kernel = { path = "../../../engine/crates/vellum_kernel" }\n'
        )
    commit_all(module_root)
    monkeypatch.setenv("IGNITE_BASE", base)
    real: Callable[..., object] = subprocess.run
    scans: list[str] = []

    def recording(command: list[str], *args: object, **options: object) -> object:
        if command[0] == "git" and command[3] in ("diff", "ls-files"):
            scans.append(command[3])
        return real(command, *args, **options)

    monkeypatch.setattr(subprocess, "run", recording)

    if edit == "forbidden":
        with pytest.raises(ValueError, match="invalid local dependency path"):
            module_checks.listing(module_root, "gate")
        verdict = module_checks.run(module_root, "module:boundary")
        assert verdict.outcome == "fail", verdict.message
        return
    listed = [check.check for check in module_checks.listing(module_root, "gate")]
    assert scans == ["diff", "ls-files"]
    expected = ["module:boundary"]
    if edit == "lock":
        expected.append("module:sample:rules:lint")
    assert listed == expected
    verdict = module_checks.run(module_root, "module:boundary")
    assert verdict.outcome == "pass", verdict.message


def test_mixed_roles_share_setup_within_one_invocation(
    module_root: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    rules = [manifest.package_name(name, "rules") for name in ("sample", "unrelated")]
    lock = module_root / "Cargo.lock"
    text = lock.read_text()
    for package in rules:
        entry = f'name = "{package}"\nversion = "0.1.0"\n'
        text = text.replace(entry, f'{entry}dependencies = ["added"]\n')
    lock.write_text(
        f'{text}[[package]]\nname = "added"\nversion = "1.0.0"\nsource = "registry"\n'
    )
    review = module_root / graph.REVIEW_FILE
    review.parent.mkdir(parents=True, exist_ok=True)
    review.write_text("")
    monkeypatch.setattr(graph, "check_rules_reviews", lambda *_args, **_options: None)

    launches: Counter[str] = Counter()

    def cargo(
        command: list[str], **_options: object
    ) -> subprocess.CompletedProcess[str]:
        packages = [command[i + 1] for i, arg in enumerate(command) if arg == "-p"]
        output = "test result: ok. 1 passed; 0 failed"
        code = 0
        if lints(command):
            launches["clippy"] += 1
            manifests = [
                module_root.resolve()
                / "modules"
                / package.split("_")[2]
                / package.split("_")[3]
                / "Cargo.toml"
                for package in packages
                if package.startswith("vellum_module_")
            ]
            lines = [
                json.dumps({"reason": "compiler-artifact", "manifest_path": str(path)})
                for path in manifests
            ]
            lines.append('{"reason":"build-finished","success":true}')
            output = "\n".join(lines)
        elif "--message-format=json" in command:
            # A failed batch leaves each role to be tested and blamed on its own.
            launches["batch test"] += 1
            code = 101
        else:
            launches["test"] += 1
            if packages[-1].endswith("_client"):
                output, code = "test result: FAILED. 0 passed; 1 failed", 101
        return subprocess.CompletedProcess[str](command, code, output, "")

    def metadata(_command: list[str], **_options: object) -> bytes:
        launches["metadata"] += 1
        return b"{}"

    reads: Counter[str] = Counter()
    real_read: Callable[..., str] = Path.read_text

    def read(path: Path, *args: str, **options: str) -> str:
        if path.is_relative_to(module_root.resolve()):
            reads[path.relative_to(module_root.resolve()).as_posix()] += 1
        return real_read(path, *args, **options)

    monkeypatch.setattr(subprocess, "run", cargo)
    monkeypatch.setattr(subprocess, "check_output", metadata)
    monkeypatch.setattr(Path, "read_text", read)
    checks: list[str] = [
        "module:sample:rules:test",
        "module:sample:client:test",
        "module:unrelated:rules:lint",
        "module:unrelated:client:test",
    ]
    root: Path = module_root.resolve()

    def verdicts() -> list[str]:
        return [result.outcome for result in module_checks.run_checks(root, checks)]

    assert verdicts() == ["pass", "fail", "pass", "fail"]
    # A crate manifest is read once to validate it and once to group its dependencies.
    assert dict(reads) == {
        "Cargo.toml": 1,
        "Cargo.lock": 1,
        graph.REVIEW_FILE: 1,
        "modules/sample/module.toml": 1,
        "modules/unrelated/module.toml": 1,
        "modules/sample/rules/Cargo.toml": 2,
        "modules/sample/client/Cargo.toml": 2,
        "modules/unrelated/rules/Cargo.toml": 2,
    }
    assert launches == {"metadata": 1, "clippy": 1, "batch test": 1, "test": 2}

    changed = root / "modules/unrelated/module.toml"
    changed.write_text('id = "renamed"\n')
    assert verdicts() == ["pass", "fail", "fail", "fail"]
