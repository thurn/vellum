"""A landing's replay runs the `module` check again when a commit that landed in between touches
what it reads, and must fail when that commit breaks a module."""

from __future__ import annotations

import os
import subprocess
import sys
from collections.abc import Callable
from pathlib import Path

import pytest

from vellum_tools import paths
from vellum_tools.ignite import modules
from vellum_tools.modules import manifest, sync

ON_WINDOWS: bool = sys.platform == "win32"
API = "engine/crates/vellum_module/src/lib.rs"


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


@pytest.mark.skipif(ON_WINDOWS, reason="Windows lints in its own build")
def test_a_commit_landed_in_between_that_breaks_a_module_fails_the_replay(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    toolchain = paths.REPO / "rust-toolchain.toml"
    (tmp_path / toolchain.name).write_bytes(toolchain.read_bytes())
    (tmp_path / ".gitignore").write_text("target/\n")
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["engine/crates/*", "modules/demo/rules"]\n'
        'resolver = "3"\n'
    )
    crate(
        tmp_path, "engine/crates/vellum_workspace_hack", "vellum_workspace_hack", "", ""
    )
    crate(
        tmp_path,
        "engine/crates/vellum_module",
        "vellum_module",
        "",
        "pub fn players() -> u8 { 2 }\n",
    )
    directory = tmp_path / "modules"
    (directory / "clippy.toml").parent.mkdir()
    (directory / "clippy.toml").write_text("")
    sync.scaffold(directory, "demo", ("rules",))
    crate(
        tmp_path,
        "modules/demo/rules",
        manifest.package_name("demo", "rules"),
        '[dependencies]\nvellum_module = { path = "../../../engine/crates/vellum_module" }\n'
        + sync.scaffold_lints("rules", directory),
        "#[test]\nfn two_players() { let n: u8 = vellum_module::players(); assert_eq!(n, 2); }\n",
    )
    # The fixture has no crate of generated words, so its module has no build script.
    (directory / "demo/rules/build.rs").unlink()
    (tmp_path / "data").mkdir()
    (tmp_path / "data/modules.json").write_text(
        '{"legacy_built_in":[],"core":[],"main_menu":[],"on_by_default":[],'
        '"switched_off":[]}'
    )
    modules.commands.run_cargo(
        ["cargo", "generate-lockfile", "--offline"], tmp_path, dict(os.environ)
    )

    def commit(message: str) -> str:
        modules.git(tmp_path, "add", ".")
        author = ("-c", "user.name=Test", "-c", "user.email=test@example.invalid")
        modules.git(tmp_path, *author, "commit", "-qm", message)
        return modules.git(tmp_path, "rev-parse", "HEAD").strip()

    modules.git(tmp_path, "init", "-q")
    base = commit("test: base")
    (tmp_path / API).write_text("pub fn players() -> u32 { 2 }\n")
    staging = commit("test: change the module API")
    modules.git(tmp_path, "checkout", "-q", "--detach", base)
    (tmp_path / "modules/demo/words/en-US/module.ftl").write_text("title = Demo\n")
    commit("test: edit demo")
    role = "module:demo:rules:test"
    before = modules.run(tmp_path, role)
    assert before.outcome == "pass", before.message

    author = ("-c", "user.name=Test", "-c", "user.email=test@example.invalid")
    modules.git(tmp_path, *author, "rebase", "-q", staging)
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
