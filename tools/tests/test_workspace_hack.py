"""Every Rust workspace package, built alone, gives each dependency the whole workspace's
features (`vellum_tools.workspace_hack` says why). When a package differs, Ignite builds the
whole workspace's test binaries for a change that only needs that package's.
"""

import os
import subprocess
import sys
from pathlib import Path

import pytest

from vellum_tools import rustc_host, workspace, workspace_hack
from vellum_tools.client import recovery_smoke


def test_a_feature_moving_from_the_host_to_the_target_changes_the_resolution() -> None:
    tree = """root v1.0.0|
|-- dep v1.0.0|{target}
|-- derive v1.0.0 (proc-macro)|
|   `-- dep v1.0.0|{host}
[build-dependencies]
`-- dep v1.0.0|{host} (*)
"""
    whole = workspace_hack.parse_feature_tree(
        tree.format(host="host-feature", target="target-feature")
    )
    swapped = tree.format(host="target-feature", target="host-feature")
    assert workspace_hack.compare(
        workspace_hack.parse_feature_tree(swapped), whole
    ) == {
        ("host", "dep v1.0.0"): ("target-feature", "host-feature"),
        ("target", "dep v1.0.0"): ("host-feature", "target-feature"),
    }


@pytest.mark.parametrize(
    "native, other",
    [("macos", "windows"), ("windows", "macos"), ("linux", "macos")],
)
def test_regenerating_native_tables_preserves_the_other_platform(
    native: str, other: str
) -> None:
    other_tables = workspace_hack.dependency_tables(
        other, {("shared", "1.2.3"): {"other"}}
    )
    previous = workspace_hack.manifest(
        workspace_hack.HEADER, other, {("shared", "1.2.3"): {"other"}}
    )
    previous = workspace_hack.manifest(previous, native, {("old", "1.0.0"): {"native"}})
    updated = workspace_hack.manifest(previous, native, {("new", "2.0.0"): {"native"}})
    assert other_tables in updated
    assert (
        workspace_hack.dependency_tables(native, {("new", "2.0.0"): {"native"}})
        in updated
    )
    assert "old =" not in updated


def package(directory: Path, name: str, extra: str = "") -> None:
    (directory / name / "src").mkdir(parents=True)
    (directory / name / "src" / "lib.rs").write_text("", encoding="utf-8")
    (directory / name / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "1.0.0"\nedition = "2021"\n{extra}',
        encoding="utf-8",
    )


def test_module_tests_reuse_core_helper_features_without_unifying_module_features(
    tmp_path: Path,
) -> None:
    engine = tmp_path / "engine"
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["engine/*", "modules/*"]\nresolver = "3"\n',
        encoding="utf-8",
    )
    package(engine, "helper", "[features]\nfixtures = []\nmodule = []\n")
    package(
        engine,
        "core",
        '[dev-dependencies]\nhelper = { path = "../helper", features = ["fixtures"] }\n',
    )
    module = "vellum_module_sample_rules"
    package(
        tmp_path / "modules",
        module,
        "[dev-dependencies]\n"
        'helper = { path = "../../engine/helper", features = ["fixtures"] }\n'
        "[target.'cfg(target_os = \"linux\")'.dev-dependencies]\n"
        'helper = { path = "../../engine/helper", features = ["module"] }\n'
        '[build-dependencies]\nhelper = { path = "../../engine/helper" }\n',
    )
    subprocess.run(
        ["cargo", "generate-lockfile", "--offline"], cwd=tmp_path, check=True
    )
    selection = workspace.core_scope(tmp_path)
    baseline = workspace_hack.feature_tree(selection, workspace=engine)
    for target in ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"):
        core = workspace_hack.feature_tree(selection, workspace=engine, target=target)
        assert core == baseline
        module_test = workspace_hack.module_test_features(
            module, workspace=engine, target=target
        )
        helper = next(
            name
            for side, name in core
            if side == "target" and name.startswith("helper ")
        )
        assert core["target", helper] == "fixtures"
        assert module_test["host", helper] == ""
        assert ("host", helper) not in core
        expected = (
            {("target", helper): ("fixtures,module", "fixtures")}
            if target == "x86_64-unknown-linux-gnu"
            else {}
        )
        assert workspace_hack.compare(module_test, core) == expected
        whole = workspace_hack.feature_tree(
            ["--workspace"], workspace=engine, target=target
        )
        assert workspace_hack.compare(whole, core) == expected


