"""Exercise the workspace's Cargo profiles across the engine's and the client's packages."""

import os
import shutil
import subprocess
import tomllib
from pathlib import Path

import pytest

from vellum_tools import workspace
from vellum_tools.client import cli, paths
from vellum_tools.ignite import client_build
from vellum_tools.modules import graph


def crate(root: Path, name: str, dependencies: dict[str, Path], source: str) -> Path:
    directory = root / "crates" / name
    (directory / "src").mkdir(parents=True)
    lines = ["[package]", f'name = "{name}"', 'version = "0.1.0"', "[dependencies]"]
    lines.extend(
        f'{key} = {{ path = "{value.as_posix()}" }}'
        for key, value in dependencies.items()
    )
    (directory / "Cargo.toml").write_text("\n".join(lines) + "\n")
    (directory / "src" / "lib.rs").write_text(source)
    return directory


@pytest.mark.parametrize("nextest", [False, True])
def test_cargo_test_selects_packages_and_either_name_filter(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, nextest: bool
) -> None:
    nextest_path = shutil.which("cargo-nextest") if nextest else None
    if nextest and nextest_path is None:
        pytest.skip("cargo-nextest is not installed")
    monkeypatch.setattr(cli.shutil, "which", lambda _name: nextest_path)
    monkeypatch.setattr(cli, "record", lambda: 0)
    monkeypatch.setattr(paths, "WORKSPACE", tmp_path)
    monkeypatch.setenv("CARGO_TARGET_DIR", str(tmp_path / "target"))
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nresolver = "3"\nmembers = ["crates/*"]\n'
    )
    selected = """
        #[test]
        fn pose_one() { std::fs::write("pose-ran", "").unwrap(); }
        #[test]
        fn turn_two() { std::fs::write("turn-ran", "").unwrap(); }
        #[test]
        fn other() { panic!("name filter leaked"); }
    """
    host = crate(tmp_path, "vellum_host", {}, selected)
    space = crate(tmp_path, "kit_space", {}, selected)
    crate(
        tmp_path,
        "ignored",
        {},
        '#[test] fn pose_three() { panic!("package filter leaked"); }\n',
    )

    assert (
        cli.main(["cargo-test", "-p", "vellum_host", "-p", "kit_space", "pose", "turn"])
        == 0
    )
    for directory in (host, space):
        assert (directory / "pose-ran").is_file()
        assert (directory / "turn-ran").is_file()


