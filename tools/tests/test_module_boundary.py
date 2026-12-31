"""Exercise the module gate against small real Git diffs."""

import json
import subprocess
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import git_changes, paths
from vellum_tools.ignite import modules
from vellum_tools.modules import boundary, commands, sync


def git(root: Path, *args: str) -> str:
    return subprocess.check_output(["git", "-C", str(root), *args], text=True).strip()


def put(root: Path, name: str, contents: str) -> Path:
    path = root / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(contents, encoding="utf-8")
    return path


API = "engine/crates/vellum_module"
SOURCE = "modules/demo/rules/src/lib.rs"
Trees = tuple[Path, Path]


@pytest.fixture
def trees(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Trees:
    root = tmp_path / "proposed"
    old = tmp_path / "base"
    root.mkdir()
    git(root, "init", "-q")
    git(root, "config", "user.name", "Test")
    git(root, "config", "user.email", "test@example.invalid")
    put(
        root,
        "Cargo.toml",
        f'[workspace]\nmembers = ["{API}", "modules/*/rules"]\n',
    )
    put(root, f"{API}/Cargo.toml", '[package]\nname = "vellum_module"\n')
    put(root, f"{API}/src/lib.rs", "pub fn setup() {}\n")
    put(
        root,
        "Cargo.lock",
        """version = 4
[[package]]
name = "vellum_module"
version = "0.1.0"
[[package]]
name = "vellum_module_demo_rules"
version = "0.1.0"
dependencies = ["vellum_module"]
""",
    )
    put(root, "data/module-rules-dependencies.toml", "package = []\n")
    (root / "modules").mkdir()
    sync.scaffold(root / "modules", "demo", ("rules",))
    git(root, "add", ".")
    git(root, "commit", "-qm", "test: base")
    monkeypatch.setenv("IGNITE_BASE", git(root, "rev-parse", "HEAD"))
    git(root, "worktree", "add", "-qd", str(old))
    return root, old


def commit(root: Path, trailer: str) -> None:
    git(root, "add", ".")
    git(root, "commit", "-qm", "test: update module", "-m", trailer)


def module_policy(root: Path, **overrides: list[str]) -> Path:
    data = {
        "legacy_built_in": ["commander"],
        "core": ["commander"],
        "main_menu": ["commander", "demo"],
        "on_by_default": [],
        "switched_off": [],
        **overrides,
    }
    return put(root, "data/modules.json", json.dumps(data))


def test_module_policy_accepts_builtin_and_registered_modes(trees: Trees) -> None:
    root, _ = trees
    path = root / "modules/demo/module.toml"
    path.write_text(path.read_text().replace("kind = []", 'kind = ["mode"]'))
    sync.write(sync.changes(root / "modules"))
    module_policy(root)
    assert modules.run(root, "module:boundary").outcome == "pass"
    module_policy(root, main_menu=["commander"], switched_off=["demo"])
    assert modules.run(root, "module:boundary").outcome == "pass"


@pytest.mark.parametrize(
    ("overrides", "error"),
    [
        ({}, "unsupported main_menu entries: demo"),
        ({"core": ["demo"]}, "unsupported core entries: demo"),
        ({"main_menu": ["commander", "commander"]}, "duplicate module ID in main_menu"),
        ({"switched_off": ["commander"]}, "switched_off conflicts"),
        ({"on_by_default": ["commander"]}, "requires background module support"),
        ({"main_menu": ["constructed"]}, "reserved module id"),
        ({"legacy_built_in": ["dandan"]}, "invalid legacy built-in"),
        ({"unknown_field": []}, "expected exactly these fields"),
    ],
)
def test_module_policy_rejects_invalid_core_policy(
    trees: Trees, overrides: dict[str, list[str]], error: str
) -> None:
    root, _ = trees
    module_policy(root, **overrides)
    result = modules.run(root, "module:boundary")
    assert result.outcome == "fail"
    assert error in result.message


def test_module_policy_lists_modes_in_the_menu_and_switches_off_modules(
    trees: Trees,
) -> None:
    root, _ = trees
    path = root / "modules/demo/module.toml"
    path.write_text(
        path.read_text().replace("kind = []", 'kind = ["mode"]\nmodes = ["demo-teams"]')
    )
    sync.write(sync.changes(root / "modules"))
    module_policy(root, main_menu=["commander", "demo-teams"])
    assert modules.run(root, "module:boundary").outcome == "pass"
    for overrides, error in (
        ({"core": ["demo-teams"]}, "unsupported core entries: demo-teams"),
        (
            {"main_menu": ["demo-teams"], "switched_off": ["demo"]},
            "switched_off conflicts",
        ),
        (
            {"main_menu": [], "switched_off": ["demo-teams"]},
            "unsupported switched_off entries: demo-teams",
        ),
    ):
        module_policy(root, **overrides)
        result = modules.run(root, "module:boundary")
        assert result.outcome == "fail"
        assert error in result.message


def test_module_policy_rejects_duplicate_fields(trees: Trees) -> None:
    root, _ = trees
    path = module_policy(root)
    path.write_text(path.read_text().replace('"core":', '"core":[],"core":', 1))
    result = modules.run(root, "module:boundary")
    assert result.outcome == "fail"
    assert "duplicate field 'core'" in result.message


def compare(trees: Trees, expected: boundary.Classification) -> None:
    root, old = trees
    base = git(old, "rev-parse", "HEAD")
    assert boundary.check(root, old, base=base) == expected
    assert modules.verify(root, base, git_changes.changed_paths(root, base)) == expected


def compare_failure(trees: Trees, message: str) -> None:
    root, old = trees
    base = git(old, "rev-parse", "HEAD")
    with pytest.raises(ValueError, match=message):
        boundary.check(root, old, base=base)
    with pytest.raises(ValueError, match=message):
        modules.verify(root, base, git_changes.changed_paths(root, base))


def update_base(trees: Trees) -> None:
    root, old = trees
    commit(root, "")
    git(old, "checkout", "-q", "--detach", git(root, "rev-parse", "HEAD"))


def register(root: Path, name: str) -> None:
    path = root / "modules" / name / "module.toml"
    path.write_text(path.read_text().replace("kind = []", 'kind = ["mode"]'))
    sync.write(sync.changes(root / "modules"))


@pytest.mark.parametrize("change", ["add", "remove", "replace"])
def test_core_registration_changes(trees: Trees, change: str) -> None:
    root, _ = trees
    ids = []
    if change != "add":
        register(root, "demo")
        update_base(trees)
        git(root, "rm", "-qr", "modules/demo")
        sync.write(sync.changes(root / "modules"))
        ids.append("demo")
    if change != "remove":
        sync.scaffold(root / "modules", "other", ("rules",))
        register(root, "other")
        ids.append("other")
    module_policy(
        root, main_menu=["commander", "other"] if change != "remove" else ["commander"]
    )
    commit(root, f"Adapts-Modules: {', '.join(ids)}: update the registered modes")
    compare(trees, boundary.Classification("core", tuple(ids)))


@pytest.mark.parametrize("adapted", ["other", "demo"])
def test_gate_checks_new_registration(
    trees: Trees,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    adapted: str,
) -> None:
    root, old = trees
    put(root, "modules/clippy.toml", "")
    module_policy(root, main_menu=["commander"])
    update_base(trees)
    base = git(old, "rev-parse", "HEAD")
    monkeypatch.setenv("IGNITE_BASE", base)
    monkeypatch.setattr(paths, "REPO", root)
    monkeypatch.setattr(paths, "ENGINE", root / "engine")

    sync.scaffold(root / "modules", "other", ("rules",))
    register(root, "other")
    module_policy(root, main_menu=["commander", "other"])
    package = "vellum_module_other_rules"
    lock = root / "Cargo.lock"
    lock.write_text(
        lock.read_text() + f'[[package]]\nname = "{package}"\nversion = "0.1.0"\n'
        'dependencies = ["vellum_module"]\n'
    )
    commit(root, f"Adapts-Modules: {adapted}: register a new mode")

    calls: list[list[str]] = []
    module_dir: Path = root / "modules"

    def spy(
        args: list[str], cwd: Path, env: dict[str, str]
    ) -> subprocess.CompletedProcess[str]:
        calls.append(args)
        output = "test result: ok. 1 passed;"
        if "--all-targets" in args:
            module_id = args[-1].split("_")[2]
            artifact = module_dir / module_id / "rules/Cargo.toml"
            output = (
                json.dumps(
                    {"reason": "compiler-artifact", "manifest_path": str(artifact)}
                )
                + '\n{"reason":"build-finished","success":true}'
            )
        return subprocess.CompletedProcess(args, 0, output, "")

    check: Callable[..., None] = commands.check

    def record(
        root: Path,
        module_id: str,
        *,
        role_only: str,
        run_tests: bool,
        setup: commands.Setup | None,
    ) -> None:
        check(
            root,
            module_id,
            spy,
            role_only=role_only,
            run_tests=run_tests,
            setup=setup,
        )

    monkeypatch.setattr(commands, "check", record)
    status = modules.main(["list", "module", "gate"])
    listing = capsys.readouterr()
    if adapted == "demo":
        assert status == 2
        assert listing.out == ""
        assert listing.err == (
            "module boundary: Adapts-Modules must name exactly the edited modules: other\n"
        )
        assert calls == []
        return

    assert status == 0
    assert listing.err == ""
    compare(trees, boundary.Classification("core", ("other",)))
    entries = [json.loads(line) for line in listing.out.splitlines()]
    assert [(entry["check"], entry.get("package")) for entry in entries] == [
        ("module:boundary", None),
        ("module:demo:rules:lint", "vellum_module_demo_rules"),
        ("module:other:rules:test", package),
    ]
    for entry in entries:
        result = modules.run(root, entry["check"])
        assert result.outcome == "pass", result.message
    assert [args[-1] for args in calls if "--all-targets" in args] == [
        "vellum_module_demo_rules",
        package,
    ]
    assert [args[-1] for args in calls if args[1] == "test"] == [package]
    assert len(calls) == 3
    assert all({"--locked", "--all-features"} <= set(args) for args in calls)


@pytest.mark.parametrize(
    ("missing", "message"),
    [
        ("modules/demo/module.toml", "missing manifest"),
        ("modules/registry/rules/src/lib.rs", "stale generated registry"),
        (f"{API}/Cargo.toml", "invalid local dependency path"),
    ],
)
def test_missing_input_in_base_fails_closed(
    trees: Trees, missing: str, message: str
) -> None:
    root, _ = trees
    git(root, "rm", "-q", missing)
    update_base(trees)
    git(root, "checkout", "HEAD^", "--", missing)
    register(root, "demo")
    put(root, f"{API}/src/lib.rs", "pub fn changed() {}")
    commit(root, "Adapts-Modules: demo: change the setup API")
    compare_failure(trees, message)


def test_renamed_core_input_only_existed_in_base(trees: Trees) -> None:
    root, _ = trees
    path = f"{API}/resources/input[1].txt"
    put(root, path, "old input")
    update_base(trees)
    git(root, "mv", path, "outside.txt")
    put(root, SOURCE, "// Stop using the old input.\n")
    commit(root, "Adapts-Modules: demo: remove the old input")
    compare(trees, boundary.Classification("core", ("demo",)))


def test_isolated_edit(trees: Trees) -> None:
    root, _ = trees
    compare(trees, boundary.Classification("core"))
    put(root, SOURCE, "// New module implementation\n")
    compare(trees, boundary.Classification("module", ("demo",)))


def test_rename_outside_module(trees: Trees) -> None:
    root, old = trees
    git(root, "mv", "modules/demo/words/en-US/module.ftl", "outside.ftl")
    with pytest.raises(ValueError, match="must name exactly"):
        boundary.check(root, old)


@pytest.mark.parametrize(
    ("path", "message"),
    [
        ("modules/demo/rules/build.rs", "differs from the generated template"),
        ("modules/demo/rules/.clippy.toml", "local Cargo or Clippy configuration"),
        ("modules/demo/rules/.agents/example/SKILL.md", "module instructions"),
        ("modules/registry/rules/src/lib.rs", "stale generated registry"),
        ("misc.txt", "must name exactly"),
    ],
)
def test_rejects_extra_inputs(trees: Trees, path: str, message: str) -> None:
    root, old = trees
    put(root, SOURCE, "// Updated\n")
    put(root, path, "// Unapproved\n")
    with pytest.raises(ValueError, match=message):
        boundary.check(root, old)


def test_registry_only_edit(trees: Trees) -> None:
    root, old = trees
    put(root, "modules/registry/rules/src/lib.rs", "// Edited\n")
    with pytest.raises(ValueError, match="require an edited module"):
        boundary.check(root, old)


def test_registry_generator_update_requires_current_outputs(trees: Trees) -> None:
    root, _ = trees
    build = "modules/registry/rules/build.rs"
    put(root, build, "// Previous generator output\n")
    git(root, "add", build)
    git(root, "commit", "-qm", "test: previous registry generator")
    base = git(root, "rev-parse", "HEAD")

    put(root, "tools/src/vellum_tools/modules/sync.py", "# Updated generator\n")
    put(root, build, "// Hand-edited registry\n")
    with pytest.raises(ValueError, match="stale generated registry"):
        boundary.check(root, base=base)

    sync.write(sync.changes(root / "modules"))
    assert boundary.check(root, base=base) == boundary.Classification("core")


def test_new_registry_generator_adapts_modules_over_an_old_base(trees: Trees) -> None:
    root, old = trees
    # The base's registry is what its own generator wrote.
    put(root, "modules/registry/rules/build.rs", "// Previous generator output\n")
    update_base(trees)

    put(root, "tools/src/vellum_tools/modules/sync.py", "# Updated generator\n")
    put(root, SOURCE, "// Adapt to the new registry\n")
    put(root, f"{API}/src/lib.rs", "pub fn setup_modes() {}\n")
    sync.write(sync.changes(root / "modules"))
    commit(root, "Adapts-Modules: demo: export a list of modes")
    base = git(old, "rev-parse", "HEAD")
    assert boundary.check(root, old, base=base) == boundary.Classification(
        "core", ("demo",)
    )


@pytest.mark.parametrize(
    "trailer", ["Adapts-Modules: demo: use new setup", "Adapts-Modules:"]
)
def test_isolated_rejects_trailer(trees: Trees, trailer: str) -> None:
    root, old = trees
    put(root, SOURCE, "// Updated\n")
    commit(root, trailer)
    with pytest.raises(ValueError, match="no adaptation trailer|requires module IDs"):
        boundary.check(root, old)


def test_core_adaptation_uses_base_side_of_removed_input(trees: Trees) -> None:
    root, _ = trees
    (root / API / "src/lib.rs").unlink()
    put(root, SOURCE, "// Adapt to new setup\n")
    commit(root, "Adapts-Modules: demo: remove use of the old setup API")
    compare(trees, boundary.Classification("core", ("demo",)))


@pytest.mark.parametrize(
    ("trailer", "message"),
    [
        ("Adapts-Modules: demo: unrelated edit", "no changed core input"),
        ("Adapts-Modules: demo, another: unrelated edit", "must name exactly"),
    ],
)
def test_core_rejects_unrelated_or_extra_declarations(
    trees: Trees, trailer: str, message: str
) -> None:
    root, _ = trees
    put(root, SOURCE, "// Updated\n")
    put(root, "misc.txt", "Unrelated\n")
    commit(root, trailer)
    compare_failure(trees, message)


def test_lock_change_requires_graph_validation(trees: Trees) -> None:
    root, _ = trees
    put(root, SOURCE, "// Updated\n")
    lock = root / "Cargo.lock"
    lock.write_text(
        lock.read_text().replace(
            'name = "vellum_module"\nversion = "0.1.0"',
            'name = "vellum_module"\nversion = "0.2.0"',
        )
    )
    compare_failure(trees, "unrelated Cargo.lock changes")


SAVE_DIRECTORY = "modules/demo/saves"
SAVE_SCHEMA = f"{SAVE_DIRECTORY}/schema.toml"
FIRST_SAVE = f"{SAVE_DIRECTORY}/first.json"
FIRST_CONTENT = '{"version":1,"data":{"name":"demo"}}'


@pytest.fixture
def save_history(trees: Trees, monkeypatch: pytest.MonkeyPatch) -> tuple[Path, str]:
    root, _ = trees
    put(root, SAVE_SCHEMA, 'version = 1\nsources = ["rules/src/lib.rs"]\n')
    put(root, FIRST_SAVE, FIRST_CONTENT)
    assert boundary.check(root) == boundary.Classification("module", ("demo",))
    commit(root, "")
    base = git(root, "rev-parse", "HEAD")
    monkeypatch.setenv("IGNITE_BASE", base)
    return root, base


@pytest.mark.parametrize("edit", ["delete", "mutate", "move"])
def test_frozen_samples_are_immutable(
    save_history: tuple[Path, str], edit: str
) -> None:
    root, base = save_history
    if edit == "delete":
        (root / FIRST_SAVE).unlink()
    elif edit == "mutate":
        put(root, FIRST_SAVE, FIRST_CONTENT + "\n")
    else:
        git(root, "mv", FIRST_SAVE, f"{SAVE_DIRECTORY}/renamed.json")
    with pytest.raises(ValueError, match="frozen save sample was changed or removed"):
        boundary.check(root, base=base)


@pytest.mark.parametrize(
    ("declaration", "new_version", "reason"),
    [
        ("version = 3\nmigrations = [[1, 2]]", 3, "missing migration 2 to 3"),
        ("version = 2\nmigrations = [[1, 2]]", 1, "missing sample for save version 2"),
        ("version = true", 1, "expected an integer save version"),
    ],
)
def test_save_history_requires_versions_and_migrations(
    save_history: tuple[Path, str], declaration: str, new_version: int, reason: str
) -> None:
    root, base = save_history
    put(root, SAVE_SCHEMA, declaration + '\nsources = ["rules/src/lib.rs"]\n')
    put(root, f"{SAVE_DIRECTORY}/next.json", f'{{"version":{new_version},"data":{{}}}}')
    with pytest.raises(ValueError, match=reason):
        boundary.check(root, base=base)


def test_save_history_accepts_a_migration_with_a_new_example(
    save_history: tuple[Path, str],
) -> None:
    root, base = save_history
    put(
        root,
        SAVE_SCHEMA,
        'version = 2\nmigrations = [[1, 2]]\nsources = ["rules/src/lib.rs"]\n',
    )
    put(root, f"{SAVE_DIRECTORY}/next.json", '{"version":2,"data":{"title":"demo"}}')
    assert boundary.check(root, base=base) == boundary.Classification(
        "module", ("demo",)
    )


def test_compatible_save_shape_change_needs_a_new_example(
    save_history: tuple[Path, str],
) -> None:
    root, base = save_history
    put(root, SOURCE, "struct Save { name: String, note: Option<String> }")
    with pytest.raises(ValueError, match="requires a new example for save version 1"):
        boundary.check(root, base=base)
    example = f"{SAVE_DIRECTORY}/with-note.json"
    put(root, example, FIRST_CONTENT + "\n")
    with pytest.raises(ValueError, match="requires a new example for save version 1"):
        boundary.check(root, base=base)
    put(root, example, '{"version":1,"data":{"name":"demo","note":"optional"}}')
    assert boundary.check(root, base=base) == boundary.Classification(
        "module", ("demo",)
    )


def test_gameplay_exception_cannot_excuse_unreadable_sample(
    save_history: tuple[Path, str],
) -> None:
    root, base = save_history
    put(
        root,
        f"{SAVE_DIRECTORY}/breaks.json",
        '[{"file":"new.json","reason":"rules fix"}]',
    )
    put(root, f"{SAVE_DIRECTORY}/new.json", '{"version":1,"data":')
    with pytest.raises(ValueError, match="new.json: unreadable save sample"):
        boundary.check(root, base=base)
