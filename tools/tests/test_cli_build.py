"""The CLI and scenario products use the same workspace build as the Rust tests."""

import json
import re
import shlex
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

from vellum_tools import paths, workspace, workspace_hack
from vellum_tools.cargo_units import all_units, unit_graph
from vellum_tools.card_ingest.steps import build


def package_selection(command: list[str]) -> list[str]:
    """The build arguments that also select packages and features in cargo tree."""
    selection: list[str] = []
    values = {"-p", "--package", "--exclude", "--features", "-F"}
    switches = {"--workspace", "--all-features", "--no-default-features"}
    words = iter(command)
    for word in words:
        flag = word.split("=", 1)[0]
        if flag in values:
            selection.append(word)
            if flag == word:
                selection.append(next(words))
        elif word in switches:
            selection.append(word)
    return selection


# The program each of the two products builds (ignite/checks/rust.toml).
PRODUCT_PROGRAMS = {"engine-scenario": "vellum_scenario", "engine-cli": "vellum_cli"}


def without_bin(command: list[str], program: str) -> list[str]:
    """`command` without its `--bin program`."""
    at = command.index(program)
    assert command[at - 1] == "--bin"
    return command[: at - 1] + command[at + 1 :]


def cli_commands() -> dict[str, list[str]]:
    """The Cargo invocations that build the shared CLI and scenario binaries."""
    manifest = paths.REPO / "ignite/checks/rust.toml"
    products = tomllib.loads(manifest.read_text())["product"]
    review = subprocess.run(
        ["just", "--dry-run", "review", "replay.json"],
        cwd=paths.REPO,
        capture_output=True,
        text=True,
        check=True,
    )
    review_build = next(
        part[part.index("cargo build ") :]
        for line in review.stderr.splitlines()
        for part in line.split(";")
        if "cargo build " in part
    )
    return {
        **{name: shlex.split(products[name]["build"]) for name in PRODUCT_PROGRAMS},
        "CLI_BUILD": paths.CLI_BUILD,
        "build.COMMAND": build.COMMAND,
        "build.SCENARIO_COMMAND": build.SCENARIO_COMMAND,
        "just review": shlex.split(review_build),
    }


