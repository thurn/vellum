"""The client's shared build and the engine's builds compile each shared package with the same
profile settings and features, into one build directory.

Cargo shares a compiled unit between two builds only when the package's path relative to the
workspace root, its profile settings, its features, its dependencies' units and the lock-file
versions are all equal. The engine and the client are the two sides of one workspace with one
lock file, so the paths and versions are equal; this test keeps the settings and features equal,
which a profile override or a feature that only one side's builds turn on would split.
`cargo build --unit-graph` builds nothing, and prints the units a command would compile.
"""

import tomllib
from pathlib import Path

import pytest


from vellum_tools import paths, workspace
from vellum_tools.cargo_units import (
    Settings,
    Unit,
    UnitKey,
    all_units,
    differences,
    package,
    settings,
    unit_graph,
)
from vellum_tools.ignite import client_build

from .test_cli_build import cli_commands, package_selection

# What `rust-tests` builds, with every kind of target (`cargo nextest run --no-run` builds them).
RUST_TESTS_BUILD: list[str] = [
    *["cargo", "build", "--locked", "-q", "--profile", "test", "--all-targets"],
    *workspace.build_scope(),
]
CLIENT_DIR: Path = paths.CLIENT


def is_shared(pkg_id: str) -> bool:
    """Whether a package is an engine package or comes from a registry."""
    source = package(pkg_id)[2]
    if source.startswith("registry+"):
        return True
    return source.startswith("path+file://") and "/engine/" in source


def shared_units(graph: list[Unit]) -> dict[UnitKey, set[Settings]]:
    return all_units([unit for unit in graph if is_shared(unit["pkg_id"])])


def package_versions(units: dict[UnitKey, set[Settings]]) -> dict[str, set[str]]:
    """The versions of each registry package that a build compiles."""
    found: dict[str, set[str]] = {}
    for key in units:
        name, _, version = key[0].partition(" ")
        if version:
            found.setdefault(name, set()).add(version)
    return found


def engine_units() -> dict[UnitKey, set[Settings]]:
    found: dict[UnitKey, set[Settings]] = {}
    commands = [paths.CLI_BUILD, RUST_TESTS_BUILD]
    for command in commands:
        for key, value in shared_units(unit_graph(command, paths.ENGINE)).items():
            found.setdefault(key, set()).update(value)
    return found


def test_the_shared_build_and_the_engines_builds_compile_shared_packages_alike() -> (
    None
):
    engine = engine_units()
    shared = shared_units(unit_graph(client_build.shared_build(), CLIENT_DIR))
    assert shared, "the client's build has no shared package"
    found = differences(engine, shared)
    for name in sorted(
        package_versions(engine).keys() & package_versions(shared).keys()
    ):
        left, right = package_versions(engine)[name], package_versions(shared)[name]
        if not (left <= right or right <= left):
            found.append(
                f"{name}: engine builds {sorted(left)}, client builds {sorted(right)}"
            )
    assert not found, (
        "the engine's and the client's builds give these packages different profile settings or"
        " features, so the build directory they share holds each of them twice:\n"
        + "\n".join(found)
    )


def test_the_client_tests_build_compiles_the_shared_builds_libraries_alike() -> None:
    # `client-tests` (`cargo nextest run --no-run`, which runs `cargo test --no-run`) and `client`
    # write to the same build directory. A library that the two compile with different features
    # or profile settings gets a second hash there, and each gate builds it twice.
    tests = all_units(
        unit_graph(
            [
                "cargo",
                "test",
                "--no-run",
                "--locked",
                "--tests",
                *workspace.client_scope(),
            ],
            CLIENT_DIR,
        )
    )
    binaries = {target for _, target, _, _, _ in tests}
    assert "bin:client" in binaries
    assert {"test:frame_allocation", "test:play_allocation"} <= binaries
    assert not {"bin:gate", "bin:client-frame-counts"} & binaries
    assert not any(target.startswith("example:") for target in binaries)
    shared = all_units(unit_graph(client_build.shared_build(), CLIENT_DIR))
    found = differences(shared, tests, ("client", "client-tests"))
    assert not found, (
        "`client` and `client-tests` compile these units differently, so the build directory"
        " holds each of them twice:\n" + "\n".join(found)
    )


# Libraries with no unit test. Each turns `test` off, so that a build of the tests compiles it
# once, for the targets that use it, and not a second time as a test program that runs nothing.
LIBRARIES_WITHOUT_TESTS = {
    "vellum_card_shared",
    "vellum_console",
    "vellum_exhaust",
    "vellum_messages",
    "vellum_messages_build",
    "vellum_module",
    "vellum_module_testing",
    "vellum_scenario_types",
}


def test_a_library_without_tests_is_built_once_for_the_tests() -> None:
    command = ["cargo", "build", "--locked", "--profile", "test", "--tests"]
    graph = unit_graph([*command, *workspace.build_scope()], paths.ENGINE)
    libraries = {
        (package(unit["pkg_id"])[0], unit["mode"])
        for unit in graph
        if unit["target"]["kind"] == ["lib"]
    }
    for name in sorted(LIBRARIES_WITHOUT_TESTS):
        # Whatever depends on the library, or tests it from outside, still builds it.
        assert (name, "build") in libraries, name
        assert (name, "test") not in libraries, name
        # A test written in one of these libraries would never run.
        for source in (paths.ENGINE / "crates" / name / "src").rglob("*.rs"):
            text = source.read_text(encoding="utf-8")
            assert "#[test]" not in text and "cfg(test)" not in text, source


