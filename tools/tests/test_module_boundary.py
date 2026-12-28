"""Exercise the module gate against small real Git diffs."""

import subprocess
from pathlib import Path

import pytest

from vellum_tools.modules import boundary, sync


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


def test_isolated_edit(trees: Trees) -> None:
    root, old = trees
    put(root, SOURCE, "// New module implementation\n")
    assert boundary.check(root, old) == boundary.Classification("module", ("demo",))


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
    root, old = trees
    (root / API / "src/lib.rs").unlink()
    put(root, SOURCE, "// Adapt to new setup\n")
    commit(root, "Adapts-Modules: demo: remove use of the old setup API")
    assert boundary.check(root, old) == boundary.Classification("core", ("demo",))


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
    root, old = trees
    put(root, SOURCE, "// Updated\n")
    put(root, "misc.txt", "Unrelated\n")
    commit(root, trailer)
    with pytest.raises(ValueError, match=message):
        boundary.check(root, old)


def test_lock_change_requires_graph_validation(trees: Trees) -> None:
    root, old = trees
    put(root, SOURCE, "// Updated\n")
    lock = root / "Cargo.lock"
    lock.write_text(
        lock.read_text().replace(
            'name = "vellum_module"\nversion = "0.1.0"',
            'name = "vellum_module"\nversion = "0.2.0"',
        )
    )
    with pytest.raises(ValueError, match="unrelated Cargo.lock changes"):
        boundary.check(root, old)