def test_card_build_scripts_see_one_output_path_across_callers(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Cargo fingerprints the spelling of OUT_DIR in each set's manifest watch.
    Resolving `..` before comparing would hide a rebuild of every set when switching
    from a CLI build to the scenario product or the client.
    """
    monkeypatch.delenv("CARGO_BUILD_BUILD_DIR", raising=False)
    monkeypatch.delenv("CARGO_TARGET_DIR", raising=False)
    for side in (paths.ENGINE, paths.CLIENT):
        metadata = json.loads(
            subprocess.check_output(
                ["cargo", "metadata", "--locked", "--no-deps", "--format-version=1"],
                cwd=side,
            )
        )
        assert Path(metadata["build_directory"]) == paths.BUILD_DIR
        assert Path(metadata["target_directory"]) == side / "target"
    # Windows keeps binaries that can be running during a test build in a separate tree.
    if paths.RUN_TARGET == paths.ENGINE / "target":
        assert Path(paths.run_target_vars()["CARGO_BUILD_BUILD_DIR"]) == paths.BUILD_DIR


def test_the_cli_builds_over_the_tests_steps_packages_in_its_profile() -> None:
    product = tomllib.loads((paths.REPO / "ignite/checks/rust.toml").read_text())[
        "product"
    ]["rust-tests"]
    assert product["dir"] == "engine"
    assert workspace.build_scope() == workspace.side_scope(
        paths.ENGINE, exclude=tuple(product.get("exclude", ()))
    )
    profile = tomllib.loads(paths.MANIFEST.read_text())["profile"]["test"]
    # Optimized, as the client's shared build compiles them (tools/tests/test_shared_units.py).
    assert profile["opt-level"] == 1
    # Cargo passes a profile's `lto` to selected libraries but not to the same library built only
    # for a build script, so any `lto` but the default (`false`, written out so that `test` does
    # not inherit `dev`'s `"off"`) gives `vellum_card_build` and everything above a card crate's
    # build script two hashes, one per kind of build (the root `Cargo.toml`).
    assert profile.get("lto", False) is False
    assert profile["build-override"]["opt-level"] == 1
    assert profile["build-override"]["debug"] == 0
    packages = profile["package"]
    for name in ("*", "vellum_card_build", "vellum_card_store"):
        assert (
            packages[name]["opt-level"] == profile["build-override"]["opt-level"]
        ), name
        assert packages[name]["debug"] == profile["build-override"]["debug"], name
    # A set crate that keeps an incremental cache or splits into 16 codegen units costs more on
    # each vocabulary or card-store edit than it saves (the root `Cargo.toml`), and Cargo has no
    # pattern that names them all.
    for crate_name in sorted(workspace.local_packages(paths.REPO)):
        if crate_name.startswith("cards_"):
            assert (
                packages.get(crate_name, {}).get("incremental") is False
            ), f"add [profile.test.package.{crate_name}] with incremental = false to Cargo.toml"
            assert (
                packages.get(crate_name, {}).get("codegen-units") == 1
            ), f"add codegen-units = 1 to [profile.test.package.{crate_name}] in Cargo.toml"
    binary_only = {*PRODUCT_PROGRAMS, "build.SCENARIO_COMMAND"}
    for label, command in cli_commands().items():
        assert package_selection(command) == paths.CLI_SCOPE, label
        assert command[command.index("--profile") + 1] == "test", label
        assert ("--lib" in command) == (label not in binary_only), label
    # The oracle lane's dump also uses CLI_BUILD's scenario binary.
    assert "vellum_scenario" in paths.CLI_BUILD


def test_each_program_has_a_product_that_builds_only_it() -> None:
    """A check that runs one program builds that one. The two products otherwise name what
    `CLI_BUILD` names so they share their compiled libraries and a gate that needs both gets
    programs of the same sources, while `engine-scenario` omits CLI-only crates and data files
    that `vellum_scenario` does not compile."""
    products = tomllib.loads((paths.REPO / "ignite/checks/rust.toml").read_text())[
        "product"
    ]
    scenario, cli = (products[name] for name in PRODUCT_PROGRAMS)
    assert [arg for arg in build.SCENARIO_COMMAND if arg != "--keep-going"] == (
        shlex.split(scenario["build"])
    )
    for name, program in PRODUCT_PROGRAMS.items():
        (other,) = set(PRODUCT_PROGRAMS.values()) - {program}
        command = shlex.split(products[name]["build"])
        expected = without_bin(paths.CLI_BUILD, other)
        expected.remove("--lib")
        assert command == expected, name
        assert products[name]["programs"] == [f"engine/target/debug/{program}"], name
    for field in ("dir", "outputs", "used_outputs", "grows"):
        assert scenario[field] == cli[field], field
    assert scenario.get("grows") is True
    scenario_inputs = set(scenario["inputs"])
    cli_only = {
        "crate-lib:vellum_cli_main",
        "crate-lib:vellum_cli",
        "crate-lib:vellum_protocol",
        "crate-lib:vellum_save",
        "crate-lib:vellum_session",
        "crate-lib:vellum_words",
        "crate-lib:vellum_messages",
        "crate-lib:vellum_search",
        "crate-lib:vellum_console",
        "crate-lib:vellum_view",
        "crate-lib:vellum_threads",
        "crate-lib:vellum_card_records",
        "data/words/**",
        "data/ui-conventions.json",
        "data/save-breaks.json",
        "data/deck-printings.csv",
    }
    assert "engine/crates/vellum_cli_main/Cargo.toml" in scenario_inputs
    assert scenario_inputs.isdisjoint(cli_only)
    assert (
        scenario_inputs
        - {
            "engine/crates/vellum_cli_main/Cargo.toml",
            "crate-lib:vellum_card_build",
        }
    ) <= set(cli["inputs"])


def test_cli_products_match_the_rust_test_features_on_both_sides() -> None:
    if sys.platform not in workspace_hack.NATIVE_TARGETS:
        pytest.skip("the hack crate lists macOS and Windows dependencies")
    whole: workspace_hack.Features = workspace_hack.feature_tree(["--workspace"])
    found = {
        label: diff
        for label, command in cli_commands().items()
        if (
            diff := workspace_hack.compare(
                workspace_hack.feature_tree(package_selection(command), tests=False),
                whole,
            )
        )
    }
    assert not found, "\n".join(workspace_hack.describe(found))


@pytest.mark.parametrize("product", PRODUCT_PROGRAMS)
def test_binary_products_skip_unused_libraries_and_share_retained_units(
    product: str,
) -> None:
    """The binary target keeps its dependencies and leaves the hack's unused libraries out."""
    command = cli_commands()[product]
    wide = command.copy()
    wide.insert(wide.index("--bin"), "--lib")
    built = all_units(unit_graph(command, paths.ENGINE))
    eager = all_units(unit_graph(wide, paths.ENGINE))
    assert built.keys() < eager.keys()
    assert built == {key: eager[key] for key in built}
    hack = "vellum_workspace_hack"
    assert all(key[0] != hack for key in built)
    assert any(key[0] == hack for key in eager)


def test_adapters_run_the_copies_of_the_engines_programs() -> None:
    """A build may replace the programs in `engine/target/debug` while a check runs, so each
    adapter asks `paths.built_program` for the copy, and Ignite copies each one they ask for.
    """
    manifest = tomllib.loads((paths.REPO / "ignite/checks/rust.toml").read_text())
    copied = {
        program
        for name in PRODUCT_PROGRAMS
        for program in manifest["product"][name]["programs"]
    }
    asked: set[str] = set()
    for adapter in (paths.TOOLS / "src/vellum_tools/ignite").glob("*.py"):
        named = re.findall(
            r"[\w./]*debug/vellum_(?:cli|scenario)\b", adapter.read_text()
        )
        assert set(named) <= copied, adapter.name
        asked.update(named)
    assert asked == copied
