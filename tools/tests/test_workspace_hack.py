"""Every Rust workspace package, built alone, gives each dependency the whole workspace's
features (`vellum_tools.workspace_hack` says why). When a package differs, Ignite builds the
whole workspace's test binaries for a change that only needs that package's.
"""

import sys

import pytest

from vellum_tools import workspace_hack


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