@pytest.mark.parametrize("profile", ["dev", "test"])
def test_native_profiles_relink_changed_path_dependencies_without_incremental_reuse(
    tmp_path: Path, profile: str
) -> None:
    # Use the real profiles, not a second declaration of their intended settings. This
    # catches Cargo's inheritance and named-package overrides as well as the wildcard.
    manifest = (paths.WORKSPACE.parent / "Cargo.toml").read_text()
    profiles = manifest[manifest.index("[profile.dev]") :]
    # One workspace with an engine side (`crates/`) and a client side (`native/crates/`), as the
    # repository has.
    main = tmp_path / "main"
    main.mkdir()
    (main / "Cargo.toml").write_text(
        '[workspace]\nresolver = "3"\nmembers = ["crates/*", "native/crates/*"]\n'
        + profiles
    )
    kernel = crate(main, "vellum_kernel", {}, "pub fn value() -> u32 { 1 }\n")
    rules = crate(
        main,
        "vellum_rules",
        {"vellum_kernel": kernel},
        "pub fn value() -> u32 { vellum_kernel::value() }\n",
    )
    scenario = crate(
        main,
        "vellum_scenario",
        {"vellum_rules": rules},
        "pub fn value() -> u32 { vellum_rules::value() }\n",
    )
    client = crate(
        main,
        "vellum_cli",
        {"vellum_scenario": scenario},
        "pub fn value() -> u32 { vellum_scenario::value() }\n",
    )
    store = crate(main, "vellum_card_store", {}, "pub fn value() -> u32 { 1 }\n")
    native: Path = main / "native"
    scene = crate(
        native,
        "app_client",
        {"vellum_card_store": store},
        "pub fn value() -> u32 { vellum_card_store::value() }\n",
    )
    inspect = crate(
        native, "vellum_inspect", {"vellum_cli": client, "app_client": scene}, ""
    )
    (inspect / "src" / "main.rs").write_text(
        'fn main() { println!("{}", vellum_cli::value() + app_client::value()); }\n'
    )
    target: Path = tmp_path / "target"
    env: dict[str, str] = {
        key: value
        for key, value in os.environ.items()
        if key != "CARGO_INCREMENTAL" and not key.startswith("CARGO_PROFILE_")
    }

    def build_and_run() -> str:
        built = subprocess.run(
            [
                "cargo",
                "build",
                "--offline",
                "--workspace",
                "--profile",
                profile,
                "--target-dir",
                str(target),
                # Unpacked debug info is a native Mac setting. The incremental policy
                # can be checked on Windows too, with its supported debug-info format.
                "--config",
                'profile.dev.split-debuginfo="off"',
            ],
            cwd=native,
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )
        assert built.returncode == 0, built.stderr
        binary = (
            target
            / "debug"
            / ("vellum_inspect.exe" if os.name == "nt" else "vellum_inspect")
        )
        return subprocess.check_output([str(binary)], text=True).strip()

    assert build_and_run() == "2"
    incremental = target / "debug" / "incremental"
    caches = {path.name.rsplit("-", 1)[0] for path in incremental.iterdir()}
    # Every member of the workspace, the engine's packages among them, keeps an incremental
    # cache in both profiles. When the engine's packages were path dependencies outside the
    # client's workspace, reused incremental units once left missing symbols at the client's
    # link, so the relink check below is what keeps that safe.
    assert {"vellum_card_store", "app_client", "vellum_inspect"} <= caches
    # Both non-incremental and incremental dependencies must rebuild and relink after edits.
    (store / "src" / "lib.rs").write_text("pub fn value() -> u32 { 2 }\n")
    (kernel / "src" / "lib.rs").write_text("pub fn value() -> u32 { 20 }\n")
    (rules / "src" / "lib.rs").write_text(
        "pub fn value() -> u32 { vellum_kernel::value() + 3 }\n"
    )
    (scene / "src" / "lib.rs").write_text(
        "pub fn value() -> u32 { vellum_card_store::value() + 4 }\n"
    )
    assert build_and_run() == "29"


def test_client_test_profile_keeps_hot_crates_optimized_and_upper_crates_unoptimized() -> (
    None
):
    profiles = tomllib.loads((paths.WORKSPACE.parent / "Cargo.toml").read_text())[
        "profile"
    ]
    assert profiles["test"]["opt-level"] == 1
    assert profiles["test"]["lto"] is False
    # Every registry package at opt-level 1 without debug info, as the engine's builds and the
    # client's shared build compile it (tools/tests/test_shared_units.py reads the real unit
    # graphs); the manifest holds the settings that no unit graph can show.
    test_packages = profiles["test"]["package"]
    assert test_packages["*"] == {"opt-level": 1, "debug": 0}
    for name in ("vellum_card_build", "vellum_card_store", "serde_json"):
        assert test_packages[name] == {"opt-level": 1, "debug": 0}, name
    assert test_packages["vellum_search"]["codegen-units"] == 1
    for hot in ("app_client", "vellum_inspect"):
        assert profiles["dev"]["package"][hot]["opt-level"] == 2, hot
    for name in ("game_play", "game_table"):
        assert test_packages[name]["opt-level"] >= 2
    assert test_packages["game_probe"]["opt-level"] >= 1
    upper = profiles["test"]["package"]
    for name in (
        "app_client_tests",
        "game_play_tests",
        "game_probe_tests",
        "game_table_tests",
        "kit_base_tests",
        "kit_probe_tests",
        "vellum_app",
        "vellum_assets",
        "vellum_client",
        "vellum_desktop",
        "vellum_inspect_tests",
        "vellum_record",
        "vellum_setup",
        "vellum_telemetry",
        "vellum_update",
    ):
        assert upper[name]["opt-level"] == 0, name
    for kept_optimized in ("vellum_host", "vellum_pictures", "vellum_render"):
        assert "opt-level" not in upper.get(kept_optimized, {}), kept_optimized
    assert profiles["dev"]["build-override"] == {"opt-level": 1, "debug": 0}
    assert profiles["dev"]["package"]["*"]["debug"] == 0
    # A development build of the app links the engine optimized, with the profile's line tables.
    assert profiles["dev"]["debug"] == "line-tables-only"
    for core_engine in (
        "vellum_kernel",
        "vellum_rules",
        "vellum_protocol",
        "vellum_session",
        "vellum_search",
    ):
        assert profiles["dev"]["package"][core_engine]["opt-level"] == 1, core_engine
        assert "debug" not in profiles["dev"]["package"][core_engine], core_engine