def test_each_side_builds_only_its_own_packages() -> None:
    # Each side's builds select its own packages, so neither compiles the other's crates.
    assert not set(workspace.side_packages(paths.ENGINE)) & set(
        workspace.side_packages(CLIENT_DIR)
    )
    excluded = {
        client_build.shared_build()[i + 1]
        for i, word in enumerate(client_build.shared_build())
        if word == "--exclude"
    }
    registries = {"vellum_module_registry_client", "vellum_module_registry_rules"}
    assert registries <= excluded
    assert excluded == set(
        workspace.side_packages(paths.ENGINE)
    ) | workspace.module_packages(paths.REPO)


def test_core_selection_excludes_modules_registries_and_app_assemblies(
    tmp_path: Path,
) -> None:
    client = tmp_path / "client"
    engine = tmp_path / "engine"
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["engine/crates/*", "client/crates/ui", '
        '"client/crates/vellum_client_cdylib", "modules/*/rules", "modules/*/client"]\n',
        encoding="utf-8",
    )
    modules = {
        "vellum_module_sample_rules",
        "vellum_module_sample_client",
        "vellum_module_registry_rules",
        "vellum_module_registry_client",
    }
    app = "vellum_client_cdylib"
    (tmp_path / "Cargo.lock").write_text(
        "".join(
            f'[[package]]\nname = "{name}"\nversion = "0.1.0"\n'
            for name in sorted(modules | {app, "core", "ui"})
        ),
        encoding="utf-8",
    )

    def excluded(selection: list[str]) -> set[str]:
        assert selection[0] == "--workspace"
        return set(selection[2::2])

    assert workspace.side_packages(engine) == ("core",)
    assert workspace.side_packages(client) == ("ui",)
    assert excluded(workspace.side_scope(engine)) == modules | {app, "ui"}
    assert excluded(workspace.side_scope(client)) == modules | {app, "core"}
    assert excluded(workspace.core_scope(tmp_path)) == modules | {app}
    assert excluded(workspace.side_scope(client, include_apps=True)) == modules | {
        "core"
    }


def test_every_member_package_is_named_as_its_directory() -> None:
    # `workspace.side_packages` names packages by their directories, so that it reads only the
    # root manifest; a package named otherwise would be left in the other side's builds.
    for side in (paths.ENGINE, CLIENT_DIR):
        for name in workspace.side_packages(side):
            manifests = list(side.glob(f"*/{name}/Cargo.toml"))
            assert len(manifests) == 1, name
            package = tomllib.loads(manifests[0].read_text())["package"]["name"]
            assert package == name, manifests[0]


def test_the_unit_graph_reader_names_packages() -> None:
    assert package("registry+https://x#adler2@2.0.1")[:2] == ("adler2", "2.0.1")
    assert package("path+file:///a/engine/crates/vellum_kernel#0.1.0")[:2] == (
        "vellum_kernel",
        "0.1.0",
    )
    assert not is_shared("path+file:///a/client/crates/kit_base#0.1.0")
    assert is_shared("path+file:///a/engine/cards/cards_1993#0.1.0")


@pytest.mark.parametrize(
    ("command", "extra_bins"),
    [
        (client_build.HEADLESS_BUILD, {"client"}),
        (client_build.FRAME_BUILD, {"gate"}),
        (client_build.RECORDER_BUILD, set()),
    ],
)
def test_headless_inspection_reuses_shared_units_without_a_native_renderer(
    command: list[str], extra_bins: set[str]
) -> None:
    full = unit_graph(client_build.shared_build(), CLIENT_DIR)
    headless = unit_graph(command, CLIENT_DIR)
    names = {package(unit["pkg_id"])[0] for unit in headless}
    assert {"vellum_inspect", "vellum_record"} <= names
    assert not {"vellum_host", "vellum_client", "wgpu", "naga", "metal"} & names
    assert not differences(shared_units(full), shared_units(headless))
    full_units = {
        (unit["pkg_id"], unit["target"]["name"], settings(unit)) for unit in full
    }
    # The client product links only the binaries its consumers run, so the headless build
    # links `client` and `gate` itself, from libraries the client product
    # already compiled. Every other headless unit is one the client product built.
    extra = {
        (unit["pkg_id"], unit["target"]["name"], settings(unit)) for unit in headless
    } - full_units
    assert {name for _, name, _ in extra} == extra_bins
    owners = {"client": "vellum_inspect", "gate": "vellum_frames"}
    assert all(package(pkg_id)[0] == owners[name] for pkg_id, name, _ in extra)


