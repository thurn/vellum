"""The contributor CLI and the gate compare the same generated registry bytes."""

from pathlib import Path
import tomllib

import pytest

from vellum_tools import cli
from vellum_tools.modules import manifest, sync


@pytest.fixture
def root(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    (tmp_path / "Cargo.toml").write_text(
        "[workspace.dependencies]\n"
        'vellum_module_client = { path = "client/crates/vellum_module_client" }\n',
        encoding="utf-8",
    )
    for api in (*manifest.API_PATHS.values(), manifest.BUILD_PATH):
        crate = tmp_path / api
        crate.mkdir(parents=True)
        (crate / "Cargo.toml").write_text("[package]\n", encoding="utf-8")
    modules = tmp_path / "modules"
    modules.mkdir()
    monkeypatch.setattr(sync, "ROOT", modules)
    return modules


def snapshot(root: Path) -> dict[Path, bytes]:
    return {p.relative_to(root): p.read_bytes() for p in root.rglob("*") if p.is_file()}


def scaffold(root: Path, module_id: str = "sample", crate: str = "both") -> Path:
    assert cli.main(["module", "new", module_id, "--crate", crate]) == 0
    return root / module_id


def edit(path: Path, old: str, new: str) -> None:
    source = path.read_text(encoding="utf-8")
    assert old in source
    path.write_text(source.replace(old, new), encoding="utf-8")


def test_scaffold_sync_and_check_are_byte_for_byte(root: Path) -> None:
    registry = root / "registry"
    assert cli.main(["module", "sync", "--check"]) == 1
    assert not registry.exists()

    directory = scaffold(root, "sample-mode")
    config = tomllib.loads((directory / "module.toml").read_text(encoding="utf-8"))
    assert config["id"] == "sample-mode"
    assert config["kind"] == []
    assert config["needs"] == []
    assert (directory / "rules/src/lib.rs").is_file()
    assert (directory / "client/src/lib.rs").is_file()
    for role, api in (("rules", "vellum_module"), ("client", "vellum_module_client")):
        crate = directory / role
        cargo = tomllib.loads((crate / "Cargo.toml").read_text(encoding="utf-8"))
        assert cargo["build-dependencies"] == {
            "vellum_messages_build": {
                "path": "../../../engine/crates/vellum_messages_build"
            }
        }
        assert (crate / "build.rs").read_bytes() == manifest.BUILD_SCRIPT.encode()
        assert (crate / "src/lib.rs").read_text(encoding="utf-8") == (
            f"//! {role.capitalize()} for sample-mode.\n\n"
            "/// Typed messages from this module's Fluent files.\n"
            "pub mod words {\n"
            f"    use {api} as message_api;\n\n"
            '    include!(concat!(env!("OUT_DIR"), "/words.rs"));\n'
            "}\n"
        )
    assert (directory / "words/en-US/module.ftl").is_file()

    original = snapshot(root)
    assert all(b"sample" not in content for content in snapshot(registry).values())
    assert cli.main(["module", "sync"]) == 0
    assert cli.main(["module", "sync", "--check"]) == 0
    assert snapshot(root) == original

    generated = registry / "rules/src/lib.rs"
    stale = generated.read_bytes().replace(b"\n", b"\r\n")
    generated.write_bytes(stale)
    assert cli.main(["module", "sync", "--check"]) == 1
    assert generated.read_bytes() == stale
    assert cli.main(["module", "sync"]) == 0
    assert snapshot(root) == original


def test_registry_order_targets_roles_and_descriptor_ids(root: Path) -> None:
    # Create the last module first and list its targets in reverse order.
    last = scaffold(root, "last-mode")
    edit(last / "module.toml", "kind = []", 'kind = ["mode"]\nclient = true')
    edit(last / "module.toml", "platforms = []", 'platforms = ["windows", "linux"]')
    first = scaffold(root, "first", "rules")
    edit(first / "module.toml", "kind = []", 'kind = ["mode"]')
    badge = scaffold(root, "badge-only", "client")
    edit(badge / "module.toml", "kind = []", "kind = []\nclient = true")
    assert cli.main(["module", "sync"]) == 0

    registry = root / "registry"
    rules = tomllib.loads((registry / "rules/Cargo.toml").read_text(encoding="utf-8"))
    assert list(rules["dependencies"]) == ["vellum_module", "module_first"]
    target = 'cfg(any(target_os = "linux", target_os = "windows"))'
    assert rules["target"][target]["dependencies"] == {
        "module_last_mode": {
            "package": "vellum_module_last_mode_rules",
            "path": "../../last-mode/rules",
        }
    }
    source = (registry / "rules/src/lib.rs").read_text(encoding="utf-8")
    modes = source[source.index("pub static MODES") :]
    assert modes.index("module_first::MODES[0]") < modes.index(
        "module_last_mode::MODES[0]"
    )
    assert f"#[{target}]\n    module_last_mode::MODES[0]," in modes
    assert 'b"last-mode"' in source
    assert "client" not in source
    assert "badge" not in str(rules)

    versions = source[source.index("pub static MODULE_VERSIONS") :]
    assert '("first", env!("VELLUM_MODULE_first"))' in versions
    assert (
        f'#[{target}]\n    ("last-mode", env!("VELLUM_MODULE_last-mode")),' in versions
    )
    assert "badge-only" not in versions
    build = registry / "rules/build.rs"
    generated = build.read_text(encoding="utf-8")
    pairs = 'mode_fingerprints(&[("first", "first"), ("last-mode", "last-mode")])'
    assert pairs in generated
    build.write_text(generated.replace('"last-mode"', '"badge-only"'), encoding="utf-8")
    assert cli.main(["module", "sync", "--check"]) == 1
    assert cli.main(["module", "sync"]) == 0
    assert build.read_text(encoding="utf-8") == generated

    client = (registry / "client/src/lib.rs").read_text(encoding="utf-8")
    assert "module_badge_only::REGISTRATION" in client
    assert "module_last_mode::REGISTRATION" in client
    assert "module_first" not in client
    assert 'b"badge-only"' in client
    assert cli.main(["module", "sync", "--check"]) == 0


def test_registers_each_mode_of_a_module(root: Path) -> None:
    directory = scaffold(root, "pair", "rules")
    edit(
        directory / "module.toml",
        "kind = []",
        'kind = ["mode"]\nmodes = ["pair-teams"]',
    )
    assert cli.main(["module", "sync"]) == 0

    registry = root / "registry/rules"
    source = (registry / "src/lib.rs").read_text(encoding="utf-8")
    # The registry does not build when the crate's `MODES` differs from `module.toml`.
    assert "assert!(module_pair::MODES.len() == 2);" in source
    listed = source[source.index("pub static MODES") :]
    assert "module_pair::MODES[0],\n    module_pair::MODES[1]," in listed
    for mode in ("pair", "pair-teams"):
        assert f'("{mode}", env!("VELLUM_MODULE_{mode}"))' in source
        assert f'("{mode}", "pair")' in source
        assert f'("{mode}", "pair")' in (registry / "build.rs").read_text("utf-8")


@pytest.mark.parametrize(
    ("kind", "modes", "diagnostic"),
    [
        ("[]", '["pair-teams"]', "modes requires kind"),
        ('["mode"]', '["teams"]', "must start with pair-"),
        ('["mode"]', '["pair-"]', "invalid module id"),
        ('["mode"]', '["pair-a", "pair-a"]', "duplicate mode id in modes"),
        ('["mode"]', '["pair-other"]', "duplicate mode id pair-other"),
    ],
)
def test_rejects_invalid_modes(
    root: Path, kind: str, modes: str, diagnostic: str
) -> None:
    directory = scaffold(root, "pair", "rules")
    other = scaffold(root, "pair-other", "rules")
    edit(other / "module.toml", "kind = []", 'kind = ["mode"]')
    edit(directory / "module.toml", "kind = []", f"kind = {kind}\nmodes = {modes}")
    with pytest.raises(ValueError, match=diagnostic):
        sync.wanted(root)


@pytest.mark.parametrize(
    "module_id", ["constructed", "registry", "Sample", "a_b", "a--b", "../x"]
)
def test_new_rejects_invalid_and_reserved_ids(root: Path, module_id: str) -> None:
    assert cli.main(["module", "new", module_id]) == 1
    assert list(root.iterdir()) == []


def test_rejects_duplicate_ids(root: Path) -> None:
    first = scaffold(root, "alpha")
    assert cli.main(["module", "new", "alpha"]) == 1
    other = scaffold(root, "beta")
    (other / "module.toml").write_bytes((first / "module.toml").read_bytes())
    with pytest.raises(ValueError, match="duplicate module id 'alpha'"):
        sync.wanted(root)


@pytest.mark.parametrize(
    ("old", "new", "diagnostic"),
    [
        ("needs = []", 'needs = ["other"]', "needs must be empty"),
        ("kind = []", 'kind = ["add-on"]', "unsupported module kind"),
        ("kind = []", 'kind = ["mod"]', "unsupported module kind"),
        ("platforms = []", 'platforms = ["freebsd"]', "unsupported targets freebsd"),
        ('id = "sample"', 'id = "another"', "must match directory"),
        ("kind = []", "kind = []\ncore = true", "unknown manifest fields core"),
    ],
)
def test_invalid_module_leaves_registry_untouched(
    root: Path, old: str, new: str, diagnostic: str, capsys: pytest.CaptureFixture[str]
) -> None:
    directory = scaffold(root)
    original = snapshot(root / "registry")
    edit(directory / "module.toml", old, new)
    assert cli.main(["module", "sync"]) == 1
    assert diagnostic in capsys.readouterr().err
    assert cli.main(["module", "sync", "--check"]) == 1
    assert snapshot(root / "registry") == original


def test_rejects_registration_without_its_crate(root: Path) -> None:
    client = scaffold(root, "bad-mode", "client")
    edit(client / "module.toml", "kind = []", 'kind = ["mode"]')
    with pytest.raises(ValueError, match="mode requires a rules crate"):
        sync.wanted(root)
    edit(client / "module.toml", 'kind = ["mode"]', "kind = []")
    rules = scaffold(root, "bad-client", "rules")
    edit(rules / "module.toml", "kind = []", "kind = []\nclient = true")
    with pytest.raises(ValueError, match="client registration requires a client crate"):
        sync.wanted(root)


@pytest.mark.parametrize(
    ("extra", "diagnostic"),
    [
        ('[lib]\npath = "../client/src/lib.rs"\n', "invalid local source path"),
        (
            '[[bin]]\nname = "outside"\npath = "../../outside.rs"\n',
            "invalid local source path",
        ),
        ('[lib]\npath = "missing.rs"\n', "invalid local source path"),
        (
            "[target.'cfg(target_os = \"linux\")'.dependencies]\n"
            'renamed = { package = "vellum_module_client", path = "../client", optional = true }\n',
            "invalid local dependency path",
        ),
        (
            "[build-dependencies.renamed]\n"
            'package = "vellum_module"\npath = "../../../engine/crates/vellum_module"\n',
            "build-dependencies must name the generated build helper",
        ),
        (
            "[dev-dependencies]\nvellum_module_client = { workspace = true }\n",
            "invalid local dependency path",
        ),
    ],
)
def test_rejects_invalid_crate_paths(root: Path, extra: str, diagnostic: str) -> None:
    directory = scaffold(root)
    path = directory / "rules/Cargo.toml"
    with path.open("a", encoding="utf-8") as cargo:
        cargo.write(f"\n{extra}")
    with pytest.raises(ValueError, match=diagnostic):
        sync.wanted(root)


def test_client_can_use_its_workspace_api_and_test_helpers(root: Path) -> None:
    directory = scaffold(root, crate="client")
    cargo = directory / "client/Cargo.toml"
    edit(
        cargo,
        'vellum_module_client = { path = "../../../client/crates/vellum_module_client" }',
        "vellum_module_client.workspace = true",
    )
    with cargo.open("a", encoding="utf-8") as file:
        file.write(
            "\n[dev-dependencies]\n"
            'fixture = { package = "vellum_module_client_testing",'
            ' path = "../../../client/crates/vellum_module_client_testing" }\n'
        )
    assert sync.changes(root) == {}


def test_rejects_conflicting_package_names(root: Path) -> None:
    scaffold(root, "first")
    other = scaffold(root, "second")
    edit(
        other / "rules/Cargo.toml",
        "vellum_module_second_rules",
        "vellum_module_first_rules",
    )
    with pytest.raises(ValueError, match="conflicting package name"):
        sync.wanted(root)


@pytest.mark.parametrize(
    ("filename", "diagnostic"),
    [("src/build.rs", "own build script"), ("AGENTS.md", "module instructions")],
)
def test_rejects_module_build_scripts_and_instructions(
    root: Path, filename: str, diagnostic: str
) -> None:
    directory = scaffold(root)
    (directory / "rules" / filename).touch()
    with pytest.raises(ValueError, match=diagnostic):
        sync.wanted(root)


@pytest.mark.parametrize("role", ["rules", "client"])
def test_rejects_edited_or_missing_generated_build_script(
    root: Path, role: str, capsys: pytest.CaptureFixture[str]
) -> None:
    script = scaffold(root) / role / "build.rs"
    original = snapshot(root / "registry")
    script.write_bytes(script.read_bytes().replace(b"\n", b"\r\n"))
    for verb in (["module", "sync", "--check"], ["module", "sync"]):
        assert cli.main(verb) == 1
        assert (
            f"{script}: module build script differs from the generated template"
            in capsys.readouterr().err
        )
    assert snapshot(root / "registry") == original

    script.unlink()
    assert cli.main(["module", "sync", "--check"]) == 1
    assert f"{script}: missing generated build script" in capsys.readouterr().err


def test_rejects_disabled_generated_build_script(root: Path) -> None:
    directory = scaffold(root, crate="rules")
    path = directory / "rules/Cargo.toml"
    edit(path, "[package]", "[package]\nbuild = false")
    with pytest.raises(ValueError, match="cannot override its generated build script"):
        sync.wanted(root)


def test_accepts_scaffold_created_before_build_scripts(root: Path) -> None:
    crate = scaffold(root, crate="rules") / "rules"
    (crate / "build.rs").unlink()
    path = crate / "Cargo.toml"
    path.write_text(
        path.read_text(encoding="utf-8").split("\n[build-dependencies]", 1)[0],
        encoding="utf-8",
    )
    (crate / "src/lib.rs").write_text("//! Rules for sample.\n", encoding="utf-8")
    assert cli.main(["module", "sync", "--check"]) == 0


def test_rejects_symlinks_before_reading_or_writing_outputs(root: Path) -> None:
    directory = scaffold(root)
    generated = root / "registry/rules/src/lib.rs"
    external = root.parent / "external.rs"
    external.write_text("outside\n", encoding="utf-8")
    link = directory / "rules/src/link.rs"
    try:
        link.symlink_to(external)
    except OSError:
        pytest.skip("creating symlinks requires privileges on this host")
    with pytest.raises(ValueError, match="symlinks and junctions"):
        sync.changes(root)
    link.unlink()
    generated.unlink()
    generated.symlink_to(external)
    assert cli.main(["module", "sync"]) == 1
    assert external.read_bytes() == b"outside\n"
