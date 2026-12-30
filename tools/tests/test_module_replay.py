"""What a landing's replay needs from the `module` check: inputs that name no more than the check
reads, and a failure when a commit that landed in between breaks a module."""

from __future__ import annotations

import ast
import sys
import tomllib
from pathlib import Path

import pytest

from vellum_tools import paths
from vellum_tools.ignite import modules
from vellum_tools.modules import manifest, sync

SOURCE: Path = paths.REPO / "tools/src"
API = "engine/crates/vellum_module/src/lib.rs"


def declared_inputs() -> list[str]:
    checks = paths.REPO / "ignite/checks/modules.toml"
    return tomllib.loads(checks.read_text())["family"]["module"]["inputs"]


def declared(path: str) -> bool:
    return any(Path(path).full_match(pattern) for pattern in declared_inputs())


def source_of(name: str) -> Path | None:
    base = SOURCE.joinpath(*name.split("."))
    for path in (base.with_suffix(".py"), base / "__init__.py"):
        if path.is_file():
            return path
    return None


def imported(path: Path) -> set[Path]:
    """The `vellum_tools` files that `path` imports."""
    package = list(path.relative_to(SOURCE).parent.parts)
    names: list[str] = []
    for node in ast.walk(ast.parse(path.read_text(encoding="utf-8"))):
        if isinstance(node, ast.Import):
            names += [alias.name for alias in node.names]
        elif isinstance(node, ast.ImportFrom):
            base = package[: len(package) - node.level + 1] if node.level else []
            module = ".".join([*base, *([node.module] if node.module else [])])
            # `from package import name` reads the submodule, or else the package.
            for alias in node.names:
                submodule = f"{module}.{alias.name}"
                names.append(submodule if source_of(submodule) else module)
    return {p for n in names if n.startswith("vellum_tools") if (p := source_of(n))}


def test_the_module_check_declares_the_python_it_imports() -> None:
    own = SOURCE / "vellum_tools"
    readers = [own / "ignite/modules.py", *(own / "modules").glob("*.py")]
    read = {path for reader in readers for path in (reader, *imported(reader))}
    missing = [
        p.relative_to(paths.REPO).as_posix()
        for p in read
        if not declared(p.relative_to(paths.REPO).as_posix())
    ]
    assert not missing
    assert not declared("tools/src/vellum_tools/audio.py")


def crate(root: Path, directory: str, name: str, extra: str, source: str) -> None:
    (root / directory / "src").mkdir(parents=True, exist_ok=True)
    (root / directory / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n{extra}'
    )
    (root / directory / "src/lib.rs").write_text(source)


@pytest.mark.skipif(sys.platform == "win32", reason="Windows lints in its own build")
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
    crate(tmp_path, "engine/crates/vellum_workspace_hack", "vellum_workspace_hack", "", "")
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
        '{"legacy_built_in":[],"core":["demo"],"main_menu":[],"on_by_default":[],'
        '"switched_off":[]}'
    )
    modules.commands.run_cargo(["cargo", "generate-lockfile", "--offline"], tmp_path, None)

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
    listed = {check.check: check for check in modules.listing(tmp_path, "gate")}
    # The landed file is in a crate that the check reads, so the replay runs it again.
    assert f"crate:{listed[role].package}" in listed[role].inputs
    lock = modules.graph.lock_packages(manifest.table(tmp_path / "Cargo.lock"))
    assert "vellum_module" in {k[0] for k in modules.closure(lock, listed[role].package)}
    after = modules.run(tmp_path, role)
    assert after.outcome == "fail", after.message
    assert "Clippy failed" in after.message