def test_selecting_one_logic_test_package_keeps_the_renderer_out() -> None:
    # Nextest compiles the selected packages with their test dependencies. Check
    # the ordinary package flags too, since these tests run without a host app.
    for name in ("vellum_inspect_tests", "app_client_tests", "vellum_inspect"):
        command = [
            "cargo",
            "build",
            "--locked",
            "--tests",
            "--profile",
            "test",
            "-p",
            name,
        ]
        graph = unit_graph(command, CLIENT_DIR)
        packages = {package(unit["pkg_id"])[0] for unit in graph}
        assert name in packages
        assert not {"vellum_host", "vellum_client", "wgpu", "naga", "metal"} & packages


def test_default_builds_leave_out_vellum_search_frozen() -> None:
    builds = [
        ("CLI_BUILD", paths.CLI_BUILD, paths.ENGINE),
        ("client", client_build.shared_build(), CLIENT_DIR),
        ("client-headless", client_build.HEADLESS_BUILD, CLIENT_DIR),
        ("rust-tests", RUST_TESTS_BUILD, paths.ENGINE),
    ]
    for label, command, cwd in builds:
        packages = {package(unit["pkg_id"])[0] for unit in unit_graph(command, cwd)}
        assert "vellum_search" in packages, label
        assert "vellum_search_frozen" not in packages, label


def test_comparison_builds_can_select_the_frozen_opponent() -> None:
    for name in ("vellum_cli_main", "vellum_bench", "vellum_search"):
        build = ["cargo", "build", "-p", name, "--features", "frozen-opponent"]
        graph = unit_graph(build, paths.ENGINE)
        assert "vellum_search_frozen" in {package(u["pkg_id"])[0] for u in graph}, name


def test_static_count_benchmarks_build_without_openssl() -> None:
    build = [
        "cargo",
        "bench",
        "--locked",
        "-p",
        "vellum_bench",
        "--no-run",
        "--target",
        "x86_64-unknown-linux-musl",
        "--bench",
        "lucca_counts",
    ]
    graph = unit_graph(build, paths.ENGINE)
    packages = {package(unit["pkg_id"])[0] for unit in graph}
    assert "openssl-sys" not in packages
    # Each program linked optimizes the whole engine again, and the scenario checks take
    # minutes to optimize, so a count builds neither a second program nor those crates.
    linked = {
        unit["target"]["name"]
        for unit in graph
        if package(unit["pkg_id"])[0] == "vellum_bench"
        and not {"lib", "custom-build"} & set(unit["target"]["kind"])
    }
    assert linked == {"lucca_counts"}
    assert (
        not {
            "vellum_scenario",
            "vellum_card_checks",
            "vellum_card_library",
            "vellum_card_mutants",
        }
        & packages
    )


def test_a_product_of_one_program_compiles_nothing_only_the_other_needs() -> None:
    """A gate that runs only `vellum_scenario` compiles no `vellum_cli` library and links no
    `vellum_cli`, and the other way round. Every unit both products do compile has the same
    settings, so whichever builds second reuses the first one's libraries."""
    graphs = {}
    for name in ("engine-scenario", "engine-cli"):
        units = unit_graph(cli_commands()[name], paths.ENGINE)
        graphs[name] = {
            (
                package(u["pkg_id"])[0],
                u["target"]["name"],
                tuple(u["target"]["kind"]),
            ): u
            for u in units
            if u["mode"] == "build"
        }
    scenario, cli = graphs["engine-scenario"], graphs["engine-cli"]
    cli_library = ("vellum_cli", "vellum_cli", ("lib",))
    cli_program = ("vellum_cli_main", "vellum_cli", ("bin",))
    scenario_program = ("vellum_cards", "vellum_scenario", ("bin",))
    assert cli_library in cli and cli_program in cli and scenario_program in scenario
    assert cli_library not in scenario and cli_program not in scenario
    assert scenario_program not in cli
    shared = scenario.keys() & cli.keys()
    assert ("vellum_cards", "vellum_cards", ("lib",)) in shared
    for key in shared:
        assert scenario[key]["features"] == cli[key]["features"], key
        assert scenario[key]["profile"] == cli[key]["profile"], key


@pytest.mark.parametrize("side", [paths.ENGINE, paths.CLIENT], ids=["engine", "client"])
def test_side_packages_are_the_member_directories(side: Path) -> None:
    members = tomllib.loads((paths.REPO / "Cargo.toml").read_text())["workspace"][
        "members"
    ]
    directories = {
        directory.name
        for pattern in members
        for directory in paths.REPO.glob(pattern)
        if directory.is_dir() and directory.is_relative_to(side)
    }
    assert set(workspace.side_packages(side, include_apps=True)) == directories


def test_a_card_landing_selects_no_package_with_a_test_target() -> None:
    # A card package holds card definitions and no tests. If it had a test target, each
    # landing of its cards would link an empty test binary.
    packages = sorted((paths.REPO / "engine/cards").glob("*/Cargo.toml"))
    assert packages
    tested = []
    for manifest in packages:
        package = tomllib.loads(manifest.read_text())
        others = package.keys() & {"test", "bin", "example"}
        files = [manifest.parent / d for d in ("tests", "src/bin", "src/main.rs")]
        if package["lib"].get("test", True) or others or any(f.exists() for f in files):
            tested.append(manifest.parent.name)
    assert tested == []