def test_build_script_dependencies_share_the_test_profiles_units() -> None:
    # A client crate that a build script uses (`app_client`'s story compiler links `game_probe`)
    # is compiled for the host with `[profile.dev.build-override]` (`debug = 0`) wherever its own
    # package override leaves a setting out, and for the tests with the profile's line tables.
    # The two units then differ, so every edit below `game_probe` compiled the game and kit crates
    # twice. With `debug` named in each such override the host and test units are one.
    manifest = tomllib.loads((paths.WORKSPACE.parent / "Cargo.toml").read_text())
    crates = paths.WORKSPACE / "crates"
    members = {
        directory.name: tomllib.loads((directory / "Cargo.toml").read_text())
        for directory in crates.iterdir()
        if (directory / "Cargo.toml").is_file()
    }
    pending = [
        name
        for package in members.values()
        # `app_client` declares its own for a `cfg`, which lint builds turn off.
        for table in [package, *package.get("target", {}).values()]
        for name in table.get("build-dependencies", {})
        if name in members
    ]
    host: set[str] = set()
    while pending:
        name = pending.pop()
        if name not in host:
            host.add(name)
            pending.extend(
                d for d in members[name].get("dependencies", {}) if d in members
            )
    assert "game_probe" in host
    profiles = manifest["profile"]
    debug = profiles["dev"]["debug"]
    for name in sorted(host):
        override = profiles["test"]["package"].get(name)
        if override is not None:
            assert override.get("debug") == debug, name


def test_only_final_app_builds_reach_the_registries() -> None:
    root = paths.WORKSPACE.parent
    lock: graph.Lock = graph.lock_packages(
        tomllib.loads((root / "Cargo.lock").read_text())
    )
    local: dict[str, graph.Package] = {key[0]: key for key in lock if not key[2]}

    def closure(name: str) -> set[str]:
        return {key[0] for key in graph.reachable(lock, {local[name]})}

    registries = {"vellum_module_registry_client", "vellum_module_registry_rules"}
    for name in ("vellum_app", "vellum_client_cdylib"):
        assert registries | {"vellum_client", "vellum_app"} <= closure(name)
    for name in (
        "vellum_client",
        "vellum_inspect",
        "vellum_record",
        "vellum_cli",
        "vellum_cli_main",
    ):
        assert not (registries | workspace.APP_PACKAGES) & closure(name), name

    def roots(command: list[str]) -> set[str]:
        if "--workspace" in command:
            return set(local) - {
                command[i + 1] for i, arg in enumerate(command) if arg == "--exclude"
            }
        return {command[i + 1] for i, arg in enumerate(command) if arg == "-p"}

    native = client_build.shared_build()
    assert "vellum_app" in roots(native)
    assert "vellum" in native and "tools" in native[
        native.index("--features") + 1
    ].split(",")
    for command in (
        client_build.HEADLESS_BUILD,
        cli.shared_build_arguments(),
        cli.scoped_build_args("client"),
    ):
        selected = roots(command)
        assert {"vellum_inspect", "vellum_record"} <= selected
        assert not (registries | workspace.APP_PACKAGES) & selected