@pytest.mark.parametrize("platform", workspace_hack.PLATFORMS)
def test_another_platforms_build_dependencies_resolve_on_the_host(
    tmp_path: Path, platform: str
) -> None:
    """A platform's `build-dependencies` table reaches the resolution of a build script only
    when Cargo takes that platform for its host."""
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["root", "helper"]\nresolver = "2"\n', encoding="utf-8"
    )
    package(tmp_path, "helper", "[features]\nextra = []\n")
    package(
        tmp_path,
        "root",
        f"[target.'cfg(target_os = \"{platform}\")'.build-dependencies]\n"
        'helper = { path = "../helper", features = ["extra"] }\n',
    )
    (tmp_path / "root" / "build.rs").write_text("fn main() {}\n", encoding="utf-8")
    before = dict(os.environ)

    with workspace_hack.as_host(platform) as target:
        found = workspace_hack.feature_tree(
            ["-p", "root"], workspace=tmp_path, target=target, update_lock=True
        )

    hosted = {
        features
        for (side, name), features in found.items()
        if side == "host" and name.startswith("helper ")
    }
    assert hosted == {"extra"}
    assert dict(os.environ) == before


def test_the_stand_in_rustc_claims_the_other_host() -> None:
    host = "x86_64-pc-windows-msvc"
    assert rustc_host.version("release: 1.0\nhost: real\n", host) == (
        f"release: 1.0\nhost: {host}\n"
    )
    assert rustc_host.arguments(["--print", "cfg"], host)[-2:] == ["--target", host]
    assert rustc_host.arguments(["--target", "t"], host) == ["--target", "t"]
    assert rustc_host.arguments(["--target=t"], host) == ["--target=t"]


def test_every_package_alone_has_the_whole_workspaces_features() -> None:
    if sys.platform not in workspace_hack.NATIVE_TARGETS:
        pytest.skip("the hack crate lists macOS, Windows and Linux dependencies")
    found = workspace_hack.differences()
    assert found == {}, (
        "these engine builds resolve host or target features differently from the whole"
        " workspace, as happens after a package or its dependencies are added or"
        " restored without regenerating the hack crates: run `just workspace-hack`,"
        " which lists any that are workspace packages' own features\n"
        + "\n".join(workspace_hack.describe(found))
    )


def test_every_client_package_alone_has_the_whole_workspaces_features() -> None:
    if sys.platform not in workspace_hack.NATIVE_TARGETS:
        pytest.skip("the hack crate lists macOS, Windows and Linux dependencies")
    found = workspace_hack.differences(workspace=workspace_hack.CLIENT_DIR)
    assert found == {}, (
        "these client builds resolve host or target features differently from the whole"
        " workspace: run `just workspace-hack`, which lists any that are workspace"
        " packages' own features\n" + "\n".join(workspace_hack.describe(found))
    )


@pytest.mark.parametrize(
    ("command", "own"),
    [
        (recovery_smoke.LIBRARY_BUILD, {"vellum_client_cdylib"}),
        (
            recovery_smoke.HOST_BUILD,
            {"vellum_desktop", "vellum_setup", "vellum_update"},
        ),
    ],
)
def test_the_recovery_smoke_builds_reuse_the_shared_builds_units(
    command: list[str], own: set[str]
) -> None:
    """Built for one package, the desktop host and game library for the recovery smokes resolved
    `libc`, `serde` and others differently from the client's shared build, so every candidate
    compiled about 650 crates a second time. Only the packages that `test-hooks` changes, and
    the library's own, may differ."""
    if sys.platform not in workspace_hack.NATIVE_TARGETS:
        pytest.skip("the hack crate lists macOS, Windows and Linux dependencies")
    assert command[command.index("--profile") + 1] == "test"
    selection = [
        word
        for flag, value in zip(command, command[1:], strict=False)
        if flag in {"-p", "--features"}
        for word in (flag, value)
    ]
    built = workspace_hack.feature_tree(
        selection, tests=False, workspace=workspace_hack.CLIENT_DIR
    )
    shared = workspace_hack.client_features()
    found = {
        key: (shared.get(key), features)
        for key, features in built.items()
        if key[1].split(" ")[0] not in own and shared.get(key) != features
    }
    assert found == {}, f"the shared build's features, then this build's: {found}"


def test_a_package_with_several_locked_versions_is_named_by_its_compatible_series() -> (
    None
):
    locked = {"syn": 2, "base64": 2, "serde": 1}
    assert workspace_hack.dependency_key("serde", "1.0.229", locked) == ("serde", "")
    # A patch update keeps the key, so a table that another platform wrote earlier still agrees.
    assert workspace_hack.dependency_key("syn", "3.0.9", locked) == (
        "syn_3",
        'package = "syn", ',
    )
    assert workspace_hack.dependency_key("syn", "3.0.10", locked)[0] == "syn_3"
    assert workspace_hack.dependency_key("base64", "0.22.1", locked)[0] == "base64_0_22"


def test_an_older_platform_table_is_renamed_to_the_current_keys() -> None:
    old = (
        'syn_3_0_9 = { package = "syn", version = "3.0.9", default-features = false,'
        ' features = ["full"] }\n'
        'serde = { version = "1.0.229", default-features = false, features = [] }\n'
    )
    new = workspace_hack.rekey(old, {"syn": 2})
    assert new.splitlines()[0].startswith(
        'syn_3 = { package = "syn", version = "3.0.9"'
    )
    assert new.splitlines()[1] == old.splitlines()[1]
