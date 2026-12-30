"""A landing's replay runs the `module` boundary again, and a module's Clippy and tests only when
the landing edits that module or a file that decides how modules are checked."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tomllib
from collections.abc import Callable
from pathlib import Path, PurePosixPath
from typing import Any

import pytest

from vellum_tools import paths
from vellum_tools.ignite import RESULTS_ENV, modules
from vellum_tools.modules import manifest, sync

ON_WINDOWS: bool = sys.platform == "win32"
API = "engine/crates/vellum_module/src/lib.rs"
AUTHOR: tuple[str, ...] = (
    "-c",
    "user.name=Test",
    "-c",
    "user.email=test@example.invalid",
)


def crate(root: Path, directory: str, name: str, extra: str, source: str) -> None:
    (root / directory / "src").mkdir(parents=True, exist_ok=True)
    (root / directory / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n{extra}'
    )
    (root / directory / "src/lib.rs").write_text(source)


def test_base_checkout_preserves_cargo_inputs_without_unrelated_data(
    tmp_path: Path,
) -> None:
    root = tmp_path / "full"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["engine/crates/*"]\nresolver = "3"\n'
    )
    (root / "Cargo.lock").write_text(
        'version = 4\n[[package]]\nname = "api"\nversion = "0.1.0"\n'
    )
    toolchain = paths.REPO / "rust-toolchain.toml"
    (root / toolchain.name).write_bytes(toolchain.read_bytes())
    (root / ".cargo").mkdir()
    (root / ".cargo/config.toml").write_text("[net]\noffline = true\n")
    crate(root, "engine/crates/api", "api", '[lib]\npath = "entry.rs"\n', "")
    api = root / "engine/crates/api"
    (api / "src/lib.rs").rename(api / "entry.rs")
    for target in (
        "build.rs",
        "src/bin/tool/main.rs",
        "tests/check.rs",
        "benches/run.rs",
        "examples/demo.rs",
    ):
        (api / target).parent.mkdir(parents=True, exist_ok=True)
        (api / target).write_text("fn main() {}\n")
    (root / "data").mkdir()
    large = root / "data/unrelated.bin"
    large.write_bytes(bytes(4 * 1024 * 1024))
    modules.git(root, "init", "-q")
    modules.git(root, "add", ".")
    modules.git(
        root,
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.invalid",
        "commit",
        "-qm",
        "test: base",
    )
    base = modules.git(root, "rev-parse", "HEAD").strip()

    def size(tree: Path) -> int:
        return sum(
            p.stat().st_size
            for p in tree.rglob("*")
            if p.is_file() and ".git" not in p.parts
        )

    old = tmp_path / "dependency"
    modules.checkout_base(root, old, base, {})
    modules.boundary.require_base_tree(old, base)
    assert size(root) - size(old) >= large.stat().st_size
    policy = modules.graph.Policy()
    assert modules.graph.cache_key(root, policy) == modules.graph.cache_key(old, policy)

    def targets(tree: Path) -> set[Path]:
        package = modules.graph.read_metadata(tree)["packages"][0]
        sources = {Path(target["src_path"]) for target in package["targets"]}
        assert all(path.is_file() for path in sources)
        return {path.resolve().relative_to(tree.resolve()) for path in sources}

    assert targets(old) == targets(root)

    adapted = tmp_path / "adaptation"
    large.write_bytes(b"changed")
    modules.checkout_base(
        root, adapted, base, modules.git_changes.changed_paths(root, base)
    )
    assert not (adapted / "data/unrelated.bin").exists()
    assert not (adapted / "engine/crates/api/entry.rs").exists()


def committed(root: Path, message: str) -> str:
    modules.git(root, "add", ".")
    modules.git(root, *AUTHOR, "commit", "-qm", message)
    return modules.git(root, "rev-parse", "HEAD").strip()


def module_workspace(root: Path, ids: tuple[str, ...]) -> str:
    """A committed workspace whose modules each test the module API, and its commit."""
    toolchain = paths.REPO / "rust-toolchain.toml"
    (root / toolchain.name).write_bytes(toolchain.read_bytes())
    (root / ".gitignore").write_text("target/\n")
    members = ", ".join(f'"modules/{name}/rules"' for name in ids)
    (root / "Cargo.toml").write_text(
        f'[workspace]\nmembers = ["engine/crates/*", {members}]\nresolver = "3"\n'
    )
    crate(
        root,
        "engine/crates/vellum_workspace_hack",
        "vellum_workspace_hack",
        "[lib]\ntest = false\ndoctest = false\n",
        "",
    )
    crate(
        root,
        "engine/crates/vellum_module",
        "vellum_module",
        "",
        "pub fn players() -> u8 { 2 }\n",
    )
    directory = root / "modules"
    directory.mkdir()
    (directory / "clippy.toml").write_text("")
    for name in ids:
        sync.scaffold(directory, name, ("rules",))
        crate(
            root,
            f"modules/{name}/rules",
            manifest.package_name(name, "rules"),
            '[dependencies]\nvellum_module = { path = "../../../engine/crates/vellum_module" }\n'
            + sync.scaffold_lints("rules", directory),
            "#[test]\nfn two_players() { let n: u8 = vellum_module::players(); assert_eq!(n, 2); }\n",
        )
        # The fixture has no crate of generated words, so its module has no build script.
        (directory / name / "rules/build.rs").unlink()
    (root / "data").mkdir()
    (root / "data/modules.json").write_text(
        '{"legacy_built_in":[],"core":[],"main_menu":[],"on_by_default":[],'
        '"switched_off":[]}'
    )
    modules.commands.run_cargo(
        ["cargo", "generate-lockfile", "--offline"], root, dict(os.environ)
    )
    modules.git(root, "init", "-q")
    return committed(root, "test: base")


def module_family() -> dict[str, Any]:
    path = paths.REPO / "ignite/checks/modules.toml"
    return tomllib.loads(path.read_text())["family"]["module"]


def replayed(changed: set[str], checks: list[str]) -> list[str]:
    """The `checks` that Ignite runs on a replay of a landing that edits `changed`: those whose
    name starts with a `gate_inputs` prefix that one of the edited files matches."""
    family = module_family()
    assert family["gate_inputs_run_on_replay"]
    prefixes = tuple(
        prefix
        for prefix, patterns in family["gate_inputs"].items()
        if any(PurePosixPath(p).full_match(x) for p in changed for x in patterns)
    )
    return [check for check in checks if check.startswith(prefixes)]


def test_a_replay_picks_roles_by_the_files_that_decide_how_modules_are_checked() -> (
    None
):
    family = module_family()
    assert set(family["gate_inputs"]["module:"]) == {
        "modules/**",
        "ignite/checks/modules.toml",
        *family["inputs"],
    }


@pytest.mark.skipif(ON_WINDOWS, reason="Windows lints in its own build")
@pytest.mark.parametrize(
    ("edited", "commands"),
    [
        # A card, like this file, is in a crate that the module builds against.
        (API, []),
        ("modules/demo/rules/src/lib.rs", ["check", "test"]),
    ],
)
def test_a_replay_over_a_core_change_runs_cargo_only_for_an_edited_module(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, edited: str, commands: list[str]
) -> None:
    base = module_workspace(tmp_path, ("demo",))
    (tmp_path / "engine/crates/vellum_module/src/kernel.rs").write_text("// Moved.\n")
    staging = committed(tmp_path, "test: change the core")
    modules.git(tmp_path, "checkout", "-q", "--detach", base)
    source = tmp_path / edited
    source.write_text(source.read_text() + "// Edited.\n")
    committed(tmp_path, "test: land")
    modules.git(tmp_path, *AUTHOR, "rebase", "-q", staging)
    monkeypatch.setenv("IGNITE_BASE", staging)

    listed = [check.check for check in modules.listing(tmp_path, "gate")]
    # The gate still lists the role either way.
    assert any(check.startswith("module:demo:rules:") for check in listed)
    selected = replayed({edited}, listed)
    assert "module:boundary" in selected

    real: Callable[..., object] = subprocess.run
    cargo: list[str] = []

    def recording(command: list[str], *args: object, **options: object) -> object:
        if command[0] == "cargo":
            cargo.append(command[1])
        return real(command, *args, **options)

    monkeypatch.setattr(subprocess, "run", recording)
    results = modules.run_checks(tmp_path, selected)
    assert all(result.outcome == "pass" for result in results), results
    assert cargo == commands


def test_a_replay_refuses_a_module_registered_without_its_trailer(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    base = module_workspace(tmp_path, ("demo",))
    (tmp_path / API).write_text("pub fn players() -> u8 { 3 - 1 }\n")
    staging = committed(tmp_path, "test: change the core")
    modules.git(tmp_path, "checkout", "-q", "--detach", base)
    sync.scaffold(tmp_path / "modules", "other", ("rules",))
    (tmp_path / "engine/crates/vellum_module/src/mode.rs").write_text("// Mode.\n")
    committed(tmp_path, "test: register a module")
    modules.git(tmp_path, *AUTHOR, "rebase", "-q", staging)
    monkeypatch.setenv("IGNITE_BASE", staging)

    # The boundary is picked whatever the landing edits, so the replay lists the family.
    assert replayed({"engine/crates/vellum_module/src/mode.rs"}, ["module:boundary"])
    with pytest.raises(ValueError, match="Adapts-Modules"):
        modules.listing(tmp_path, "gate")


@pytest.mark.skipif(ON_WINDOWS, reason="Windows lints in its own build")
def test_a_commit_landed_in_between_that_breaks_a_module_fails_the_replay(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    base = module_workspace(tmp_path, ("demo",))
    (tmp_path / API).write_text("pub fn players() -> u32 { 2 }\n")
    staging = committed(tmp_path, "test: change the module API")
    modules.git(tmp_path, "checkout", "-q", "--detach", base)
    (tmp_path / "modules/demo/words/en-US/module.ftl").write_text("title = Demo\n")
    committed(tmp_path, "test: edit demo")
    role = "module:demo:rules:test"
    before = modules.run(tmp_path, role)
    assert before.outcome == "pass", before.message

    modules.git(tmp_path, *AUTHOR, "rebase", "-q", staging)
    monkeypatch.setenv("IGNITE_BASE", staging)
    real: Callable[..., object] = subprocess.run
    scans: list[str] = []

    def recording(command: list[str], *args: object, **options: object) -> object:
        if command[0] == "git" and command[3] in ("diff", "ls-files"):
            scans.append(command[3])
        return real(command, *args, **options)

    with monkeypatch.context() as patch:
        patch.setattr(subprocess, "run", recording)
        listed = {check.check: check for check in modules.listing(tmp_path, "gate")}
    # One scan of the tree serves both the boundary and the selection.
    assert scans == ["diff", "ls-files"]
    # The landed file is in a crate that the check reads, so the replay runs it again.
    assert f"crate:{listed[role].package}" in listed[role].inputs
    lock = modules.graph.lock_packages(manifest.table(tmp_path / "Cargo.lock"))
    assert "vellum_module" in {
        k[0] for k in modules.closure(lock, listed[role].package)
    }
    after = modules.run(tmp_path, role)
    assert after.outcome == "fail", after.message
    assert "Clippy failed" in after.message


@pytest.mark.skipif(ON_WINDOWS, reason="Windows lints in its own build")
def test_a_replay_shares_cargo_and_keeps_each_modules_verdict(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    base = module_workspace(tmp_path, ("demo", "other"))
    (tmp_path / "notes.txt").write_text("An edit that no module reads.\n")
    committed(tmp_path, "test: unrelated edit")
    monkeypatch.setattr(modules.paths, "REPO", tmp_path)
    # Print the verdicts, as a run by hand does.
    monkeypatch.delenv(RESULTS_ENV, raising=False)
    monkeypatch.setenv("IGNITE_BASE", base)
    real: Callable[..., subprocess.CompletedProcess[str]] = subprocess.run
    cargo: list[str] = []
    tests: list[str] = []
    for name in ("demo", "other"):
        test_dir = tmp_path / "modules" / name / "rules/tests"
        test_dir.mkdir()
        (test_dir / "mode.rs").write_text(f"#[test] fn plays_{name}() {{}}\n")

    def recording(
        command: list[str], *args: object, **options: object
    ) -> subprocess.CompletedProcess[str]:
        result = real(command, *args, **options)
        if command[0] == "cargo":
            cargo.append(command[1])
            if command[1] == "test":
                tests.extend(
                    line
                    for line in result.stdout.splitlines()
                    if line.startswith("test ") and line.endswith(" ... ok")
                )
        return result

    def replay() -> tuple[int, str]:
        cargo.clear()
        tests.clear()
        with monkeypatch.context() as patch:
            patch.setattr(subprocess, "run", recording)
            code = modules.main(
                ["run", "module", "demo:rules:test", "other:rules:test"]
            )
        return code, capsys.readouterr().out

    def verdicts(output: str) -> dict[str, str]:
        return {
            row["check"]: row["outcome"]
            for row in map(
                json.loads, filter(lambda x: x.startswith("{"), output.split("\n"))
            )
            if "check" in row
        }

    code, output = replay()
    assert code == 0, output
    # Clippy uses `cargo check`. Both roles share it and the test invocation.
    assert cargo == ["check", "test"]
    shared_tests = sorted(tests)
    assert "test plays_demo ... ok" in shared_tests
    assert "test plays_other ... ok" in shared_tests

    other = tmp_path / "modules/other/rules"
    manifest_path = other / "Cargo.toml"
    original_manifest = manifest_path.read_text()
    manifest_path.write_text(original_manifest + "\n[features]\nextra = []\n")
    code, output = replay()
    assert code == 0, output
    assert cargo == ["check", "check", "test", "test"]
    assert sorted(tests) == shared_tests

    # Keep the reported pass and rerun just the role with no attributable result.
    manifest_path.write_text(
        original_manifest.replace("[package]\n", "[package]\nautotests = false\n")
        + "\n[lib]\ntest = false\ndoctest = false\n"
    )
    code, output = replay()
    assert code == 1
    assert cargo == ["check", "test", "test"]
    assert verdicts(output) == {
        "module:demo:rules:test": "pass",
        "module:other:rules:test": "fail",
    }
    assert "vellum_module_other_rules: Cargo reported no test results" in output
    manifest_path.write_text(original_manifest)

    # Clippy succeeds, but a test assertion fails for one role.
    test = other / "tests/mode.rs"
    test.write_text(
        "#[test] fn plays_other() { assert_eq!(vellum_module::players(), 3); }\n"
    )
    code, output = replay()
    assert code == 1
    assert cargo == ["check", "test", "test", "test"]
    assert verdicts(output) == {
        "module:demo:rules:test": "pass",
        "module:other:rules:test": "fail",
    }
    assert "test plays_other ... FAILED" in output
    test.write_text("#[test] fn plays_other() {}\n")

    # The base moves, and the replayed module now reaches past the module API.
    modules.git(tmp_path, "checkout", "-q", "--detach", base)
    (tmp_path / API).write_text("pub fn players() -> u8 { 3 - 1 }\n")
    moved = committed(tmp_path, "test: move the base")
    crate(tmp_path, "engine/crates/vellum_kernel", "vellum_kernel", "", "")
    declared = tmp_path / "modules/demo/rules/Cargo.toml"
    declared.write_text(
        declared.read_text().replace(
            "[dependencies]\n",
            '[dependencies]\nvellum_kernel = { path = "../../../engine/crates/vellum_kernel" }\n',
        )
    )
    monkeypatch.setenv("IGNITE_BASE", moved)
    with pytest.raises(ValueError, match="invalid local dependency path"):
        modules.listing(tmp_path, "gate")
    code, output = replay()
    assert code == 1
    assert "invalid local dependency path" in output


@pytest.mark.skipif(ON_WINDOWS, reason="Windows lints in its own build")
def test_mixed_replay_batches_compatible_roles_after_an_incompatible_role(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    module_workspace(tmp_path, ("first", "demo", "other", "targeted"))
    first = tmp_path / "modules/first/rules/Cargo.toml"
    first.write_text(
        first.read_text().replace("{ path =", "{ default-features = false, path =")
    )
    targeted = tmp_path / "modules/targeted/rules/Cargo.toml"
    targeted.write_text(
        targeted.read_text().replace(
            "[dependencies]", "[target.'cfg(unix)'.dependencies]"
        )
    )

    real: Callable[..., subprocess.CompletedProcess[str]] = subprocess.run
    cargo: list[tuple[str, tuple[str, ...]]] = []

    def recording(
        command: list[str], *args: object, **options: object
    ) -> subprocess.CompletedProcess[str]:
        if command[0] == "cargo":
            packages = tuple(
                command[index + 1]
                for index, arg in enumerate(command)
                if arg == "-p" and command[index + 1].startswith("vellum_module_")
            )
            cargo.append((command[1], packages))
        return real(command, *args, **options)

    monkeypatch.setattr(subprocess, "run", recording)
    checks = [
        "module:first:rules:lint",
        "module:demo:rules:test",
        "module:other:rules:test",
        "module:targeted:rules:test",
    ]
    results = modules.run_checks(tmp_path, checks)
    assert [(result.check, result.outcome) for result in results] == [
        (check, "pass") for check in checks
    ], [result.message for result in results]
    first_pkg, demo, other, target = (
        manifest.package_name(module_id, "rules")
        for module_id in ("first", "demo", "other", "targeted")
    )
    assert cargo == [
        ("check", (demo, other)),
        ("check", (first_pkg,)),
        ("check", (target,)),
        ("test", (demo, other)),
        ("test", (target,)),
    ]


def test_the_boundary_reads_each_manifest_once_and_sees_a_changed_module(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    (tmp_path / "Cargo.toml").write_text("[workspace]\n")
    api = tmp_path / "engine/crates/vellum_module"
    api.mkdir(parents=True)
    (api / "Cargo.toml").write_text("")
    (tmp_path / "data").mkdir()
    (tmp_path / "data/modules.json").write_text(
        '{"legacy_built_in":[],"core":[],"main_menu":[],"on_by_default":[],'
        '"switched_off":[]}'
    )
    directory = tmp_path / "modules"
    directory.mkdir()
    sync.scaffold(directory, "demo", ("rules",))
    sync.scaffold(directory, "other", ("rules",))
    sync.write(sync.changes(directory))

    real: Callable[..., str] = Path.read_text
    reads: list[str] = []

    def recording(path: Path, *args: str, **options: str) -> str:
        if path.name == "module.toml":
            reads.append(path.parent.name)
        return real(path, *args, **options)

    with monkeypatch.context() as patch:
        patch.setattr(Path, "read_text", recording)
        first = modules.run(tmp_path, "module:boundary")
    assert first.outcome == "pass", first.message
    assert reads == ["demo", "other"]

    # The next invocation reads the tree again: a new mode makes the registry stale.
    declared = directory / "demo/module.toml"
    declared.write_text(declared.read_text().replace("kind = []", 'kind = ["mode"]'))
    second = modules.run(tmp_path, "module:boundary")
    assert second.outcome == "fail", second.message
    assert "stale generated registry" in second.message


@pytest.mark.parametrize(
    ("adapts", "commands", "traversals"),
    [
        (False, ["merge-base", "diff", "ls-files", "log", "rev-parse"], 0),
        (
            True,
            [
                *("merge-base", "diff", "ls-files"),
                # The base checkout that the adaptation is compared with.
                *("clone", "sparse-checkout", "checkout", "--literal-pathspecs"),
                *("log", "rev-parse"),
            ],
            # The base once to check it out, then each side's changed core crates.
            3,
        ),
    ],
)
def test_the_gate_listing_asks_git_for_each_fact_once(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    adapts: bool,
    commands: list[str],
    traversals: int,
) -> None:
    root = tmp_path / "tree"
    root.mkdir()
    (root / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["engine/crates/*", "modules/*/rules"]\n'
    )
    local = 'version = "0.1.0"\n'
    (root / "Cargo.lock").write_text(
        f'version = 4\n[[package]]\nname = "vellum_module"\n{local}'
        f'[[package]]\nname = "vellum_module_demo_rules"\n{local}'
        'dependencies = ["vellum_module"]\n'
    )
    crate(root, "engine/crates/vellum_module", "vellum_module", "", "")
    (root / "data").mkdir()
    (root / "data/modules.json").write_text(
        '{"legacy_built_in":[],"core":[],"main_menu":[],"on_by_default":[],'
        '"switched_off":[]}'
    )
    directory = root / "modules"
    directory.mkdir()
    sync.scaffold(directory, "demo", ("rules",))
    sync.write(sync.changes(directory))
    author = ("-c", "user.name=Test", "-c", "user.email=test@example.invalid")
    modules.git(root, "init", "-q")
    modules.git(root, "add", ".")
    modules.git(root, *author, "commit", "-qm", "test: base")
    monkeypatch.setenv("IGNITE_BASE", modules.git(root, "rev-parse", "HEAD").strip())

    (root / "engine/crates/vellum_module/src/lib.rs").write_text("pub fn f() {}\n")
    trailer: tuple[str, ...] = ()
    if adapts:
        (directory / "demo/rules/src/lib.rs").write_text("//! Adapted.\n")
        trailer = ("-m", "Adapts-Modules: demo: the API changed")
    modules.git(root, "add", ".")
    modules.git(root, *author, "commit", "-qm", "test: change", *trailer)

    run: Callable[..., object] = subprocess.run
    walk: Callable[..., object] = modules.graph.workspace_crates
    git_commands: list[str] = []
    walks: list[Path] = []

    def recording(command: list[str], *args: object, **options: object) -> object:
        if command[0] == "git":
            # `git -C <tree> <command> ...`
            git_commands.append(command[3])
        return run(command, *args, **options)

    def walking(tree: Path) -> object:
        walks.append(tree)
        return walk(tree)

    with monkeypatch.context() as patch:
        patch.setattr(subprocess, "run", recording)
        patch.setattr(modules.graph, "workspace_crates", walking)
        listed = [check.check for check in modules.listing(root, "gate")]
    assert "module:boundary" in listed
    assert git_commands == commands
    assert len(walks) == traversals