def test_standalone_and_installed_apps_link_the_same_assembly() -> None:
    crates = paths.WORKSPACE / "crates"
    app = crates / "vellum_app"
    manifest = tomllib.loads((app / "Cargo.toml").read_text())
    (binary,) = manifest["bin"]
    assert binary["name"] == "vellum"
    assert binary["required-features"] == ["winit-host"]
    assert "vellum_app::run()" in (app / binary["path"]).read_text()
    assert manifest["dependencies"]["vellum_client"]["default-features"] is False
    features = manifest["features"]
    assert set(features["default"]) == {
        "vellum_client/default",
        "winit-host",
        "embedded",
    }
    for feature in (
        "winit-host",
        "embedded",
        "tools",
        "developer-filing",
        "test-service-endpoints",
    ):
        assert features[feature] == [f"vellum_client/{feature}"]

    assembly = (app / "src/lib.rs").read_text().splitlines()
    assert "    vellum_client::command::run_with_modes(INSTALLED)" in assembly
    assert "pub use vellum_client::ffi;" in assembly
    for role in ("client", "rules"):
        registry = f"vellum_module_registry_{role}"
        assert manifest["dependencies"][registry] == {
            "path": f"../../../modules/registry/{role}"
        }
        items = "{MODES, MODULE_VERSIONS}" if role == "rules" else "REGISTRATIONS"
        assert f"use {registry}::{items};" in assembly
    smoke = (crates / "vellum_client_cdylib/lib.rs").read_text()
    assert "use vellum_app as _;" in smoke.splitlines()

    client = crates / "vellum_client"
    assert not (client / "src/main.rs").exists()
    assert all(
        target["name"] != "vellum"
        for target in tomllib.loads((client / "Cargo.toml").read_text()).get("bin", [])
    )
    assert "Modes::new(MODES)" in "\n".join(assembly)
    assert "    Selection::find(id, &RULES, REGISTRATIONS)" in assembly
    assert "const INSTALLED: AppModes = AppModes {" in assembly
    assert "    games: ModeFactory::new(select, MODULE_VERSIONS)," in assembly


def check_installed_factory(assembly: str, sources: dict[str, str]) -> None:
    assert "client_constructors!(super::INSTALLED, unsafe(no_mangle))" in assembly
    entry = sources["ffi/entry"]
    assert "fn modes() -> $crate::app::AppModes { $modes }" in entry
    for symbol, factory in (
        ("vellum_client_new", "start_from_config"),
        ("vellum_client_new_with_language", "start_from_config"),
        ("vellum_client_new_with_release_serial", "start_from_config"),
        ("vellum_client_prepare", "prepare"),
        ("Java_com_playvellum_Native_create", "create_android"),
    ):
        signature = f'pub unsafe extern "C" fn {symbol}('
        prefix, _, body = entry.partition(signature)
        assert prefix.rstrip().endswith("$(#[$export])?"), symbol
        call = body.split("}", 1)[0].replace("( ", "(")
        assert f"{factory}(modes()," in call, symbol
    new = sources["ffi/new"]
    assert "new::start_from_config(modes, config," in sources["ffi/staging"]
    for constructor in (new, sources["ffi/android"]):
        assert "start_client(Start { modes," in constructor
    assert "VellumClient::new(start)" in new
    assert "let Start { modes," in new
    assert "surface_live_feed(modes.games," in new.replace("( ", "(")
    feeds = sources["app/feeds"]
    assert "let setup = session::Setup { modes," in feeds, "installed session setup"
    assert "setup.build_connected(" in feeds
    assert (
        "Live::showing(self.data.clone(), inbox, self.modes, Some)"
        in sources["session/setup"]
    )
    assert "self.start_game(&request)" in sources["session"]
    assert "sessions.start_mode(request, mode)" in sources["session/modes"]


def test_installed_session_receives_the_app_mode_factory() -> None:
    crates = paths.WORKSPACE / "crates"
    assembly = (crates / "vellum_app/src/lib.rs").read_text()
    src = crates / "vellum_client/src"
    sources = {
        name: " ".join((src / f"{name}.rs").read_text().split())
        for name in (
            "ffi/entry",
            "ffi/new",
            "ffi/staging",
            "ffi/android",
            "app/feeds",
            "session",
            "session/setup",
            "session/modes",
        )
    }
    check_installed_factory(assembly, sources)
    # The standalone command can still work when the installed feed drops the factory.
    sources["app/feeds"] = sources["app/feeds"].replace(
        "session::Setup { modes,", "session::Setup { modes: Default::default(),"
    )
    with pytest.raises(AssertionError, match="installed session setup"):
        check_installed_factory(assembly, sources)


def check_installed_menu(assembly: str, new: str) -> None:
    assert "menu: menu::installed," in assembly, "installed menu policy"
    assert (
        "Client::with_menu(Arc::clone(&data), client_config, (modes.menu)()?)" in new
    ), "installed menu construction"


def test_installed_menu_receives_the_app_policy() -> None:
    crates = paths.WORKSPACE / "crates"
    assembly = (crates / "vellum_app/src/lib.rs").read_text()
    new = " ".join((crates / "vellum_client/src/ffi/new.rs").read_text().split())
    check_installed_menu(assembly, new)
    with pytest.raises(AssertionError, match="installed menu construction"):
        check_installed_menu(assembly, new.replace("Client::with_menu", "Client::new"))
