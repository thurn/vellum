import argparse
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import time
import tomllib
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import cloud_builds, cloud_ignite, cloud_pack

REPO: Path = Path(__file__).resolve().parents[2]
RUNS_AS_ROOT: bool = hasattr(os, "geteuid") and os.geteuid() == 0
ON_LINUX: bool = sys.platform == "linux"
ON_WINDOWS: bool = sys.platform == "win32"

CHECKS: str = """
[product.rust-tests]
build = "cargo nextest run --no-run --locked {packages}"
exclude = ["slow_crate"]
dir = "engine"
outputs = ["target", "engine/target"]

[product.lints]
build = "cargo clippy"
outputs = ["engine/target/clippy"]

[product.ignite-tests]
build = "cargo test --no-run"
dir = "ignite"
outputs = ["ignite/target"]

[product.app]
build = "cargo build"
dir = "client"
outputs = ["target", "client/target"]

[product.python-env]
build = "uv sync"
outputs = ["tools/.venv"]

[product.mac-only]
build = "cargo build -p mac"
dir = "engine"
outputs = ["target", "engine/target"]

[product.fuzz-tests]
build = "cargo test --release --no-run -p search"
dir = "engine"
outputs = ["target", "engine/target"]

[product.skipped-only]
build = "cargo build -p skipped"
dir = "engine"
outputs = ["target", "engine/target"]

[family.rust]
kind = "regression"
platforms = "any"
needs = ["rust-tests", "python-env"]

[family.clippy]
kind = "regression"
platforms = ["macos", "linux"]
needs = ["lints"]

[family.ignite]
kind = "regression"
platforms = "any"
needs = ["ignite-tests"]

[family.client-test]
kind = "regression"
platforms = ["macos", "linux"]
needs = ["app"]

[family.mac]
kind = "regression"
platforms = ["macos", "windows"]
needs = ["mac-only"]

[family.skipped]
kind = "regression"
platforms = "any"
needs = ["skipped-only"]

[family.commit]
kind = "regression"
platforms = "any"

[family.fuzz]
kind = "exploration"
platforms = "any"
needs = ["fuzz-tests"]
"""


def test_builds_cover_packed_products_for_enabled_linux_regression_families(
    tmp_path: Path,
) -> None:
    declared = tomllib.loads(CHECKS)
    skips = {"skipped": "too slow in a container"}
    # One workspace with a package on each side: a product's `{packages}` is its `dir`'s.
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["engine/crates/*", "client/crates/*", "modules/*/rules"]\n'
    )
    for directory, name in (
        ("engine/crates/rules", "rules"),
        ("client/crates/kit", "kit"),
        ("modules/registry/rules", "vellum_module_registry_rules"),
    ):
        crate = tmp_path / directory
        crate.mkdir(parents=True)
        (crate / "Cargo.toml").write_text(f'[package]\nname = "{name}"\n')
    got = cloud_builds.builds(declared["product"], declared["family"], skips, tmp_path)
    assert got == [
        cloud_builds.Build(
            "app", "client", ["cargo", "build"], ("target", "client/target")
        ),
        cloud_builds.Build(
            "fuzz-tests",
            "engine",
            ["cargo", "test", "--release", "--no-run", "-p", "search"],
            ("target", "engine/target"),
        ),
        cloud_builds.Build(
            "lints", ".", ["cargo", "clippy"], ("engine/target/clippy",)
        ),
        cloud_builds.Build(
            "rust-tests",
            "engine",
            ["cargo", "nextest", "run", "--no-run", "--locked"]
            + [
                "--workspace",
                "--exclude",
                "slow_crate",
                "--exclude",
                "kit",
                "--exclude",
                "vellum_module_registry_rules",
            ],
            ("target", "engine/target"),
        ),
    ]


CLOUD_CLIENT_FAMILIES: tuple[str, ...] = (
    "client-clippy",
    "client-validation",
    "client-test",
    "client-interface",
    "client-corpus",
    "client-gate",
    "client-autoplay",
)


def test_declared_builds_cover_the_engine_and_the_client() -> None:
    from vellum_tools import paths
    from vellum_tools.ignite import rust

    builds = {b.product: b for b in cloud_builds.declared_builds(REPO)}
    assert "rust-tests" in builds
    binary_build = paths.CLI_BUILD[:-4]
    binary_build.remove("--lib")
    for name, program in (
        ("engine-scenario", "vellum_scenario"),
        ("engine-cli", "vellum_cli"),
    ):
        assert builds[name].command == [*binary_build, "--bin", program]
    lint = builds["clippy"]
    assert lint.outputs == ("engine/target/clippy",)
    assert lint.command[lint.command.index("-m") + 1 :] == [
        "vellum_tools.ignite.rust",
        "clippy",
        "build",
        *cloud_builds.side_scope(
            REPO, "engine", ("vellum_link_iroh", "vellum_test_relay")
        ),
    ]
    assert "profile.dev.debug=0" in rust.clippy_command()
    # A container runs the client families, so the pack holds their builds.
    assert "client" in builds and "client-tests" in builds
    assert builds["client-headless"].command[-1] == "headless"
    assert builds["client-recorder"].command[-1] == "recorder"
    # Only exploration and deferred checks use gate, so it need not be prebuilt.
    assert "client-frames" not in builds
    assert "build.build-dir='target/boundary'" in builds["client-boundary"].command
    clippy = builds["client-clippy"]
    assert clippy.dir == "client"
    assert clippy.outputs == ("engine/target/clippy",)
    assert clippy.command[
        clippy.command.index("build") + 1 :
    ] == cloud_builds.side_scope(REPO, "client")
    # Fuzz keeps the shared release profile. Exhaust has its own pack.
    assert "fuzz-tests" in builds and "exhaust-tests" not in builds
    assert [b.product for b in cloud_builds.EXHAUST.products(REPO)] == ["exhaust-tests"]
    # Ignite builds live in the separate on-demand `cloud-ignite` pack, not `cloud-target`.
    assert "ignite-tests" not in builds
    assert "ignite-integration-tests" not in builds

    ignite_builds = {b.product: b for b in cloud_builds.declared_ignite_builds(REPO)}
    assert {
        "ignite-tests",
        "ignite-integration-tests",
        "ignite-platform-tests",
        "ignite-clippy",
    } <= set(ignite_builds)
    for name in ("ignite-tests", "ignite-integration-tests"):
        assert ignite_builds[name].dir == "ignite"
        assert "--workspace" in ignite_builds[name].command
        assert "--exclude" not in ignite_builds[name].command
    assert ignite_builds["ignite-clippy"].outputs == ("ignite/target/clippy",)


def _pack_fixture_crate(
    root: Path, name: str, files: dict[str, str], dependency: str = ""
) -> None:
    crate = root / name
    manifest = f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n'
    if dependency:
        manifest += f'[dependencies]\n{dependency} = {{ path = "../{dependency}" }}\n'
    for path, source in {"Cargo.toml": manifest, **files}.items():
        file = crate / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(source)


@pytest.fixture
def cargo_pack_fixture(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    if shutil.which("cargo") is None:
        pytest.skip("Cargo is needed to inspect compiled units")
    target = tmp_path / "target"
    monkeypatch.setenv("CARGO_TARGET_DIR", str(target))
    monkeypatch.setenv("CARGO_BUILD_BUILD_DIR", str(target))
    return target


def _compiled_targets(root: Path, command: list[str]) -> list[str]:
    result = subprocess.run(
        [*command, "--offline", "--message-format=json"],
        cwd=root,
        capture_output=True,
        text=True,
        check=True,
    )
    artifacts = map(json.loads, result.stdout.splitlines())
    return sorted(
        artifact["target"]["name"]
        for artifact in artifacts
        if artifact["reason"] == "compiler-artifact" and not artifact["fresh"]
    )


def _pack_fixture_workspace(root: Path, members: list[str]) -> None:
    (root / "Cargo.toml").write_text(
        f'[workspace]\nmembers = {json.dumps(members)}\nresolver = "3"\n'
        "[profile.dev]\ndebug = 0\nincremental = false\n"
    )
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, check=True)


def test_integration_pack_reuses_both_test_binaries(cargo_pack_fixture: Path) -> None:
    from vellum_tools.ignite import gate_targets

    target = cargo_pack_fixture
    root = target.parent
    names = ["ignite_core", "ignite_daemon", "ignite_cli"]
    _pack_fixture_crate(
        root, "ignite_core", {"src/lib.rs": "pub fn input() -> u8 { 1 }"}
    )
    _pack_fixture_crate(
        root,
        "ignite_daemon",
        {"src/lib.rs": "pub fn input() -> u8 { ignite_core::input() }"},
        "ignite_core",
    )
    _pack_fixture_crate(
        root,
        "ignite_cli",
        {
            "tests/integration.rs": "#[test] fn check() { assert!(ignite_core::input() > 0); }",
            "tests/unrelated.rs": 'compile_error!("the integration build selected this test");',
        },
        "ignite_core",
    )
    _pack_fixture_workspace(root, names)
    packages = [{"name": name} for name in names]
    selected = gate_targets.integration_command(
        ["build", "--locked", "--workspace"], packages
    )
    # Cargo reports its own units. Nextest forwards these package and target flags to Cargo.
    command = ["cargo", "test", *selected[3:]]
    units = ["ignite_core", "ignite_daemon", "integration"]

    assert _compiled_targets(root, command) == units
    packed = target.rename(root / "ignite-pack")
    assert _compiled_targets(root, command) == units
    shutil.rmtree(target)
    packed.rename(target)
    assert _compiled_targets(root, command) == []

    (root / "ignite_core/src/lib.rs").write_text("pub fn input() -> u8 { 2 }")
    assert _compiled_targets(root, command) == units


def test_recorder_pack_rebuilds_shared_units_after_a_library_edit(
    cargo_pack_fixture: Path,
) -> None:
    from vellum_tools.ignite import client_build

    target = cargo_pack_fixture
    root = target.parent
    _pack_fixture_crate(
        root, "vellum_kernel", {"src/lib.rs": "pub fn input() -> u8 { 1 }"}
    )
    _pack_fixture_crate(
        root,
        "vellum_inspect",
        {
            "src/lib.rs": "pub fn input() -> u8 { vellum_kernel::input() }",
            "src/bin/client.rs": "fn main() { assert!(vellum_inspect::input() > 0); }",
        },
        "vellum_kernel",
    )
    _pack_fixture_crate(
        root,
        "vellum_record",
        {"src/bin/record.rs": "fn main() { assert!(vellum_inspect::input() > 0); }"},
        "vellum_inspect",
    )
    _pack_fixture_crate(root, "client_workspace_hack", {"src/lib.rs": ""})
    _pack_fixture_workspace(
        root,
        ["vellum_kernel", "vellum_inspect", "vellum_record", "client_workspace_hack"],
    )
    assert _compiled_targets(root, client_build.HEADLESS_BUILD) == [
        "client",
        "client_workspace_hack",
        "record",
        "vellum_inspect",
        "vellum_kernel",
    ]
    packed = target.rename(root / "client-pack")
    shutil.copytree(packed, target)
    assert _compiled_targets(root, client_build.RECORDER_BUILD) == []

    (root / "vellum_kernel/src/lib.rs").write_text("pub fn input() -> u8 { 2 }")
    assert _compiled_targets(root, client_build.RECORDER_BUILD) == [
        "record",
        "vellum_inspect",
        "vellum_kernel",
    ]

    # Losing the restored compiler outputs makes the unrelated workspace hack cold too.
    shutil.rmtree(target)
    assert _compiled_targets(root, client_build.RECORDER_BUILD) == [
        "client_workspace_hack",
        "record",
        "vellum_inspect",
        "vellum_kernel",
    ]


def test_cloud_runs_the_client_families_and_refuses_no_client_path() -> None:
    config = tomllib.loads((REPO / "ignite.toml").read_text())
    cloud = config["pool"]["cloud"]
    skipped = [name for name in CLOUD_CLIENT_FAMILIES if name in cloud["skips"]]
    assert skipped == [], f"[pool.cloud] skips names client families: {skipped}"
    refused = [
        pattern
        for pattern in cloud["refuse_paths"]
        if pattern.startswith(("client/", "data/client/")) or pattern == "Cargo.toml"
    ]
    assert refused == [], f"[pool.cloud] refuse_paths names client paths: {refused}"


def test_skipping_client_test_excludes_its_product() -> None:
    declared = tomllib.loads(CHECKS)
    skips = {"client-test": "deferred", "skipped": "too slow in a container"}
    got = cloud_builds.builds(declared["product"], declared["family"], skips)
    assert "app" not in [b.product for b in got]


@pytest.mark.skipif(not ON_LINUX, reason="the producer runs GNU tar on Linux")
def test_pack_keeps_shared_units_and_both_sets_of_binaries(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    root: Path = tmp_path / "vellum"
    checks = root / "ignite/checks"
    checks.mkdir(parents=True)
    (checks / "products.toml").write_text(CHECKS)
    (root / "ignite.toml").write_text('[pool.cloud]\nskips.skipped = "too slow"\n')
    git(root, "init", "-q")
    gate: Path = tmp_path / cloud_pack.GATE_PACKED
    monkeypatch.setattr(cloud_pack, "CLEAN_SIZE", tmp_path / "clean-bytes")
    monkeypatch.setattr(cloud_pack, "GATE_TARGET", gate)
    monkeypatch.setattr(cloud_pack, "build_gate", lambda *args: gate.mkdir())
    monkeypatch.setattr(cloud_pack, "ZSTD", "gzip")
    outputs: dict[str, str] = {
        "app": "client/target/debug/app",
        "fuzz-tests": "engine/target/release/fuzz",
        "lints": "engine/target/clippy/debug/cache",
        "rust-tests": "engine/target/debug/tests",
    }

    def build(
        step: str, command: list[str], cwd: Path, env: None, target: Path
    ) -> None:
        assert target == root / (
            "engine/target/clippy" if step == "lints" else "target"
        )
        binary = root / outputs[step]
        binary.parent.mkdir(exist_ok=True, parents=True)
        binary.write_bytes(b"b")
        cache = target / "debug"
        (cache / "incremental").mkdir(exist_ok=True, parents=True)
        (cache / "incremental/stale").write_bytes(b"unused")
        (cache / "deps").mkdir(exist_ok=True)
        (cache / "deps/shared.rlib").write_bytes(b"unit")

    monkeypatch.setattr(cloud_pack, "build_retrying_link", build)
    folders, products = cloud_pack.run_builds(root, tmp_path)
    cloud_pack.write_manifest(root, "a" * 40, tmp_path, *folders, products=products)
    manifest = json.loads((root / cloud_pack.MANIFEST).read_text())
    assert {p["name"]: p["state"] for p in manifest["products"]} == {
        name: "built" for name in outputs
    }
    assert dict(manifest["sizes"]) == {
        "target": 4,
        "engine/target": 7,
        "client/target": 1,
        "count-gate": 0,
    }
    archive = tmp_path / "pack.tar.gz"
    cloud_pack.pack(root, archive, folders)
    members = subprocess.check_output(["tar", "-tzf", archive], text=True).splitlines()
    assert members[0] == cloud_pack.MANIFEST
    assert members.count("target/debug/deps/shared.rlib") == 1
    assert set(outputs.values()) <= set(members)
    assert not any("incremental/" in name for name in members)


@pytest.mark.skipif(not ON_LINUX, reason="the producer runs GNU tar on Linux")
def test_retry_keeps_the_recorder_linked_to_its_shared_unit(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root: Path = tmp_path / "vellum"
    unit = root / "target/debug/build/vellum_record/hash/out/record"
    recorder = root / "client/target/debug/record"
    boundary = root / "client/target/boundary/debug"
    for folder in (unit.parent, recorder.parent, boundary, root / "engine/target"):
        folder.mkdir(parents=True)
    unit.write_bytes(b"program")
    recorder.hardlink_to(unit)
    git(root, "init", "-q")
    gate = tmp_path / cloud_pack.GATE_PACKED
    gate.mkdir()
    monkeypatch.setattr(cloud_pack, "GATE_TARGET", gate)
    monkeypatch.setattr(cloud_pack, "ZSTD", "gzip")
    retry = cloud_builds.upload_options(root, cloud_builds.PACKED)[1]
    cloud_pack.write_manifest(root, "a" * 40, tmp_path, *retry)
    archive = tmp_path / "retry.tar.gz"
    cloud_pack.pack(root, archive, retry)
    unpacked = tmp_path / "unpacked"
    unpacked.mkdir()
    subprocess.run(["tar", "-xzf", archive, "-C", unpacked], check=True)
    assert (unpacked / recorder.relative_to(root)).samefile(
        unpacked / unit.relative_to(root)
    )
    assert not (unpacked / "client/target/boundary").exists()


def test_size_reports_only_published_target_packs(
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    name = cloud_pack.pack_name("a" * 40)
    monkeypatch.setattr(
        cloud_pack,
        "artifacts",
        lambda: [
            {"name": name, "bytes": 3_606_940_276},
            {"name": "ignite-linux.tar.zst", "bytes": 42},
        ],
    )
    assert cloud_pack.size(argparse.Namespace()) == 0
    assert capsys.readouterr().out == f"{name} 3606940276 bytes\n"


@pytest.fixture
def fixed_pack_time(monkeypatch: pytest.MonkeyPatch) -> None:
    now = datetime.fromisoformat("2026-12-21T12:00:00Z").timestamp()
    monkeypatch.setattr(cloud_pack.time, "time", lambda: now)


@pytest.mark.usefixtures("fixed_pack_time")
@pytest.mark.parametrize(
    ("name", "modified", "size", "builds"),
    [
        (cloud_pack.pack_name("b" * 40), "2026-12-21T11:01:00.000Z", 1024, False),
        (cloud_pack.pack_name("b" * 40), "2026-12-21T11:00:00.000Z", 1024, True),
        (cloud_pack.pack_name("b" * 40), "2026-12-21T10:59:00.000Z", 1024, True),
        (cloud_pack.pack_name("a" * 40), "2026-12-21T08:00:00.000Z", 1024, False),
        (cloud_pack.pack_name("b" * 40), "2026-12-21T11:01:00.000Z", 0, True),
        (
            f".{cloud_pack.pack_name('b' * 40)}.part",
            "2026-12-21T11:01:00.000Z",
            1024,
            True,
        ),
        ("cloud-target-recent-v1.txt", "2026-12-21T11:01:00.000Z", 1024, True),
        ("oracles-test.tar.zst", "2026-12-21T11:01:00.000Z", 1024, True),
        (None, "", 0, True),
    ],
)
def test_a_pack_with_no_recorded_start_counts_from_its_upload(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    name: str | None,
    modified: str,
    size: int,
    builds: bool,
) -> None:
    root: Path = tmp_path / "vellum"
    root.mkdir()
    commit = "a" * 40
    listed: list[dict[str, Any]] = [
        {"name": cloud_pack.ignite_name(commit), "modified": "2026-12-21T11:00:00.000Z"}
    ]
    if name is not None:
        listed.append({"name": name, "modified": modified, "bytes": size})
    built_at: list[Path] = []
    uploaded: list[str] = []

    def run_builds(checkout: Path, cargo_home: Path) -> cloud_pack.Built:
        built_at.append(checkout)
        return cloud_pack.Built(("target",), ())

    monkeypatch.setattr(cloud_pack, "CLONE", root)
    monkeypatch.setattr(cloud_pack, "STARTED", tmp_path / "pack-started.json")
    monkeypatch.setattr(cloud_pack, "staging_commit", lambda: commit)
    monkeypatch.setattr(cloud_pack, "artifacts", lambda: listed)
    monkeypatch.setattr(cloud_pack, "git", lambda *args: None)
    monkeypatch.setattr(cloud_pack, "ensure_pack_cargo_home", lambda: tmp_path)
    monkeypatch.setattr(cloud_pack, "run_builds", run_builds)
    monkeypatch.setattr(cloud_pack, "write_manifest", lambda *args, **kwargs: None)
    monkeypatch.setattr(cloud_pack, "pack", lambda root, out, folders: out.touch())
    monkeypatch.setattr(cloud_pack, "upload", lambda name, *args: uploaded.append(name))

    expected = cloud_pack.pack_name(commit)
    assert cloud_pack.build_once() == (expected if builds else None)
    assert built_at == ([root] if builds else [])
    assert uploaded == ([expected] if builds else [])


@pytest.mark.parametrize(
    ("build_minutes", "minutes_after_upload", "builds"),
    [
        # The next run starts a minute after a build that took 2 hours 15 minutes.
        (135, 1, True),
        (24, 1, False),
        (24, 35, False),
        (24, 36, True),
    ],
)
def test_the_hour_between_packs_counts_from_the_start_of_the_last_build(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    build_minutes: int,
    minutes_after_upload: int,
    builds: bool,
) -> None:
    root: Path = tmp_path / "vellum"
    root.mkdir()
    clock: float = datetime.fromisoformat("2026-12-23T02:56:00Z").timestamp()
    tip: str = "a" * 40
    listed: list[dict[str, Any]] = [
        {"name": cloud_pack.ignite_name(commit * 40)} for commit in "ab"
    ]

    def run_builds(checkout: Path, cargo_home: Path) -> cloud_pack.Built:
        nonlocal clock
        clock += build_minutes * 60
        return cloud_pack.Built(("target",), ())

    def upload(name: str, *args: object) -> None:
        modified = datetime.fromtimestamp(clock, timezone.utc).isoformat()
        listed.append({"name": name, "modified": modified, "bytes": 1024})

    monkeypatch.setattr(cloud_pack.time, "time", lambda: clock)
    monkeypatch.setattr(cloud_pack, "CLONE", root)
    monkeypatch.setattr(cloud_pack, "STARTED", tmp_path / "pack-started.json")
    monkeypatch.setattr(cloud_pack, "staging_commit", lambda: tip)
    monkeypatch.setattr(cloud_pack, "artifacts", lambda: listed)
    monkeypatch.setattr(cloud_pack, "git", lambda *args: None)
    monkeypatch.setattr(cloud_pack, "ensure_pack_cargo_home", lambda: tmp_path)
    monkeypatch.setattr(cloud_pack, "run_builds", run_builds)
    monkeypatch.setattr(cloud_pack, "write_manifest", lambda *args, **kwargs: None)
    monkeypatch.setattr(cloud_pack, "pack", lambda root, out, folders: out.touch())
    monkeypatch.setattr(cloud_pack, "upload", upload)

    assert cloud_pack.build_once() == cloud_pack.pack_name(tip)
    clock += minutes_after_upload * 60
    tip = "b" * 40
    expected = cloud_pack.pack_name(tip) if builds else None
    assert cloud_pack.build_once() == expected


@pytest.mark.usefixtures("fixed_pack_time")
@pytest.mark.parametrize("have_ignite", [False, True])
def test_recent_target_pack_still_publishes_missing_artifacts(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, have_ignite: bool
) -> None:
    root: Path = tmp_path / "vellum"
    root.mkdir()
    (root / "ignite.toml").touch()
    commit: str = "a" * 40
    release = cloud_pack.ignite_name(commit)
    oracle = "oracles-test.tar.zst"
    oracle_pins: Path = root / cloud_pack.oracle_pack.ORACLES
    oracle_pins.parent.mkdir(parents=True)
    listed: list[dict[str, Any]] = [
        {
            "name": cloud_pack.pack_name("b" * 40),
            "modified": "2026-12-21T11:01:00.000Z",
            "bytes": 1024,
        }
    ]
    if have_ignite:
        listed.append({"name": release})
    uploaded: list[str] = []

    def git(*args: str) -> str:
        if args[0] == "rev-parse":
            return "b" * 40
        assert args[-1] == commit
        oracle_pins.touch()
        return ""

    monkeypatch.setattr(cloud_pack, "CLONE", root)
    monkeypatch.setattr(cloud_pack, "STARTED", tmp_path / "pack-started.json")
    monkeypatch.setattr(cloud_pack, "staging_commit", lambda: commit)
    monkeypatch.setattr(cloud_pack, "artifacts", lambda: listed)
    monkeypatch.setattr(cloud_pack, "git", git)
    monkeypatch.setattr(cloud_pack.oracle_pack, "archive_name", lambda root: oracle)
    monkeypatch.setattr(cloud_pack, "run_waiting", lambda *args: 0)
    monkeypatch.setattr(cloud_pack, "upload", lambda name, *args: uploaded.append(name))
    monkeypatch.setattr(
        cloud_pack, "upload_ignite", lambda root, commit: uploaded.append(release)
    )
    monkeypatch.setattr(
        cloud_pack, "run_builds", lambda *args: pytest.fail("target build ran")
    )

    assert cloud_pack.build_once() is None
    assert uploaded == ([oracle] if have_ignite else [oracle, release])


def test_run_builds_omits_client_target_when_no_client_build_is_declared(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root: Path = tmp_path / "vellum"
    old_units = root / "engine/target/debug/deps"
    old_units.mkdir(parents=True)
    (old_units / "old.rlib").touch()
    checks = root / "ignite/checks"
    checks.mkdir(parents=True)
    (checks / "products.toml").write_text(CHECKS)
    (root / "ignite.toml").write_text(
        '[pool.cloud]\nskips.skipped = "too slow"\nskips.client-test = "deferred"\n'
    )
    monkeypatch.setattr(cloud_pack, "CLEAN_SIZE", tmp_path / "clean-bytes")
    monkeypatch.setattr(cloud_pack, "GATE_TARGET", tmp_path / cloud_pack.GATE_PACKED)
    monkeypatch.setattr(cloud_pack, "build_retrying_link", lambda *args: None)
    monkeypatch.setattr(cloud_pack, "build_gate", lambda *args: None)

    built = cloud_pack.run_builds(root, tmp_path / "cargo-home")
    assert built.folders == ("target", "engine/target")
    assert not old_units.exists()


@pytest.mark.parametrize("failed_product", ["app", "rust-tests"])
def test_a_failed_client_build_can_be_omitted_from_the_uploaded_pack(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, failed_product: str
) -> None:
    root: Path = tmp_path / "vellum"
    (root / "engine/target").mkdir(parents=True)
    (root / "client/target").mkdir(parents=True)
    checks = root / "ignite/checks"
    checks.mkdir(parents=True)
    (checks / "products.toml").write_text(CHECKS)
    (root / "ignite.toml").write_text('[pool.cloud]\nskips.skipped = "too slow"\n')
    commit = "a" * 40
    cargo_home = tmp_path / "cargo-home"
    built: list[str] = []
    tar_command: list[str] = []
    uploaded: list[str] = []

    def build_product(step: str, *args: object) -> None:
        built.append(step)
        if step == failed_product:
            raise cloud_pack.Failed(f"{step} exited with status 2", ["error[E0609]"])

    def run(step: str, command: list[str], cwd: Path) -> None:
        if step == "packing":
            tar_command.extend(command)
            Path(command[command.index("-cf") + 1]).touch()
        else:
            assert step == "ignite artifact put"
            uploaded.append(command[-1])

    monkeypatch.setattr(cloud_pack, "CLONE", root)
    monkeypatch.setattr(cloud_pack, "STARTED", tmp_path / "pack-started.json")
    monkeypatch.setattr(cloud_pack, "CLEAN_SIZE", tmp_path / "clean-bytes")
    monkeypatch.setattr(cloud_pack, "GATE_TARGET", tmp_path / cloud_pack.GATE_PACKED)
    monkeypatch.setattr(cloud_pack, "staging_commit", lambda: commit)
    monkeypatch.setattr(
        cloud_pack,
        "artifacts",
        lambda: [
            {"name": cloud_pack.ignite_name(commit)},
            {"name": cloud_builds.IGNITE.name(commit)},
        ],
    )
    monkeypatch.setattr(cloud_pack, "git", lambda *args: None)
    monkeypatch.setattr(cloud_pack, "reexec_if_changed", lambda commit: None)
    monkeypatch.setattr(cloud_pack, "ensure_pack_cargo_home", lambda: cargo_home)
    monkeypatch.setattr(cloud_pack, "build_retrying_link", build_product)
    monkeypatch.setattr(
        cloud_pack, "build_gate", lambda *args: built.append("count gate")
    )
    monkeypatch.setattr(cloud_pack, "write_manifest", lambda *args, **kwargs: None)
    monkeypatch.setattr(cloud_pack, "run", run)

    if failed_product == "rust-tests":
        with pytest.raises(cloud_pack.Failed, match="rust-tests exited with status 2"):
            cloud_pack.build_once()
        assert uploaded == []
    else:
        name = cloud_pack.pack_name(commit)
        assert cloud_pack.build_once() == name
        assert uploaded == [name]
        assert built == ["app", "fuzz-tests", "lints", "rust-tests", "count gate"]
        assert "engine/target" in tar_command and "target" in tar_command
        assert "count-gate" in tar_command
        assert "client/target" not in tar_command


@pytest.mark.parametrize("failed_product", ["client", "client-boundary"])
def test_a_failed_client_build_omits_only_that_product(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, failed_product: str
) -> None:
    root: Path = tmp_path / "vellum"
    checks = root / "ignite/checks"
    checks.mkdir(parents=True)
    git(root, "init", "-q")
    outputs = {
        "client": ("target", "client/target/debug"),
        "client-boundary": ("client/target/boundary",),
        "client-clippy": ("engine/target/clippy",),
        "client-headless": ("target", "client/target/debug"),
        "client-tests": ("target", "client/target/debug"),
        "rust-tests": ("target", "engine/target/debug"),
    }
    built: list[str] = []

    def build_product(step: str, *args: object) -> None:
        built.append(step)
        if step == failed_product:
            raise cloud_pack.Failed(f"{step} exited with status 2", ["error[E0609]"])

    monkeypatch.setattr(cloud_pack, "CLEAN_SIZE", tmp_path / "clean-bytes")
    monkeypatch.setattr(cloud_pack, "GATE_TARGET", tmp_path / cloud_pack.GATE_PACKED)
    monkeypatch.setattr(
        cloud_pack,
        "declared_builds",
        lambda _root: [
            cloud_builds.Build(
                name,
                "client" if name.startswith("client") else "engine",
                ["cargo", "build"],
                out,
            )
            for name, out in outputs.items()
        ],
    )
    monkeypatch.setattr(cloud_pack, "build_retrying_link", build_product)
    monkeypatch.setattr(cloud_pack, "build_gate", lambda *args: None)

    folders, products = cloud_pack.run_builds(root, tmp_path / "cargo-home")
    assert built == list(outputs)
    assert folders == cloud_builds.PACKED
    entries = {p.name: p.entry(folders) for p in products}
    omitted = entries.pop(failed_product)
    assert omitted["state"] == "omitted"
    assert omitted["reason"] == f"{failed_product} exited with status 2"
    assert {e["state"] for e in entries.values()} == {"built"}


def test_the_windows_cross_build_stays_out_of_the_pack(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    builds = [b.product for b in cloud_builds.declared_builds(REPO)]
    assert "client-windows-build" not in builds
    assert cloud_builds.unpacked_outputs(REPO) == ["client/target/windows-build"]
    # What an earlier producer built there is deleted, since `client/target` is packed whole.
    root: Path = tmp_path / "vellum"
    checks = root / "ignite/checks"
    checks.mkdir(parents=True)
    (checks / "client.toml").write_text(
        '[product.client-windows-build]\noutputs = ["client/target/windows-build"]\n'
    )
    (root / "ignite.toml").write_text("")
    for folder in ("target", "engine/target", "client/target/windows-build"):
        (root / folder).mkdir(parents=True)
    kept = root / "client/target/debug"
    kept.mkdir()
    monkeypatch.setattr(cloud_pack, "CLEAN_SIZE", tmp_path / "clean-bytes")
    monkeypatch.setattr(cloud_pack, "GATE_TARGET", tmp_path / cloud_pack.GATE_PACKED)
    monkeypatch.setattr(cloud_pack, "build_gate", lambda *args: None)
    cloud_pack.run_builds(root, tmp_path / "cargo-home")
    assert kept.is_dir()
    assert not (root / "client/target/windows-build").exists()


@pytest.fixture(autouse=True)
def same_toolchain(
    tmp_path_factory: pytest.TempPathFactory, monkeypatch: pytest.MonkeyPatch
) -> Path:
    """The packed folders were built by the toolchain in use, unless a test says otherwise."""
    record = tmp_path_factory.mktemp("producer") / "toolchain"
    record.write_text("rustc 1.99.0")
    monkeypatch.setattr(cloud_pack, "TOOLCHAIN", record)
    monkeypatch.setattr(cloud_pack, "toolchain", lambda _root: "rustc 1.99.0")
    return record


@pytest.mark.parametrize("recorded", ["rustc 1.98.0", None])
def test_a_new_toolchain_empties_the_packed_folders_once(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    same_toolchain: Path,
    recorded: str | None,
) -> None:
    if recorded is None:
        same_toolchain.unlink()
    else:
        same_toolchain.write_text(recorded)
    root: Path = tmp_path / "vellum"
    gate = tmp_path / cloud_pack.GATE_PACKED
    units: list[Path] = [
        root / "target/debug/deps",
        root / "engine/target/clippy",
        gate / "release",
    ]

    def make_units(name: str) -> None:
        for folder in units:
            folder.mkdir(parents=True, exist_ok=True)
            (folder / name).write_bytes(b"unit")

    make_units("old.rlib")
    (tmp_path / "clean-bytes").write_text("1000000")
    monkeypatch.setattr(cloud_pack, "CLEAN_SIZE", tmp_path / "clean-bytes")
    monkeypatch.setattr(cloud_pack, "GATE_TARGET", gate)
    monkeypatch.setattr(cloud_pack, "declared_builds", lambda _root: [])
    monkeypatch.setattr(cloud_pack, "unpacked_outputs", lambda _root: [])
    monkeypatch.setattr(cloud_pack, "build_gate", lambda *args: make_units("new.rlib"))

    cloud_pack.run_builds(root, tmp_path / "cargo-home")
    assert not any((folder / "old.rlib").exists() for folder in units)
    # The same toolchain's next round keeps what the last one built.
    monkeypatch.setattr(cloud_pack, "build_gate", lambda *args: None)
    cloud_pack.run_builds(root, tmp_path / "cargo-home")
    assert all((folder / "new.rlib").exists() for folder in units)


def test_a_container_with_15_gb_free_can_take_the_pack_without_its_parts(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A pack that needs 46.8 GB lists sizes that let a container leave out all but 11 GB."""
    root: Path = tmp_path / "vellum"
    # In tenths of a gigabyte.
    built = {
        "target/debug": 102,
        "target/release": 214,
        "engine/target/debug": 4,
        "engine/target/release": 2,
        "engine/target/clippy": 56,
        "client/target/boundary": 48,
        "client/target/debug": 2,
    }
    for folder in built:
        (root / folder).mkdir(parents=True)
    git(root, "init", "-q")
    monkeypatch.setattr(cloud_pack, "GATE_TARGET", tmp_path / cloud_pack.GATE_PACKED)
    monkeypatch.setattr(
        cloud_pack,
        "tree_bytes",
        lambda path: sum(
            size
            for folder, size in built.items()
            if (root / folder).is_relative_to(path)
        ),
    )
    (root / "engine").mkdir(exist_ok=True)
    cloud_pack.write_manifest(root, "a" * 40, tmp_path, *cloud_builds.PACKED)
    manifest = json.loads((root / cloud_pack.MANIFEST).read_text())
    margin = 40
    needed = sum(size for _, size in manifest["sizes"]) + margin
    assert needed == 468
    assert dict(manifest["parts"])["client/target/boundary"] == 48
    assert needed - sum(size for _, size in manifest["parts"]) <= 150
    # A pack without `engine/target` lists no part of it.
    cloud_pack.write_manifest(root, "a" * 40, tmp_path, "target")
    manifest = json.loads((root / cloud_pack.MANIFEST).read_text())
    assert manifest["parts"] == [["target/release", 214]]


@pytest.fixture(autouse=True)
def own_cargo_alias(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Keeps a test, and any script it starts, from repointing the machine's own Cargo home
    link to a temporary folder, which breaks a running pack build."""
    monkeypatch.setenv("VELLUM_CLOUD_CARGO_ALIAS", str(tmp_path / "cargo-alias"))


@pytest.fixture(autouse=True)
def no_upload_retries(monkeypatch: pytest.MonkeyPatch) -> None:
    """Tests that count uploads see one run per call unless they ask for retries."""
    monkeypatch.setattr(cloud_pack, "UPLOAD_ATTEMPTS", 1)
    monkeypatch.setattr(cloud_pack, "UPLOAD_PAUSE", 0)


@pytest.mark.parametrize("failures", [2, 4])
def test_an_upload_the_hub_drops_is_run_again(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, failures: int
) -> None:
    monkeypatch.setattr(cloud_pack, "UPLOAD_ATTEMPTS", 3)
    runs: list[str] = []

    def run(step: str, command: list[str], cwd: Path) -> None:
        runs.append(command[-1])
        if len(runs) <= failures:
            raise cloud_pack.Failed("exited with status 4", ["Broken pipe"])

    monkeypatch.setattr(cloud_pack, "run", run)
    if failures >= 3:
        with pytest.raises(cloud_pack.Failed):
            cloud_pack.upload("pack", tmp_path / "f", tmp_path)
        assert runs == ["pack"] * 3
    else:
        cloud_pack.upload("pack", tmp_path / "f", tmp_path)
        assert runs == ["pack"] * 3


def test_the_engine_and_client_target_folders_are_packed() -> None:
    assert cloud_builds.under_packed("target/debug/deps")
    assert cloud_builds.under_packed("engine/target")
    assert cloud_builds.under_packed("client/target/debug")
    assert not cloud_builds.under_packed("ignite/target")
    assert not cloud_builds.under_packed("client/target2")
    assert set(cloud_builds.PACKED) <= set(cloud_pack.TARGETS)


@pytest.mark.parametrize("failures", [1, 2, 3])
def test_failed_upload_retries_with_engine_and_count_gate(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, failures: int
) -> None:
    root: Path = tmp_path / "vellum"
    root.mkdir()
    commit = "a" * 40
    packs: list[tuple[str, ...]] = []
    uploads: list[str] = []
    monkeypatch.setattr(cloud_pack, "CLONE", root)
    monkeypatch.setattr(cloud_pack, "STARTED", tmp_path / "pack-started.json")
    monkeypatch.setattr(cloud_pack, "staging_commit", lambda: commit)
    monkeypatch.setattr(
        cloud_pack,
        "artifacts",
        lambda: [
            {"name": cloud_pack.ignite_name(commit)},
            {"name": cloud_builds.IGNITE.name(commit)},
        ],
    )
    monkeypatch.setattr(cloud_pack, "git", lambda *args: None)
    monkeypatch.setattr(cloud_pack, "reexec_if_changed", lambda commit: None)
    monkeypatch.setattr(cloud_pack, "ensure_pack_cargo_home", lambda: tmp_path)
    (root / "client/target/boundary").mkdir(parents=True)
    (root / "client/target/debug").mkdir()
    boundary = cloud_builds.PackedProduct("boundary", ("client/target/boundary",))
    client = cloud_builds.PackedProduct("client", ("target", "client/target/debug"))
    monkeypatch.setattr(
        cloud_pack,
        "run_builds",
        lambda *args: cloud_pack.Built(cloud_builds.PACKED, (boundary, client)),
    )
    contents: list[list[str]] = []

    def write_manifest(
        root: Path,
        commit: str,
        cargo_home: Path,
        *folders: str,
        products: tuple[cloud_builds.PackedProduct, ...],
    ) -> None:
        contents.append([p.entry(folders)["state"] for p in products])

    monkeypatch.setattr(cloud_pack, "write_manifest", write_manifest)

    def pack(root: Path, out: Path, folders: tuple[str, ...]) -> None:
        packs.append(folders)
        out.touch()

    def upload(step: str, command: list[str], cwd: Path) -> None:
        uploads.append(command[-1])
        if len(uploads) <= failures:
            raise cloud_pack.Failed("upload failed", ["Broken pipe"])

    monkeypatch.setattr(cloud_pack, "pack", pack)
    monkeypatch.setattr(cloud_pack, "run", upload)
    if failures == 3:
        with pytest.raises(cloud_pack.Failed, match="upload failed"):
            cloud_pack.build_once()
    else:
        assert cloud_pack.build_once() == cloud_pack.pack_name(commit)
    expected = [
        cloud_builds.PACKED,
        ("target", "engine/target", "client/target/debug"),
        ("target", "engine/target"),
    ]
    assert packs == expected[: failures + 1]
    assert (
        contents
        == [
            ["built", "built"],
            ["omitted", "built"],
            ["omitted", "partial"],
        ][: failures + 1]
    )
    assert uploads == [cloud_pack.pack_name(commit)] * len(packs)


def test_no_redundant_retry_when_only_client_debug_exists(tmp_path: Path) -> None:
    (tmp_path / "client/target/debug").mkdir(parents=True)
    other = ("target", "engine/target")
    assert cloud_builds.upload_options(tmp_path, cloud_builds.PACKED) == [
        cloud_builds.PACKED,
        other,
    ]
    assert cloud_builds.upload_options(tmp_path, other) == [other]


def test_the_hub_budget_holds_two_packs_and_the_oracles() -> None:
    config = tomllib.loads((REPO / "ignite.toml").read_text())
    assert config["hub"]["artifact_budget_gb"] == 16


def git(root: Path, *args: str) -> None:
    subprocess.run(["git", *args], cwd=root, check=True, capture_output=True)


def test_times_list_tracked_files_and_directories_but_not_targets(
    tmp_path: Path,
) -> None:
    root = tmp_path / "repo"
    (root / "engine/cards/set").mkdir(parents=True)
    (root / "engine/target/debug").mkdir(parents=True)
    (root / "target/debug/deps").mkdir(parents=True)
    (root / "target/debug/deps/lib.rlib").touch()
    (root / "engine/cards/set/card.rs").write_text("card")
    (root / "engine/Cargo.toml").write_text("[workspace]")
    (root / "engine/target/debug/out").write_text("built")
    (root / "notes.txt").write_text("untracked")
    git(root, "init", "-q")
    git(root, "add", "engine/cards", "engine/Cargo.toml")
    os.utime(root / "engine/cards/set", ns=(1, 1_700_000_000_123_456_789))

    got = dict(cloud_pack.times(root))
    assert list(got) == sorted(got)
    assert set(got) == {
        "engine",
        "engine/Cargo.toml",
        "engine/cards",
        "engine/cards/set",
        "engine/cards/set/card.rs",
    }
    assert got["engine/cards/set"] == 1_700_000_000_123_456_789
    assert got["engine/Cargo.toml"] == (root / "engine/Cargo.toml").stat().st_mtime_ns


@pytest.mark.parametrize("script", ["setup.sh", "setup_codex.sh"])
def test_cargo_environment_matches_the_container_config(script: str) -> None:
    """The pack must be built with the profile settings a container's Cargo config holds, or
    every fingerprint differs and the container rebuilds everything."""
    text = (REPO / "tools/cloud" / script).read_text()
    block = re.search(r"CARGO_SETTINGS='(.*?)'", text, re.S)
    assert block is not None
    config = tomllib.loads(block.group(1))
    expected: dict[str, str] = {}

    def walk(table: dict[str, Any], prefix: str) -> None:
        for key, value in table.items():
            name = f"{prefix}_{key.upper().replace('-', '_')}"
            if isinstance(value, dict):
                walk(value, name)
            else:
                expected[name] = value

    walk(config, "CARGO")
    assert cloud_pack.CARGO_ENV == expected
    if script == "setup_codex.sh":
        for key, value in expected.items():
            assert f"export {key}=${{{key}:-{value}}}" in text


@pytest.mark.skipif(ON_WINDOWS, reason="the pack uses Unix symlinks")
def test_set_check_uses_the_leases_registry_path(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    from vellum_tools import paths

    monkeypatch.setattr(paths, "REPO", tmp_path / "checkout")
    home = tmp_path / "registry-home"
    home.mkdir()
    session = tmp_path / "session"
    session.symlink_to(home)
    monkeypatch.setenv("CARGO_HOME", str(session))
    packed = cloud_pack.ensure_pack_cargo_home(tmp_path / "packed")
    record = tmp_path / ".checkout.cloud-pack-cargo-home"
    assert paths.run_env()["CARGO_HOME"] == str(session)
    record.write_text(f"{packed}\n")
    assert paths.run_env()["CARGO_HOME"] == str(packed)
    assert paths.cargo_env()["CARGO_HOME"] == str(packed)
    assert paths.cargo_env({"CARGO_HOME": str(session)})["CARGO_HOME"] == str(packed)
    from vellum_tools.client import cargo as client_cargo

    seen_env: list[dict[str, str]] = []

    def fake_run(cmd, cwd=None, env=None, check=False):  # type: ignore[no-untyped-def]
        seen_env.append(dict(env))
        return subprocess.CompletedProcess(cmd, 0)

    monkeypatch.setattr(client_cargo.subprocess, "run", fake_run)
    assert client_cargo.run(["build"]) == 0
    assert seen_env[-1]["CARGO_HOME"] == str(packed)
    packed.unlink()
    assert paths.run_env()["CARGO_HOME"] == str(session)
    assert paths.cargo_env()["CARGO_HOME"] == str(session)
    packed.mkdir()
    assert paths.run_env()["CARGO_HOME"] == str(session)


def test_pack_cargo_home_creates_and_updates_a_symlink(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    first, second = tmp_path / "first", tmp_path / "second"
    first.mkdir()
    second.mkdir()
    link = tmp_path / "cargo-alias"
    monkeypatch.setenv("CARGO_HOME", str(first))
    assert cloud_pack.ensure_pack_cargo_home(link) == link
    assert link.is_symlink() and link.resolve() == first
    monkeypatch.setenv("CARGO_HOME", str(second))
    cloud_pack.ensure_pack_cargo_home(link)
    assert link.is_symlink() and link.resolve() == second


def test_pack_cargo_home_preserves_a_real_directory(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    home, link = tmp_path / "home", tmp_path / "cargo-alias"
    home.mkdir()
    link.mkdir()
    (link / "keep").write_text("data")
    monkeypatch.setenv("CARGO_HOME", str(home))
    with pytest.raises(FileExistsError):
        cloud_pack.ensure_pack_cargo_home(link)
    assert (link / "keep").read_text() == "data"


def test_pack_cargo_home_creates_missing_parent_directory(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    home = tmp_path / "home"
    home.mkdir()
    link = tmp_path / "workspace/scratch/ignite-cloud-cargo-home"
    monkeypatch.setenv("CARGO_HOME", str(home))
    assert cloud_pack.ensure_pack_cargo_home(link, fallback=None) == link
    assert link.is_symlink() and link.resolve() == home


@pytest.mark.skipif(RUNS_AS_ROOT, reason="root can write any folder")
def test_pack_cargo_home_falls_back_when_primary_parent_is_unwritable(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    home = tmp_path / "home"
    home.mkdir()
    locked = tmp_path / "locked"
    locked.mkdir()
    locked.chmod(0o500)
    fallback = tmp_path / "fallback/ignite-cloud-cargo-home"
    monkeypatch.setenv("CARGO_HOME", str(home))
    try:
        chosen = cloud_pack.ensure_pack_cargo_home(
            locked / "scratch/ignite-cloud-cargo-home", fallback=fallback
        )
    finally:
        locked.chmod(0o700)
    assert chosen == fallback
    assert fallback.is_symlink() and fallback.resolve() == home
    assert "falling back to" in capsys.readouterr().err


def test_session_start_uses_the_pack_cargo_home() -> None:
    script = (REPO / "tools/cloud/session_start.sh").read_text()
    assert (
        f"cargo_alias=${{VELLUM_CLOUD_CARGO_ALIAS:-{cloud_pack.PACK_CARGO_HOME}}}"
        in script
    )
    assert 'mkdir -p "$(dirname "$cargo_alias")"' in script
    assert "export CARGO_HOME=$cargo_alias" in script


def test_setup_codex_uses_the_pack_cargo_home() -> None:
    script = (REPO / "tools/cloud/setup_codex.sh").read_text()
    assert f"VELLUM_CLOUD_CARGO_ALIAS:-{cloud_pack.PACK_CARGO_HOME}" in script
    assert not str(cloud_pack.PACK_CARGO_HOME).startswith("/tmp/")


def test_mirror_publishes_recent_cloud_packs_after_public_verification(
    tmp_path: Path,
) -> None:
    if sys.platform == "win32":
        pytest.skip("the mirror runs on a Unix hub")

    script: Path = tmp_path / "r2_put.sh"
    script.write_bytes((REPO / "tools/cloud/r2_put.sh").read_bytes())
    config = tomllib.loads((REPO / "ignite.toml").read_text())
    mirror_url: str = config["hub"]["mirror"]["url"]
    bucket: Path = tmp_path / "bucket"
    bucket.mkdir()
    recent = bucket / "cloud-target-recent-v1.txt"
    artifact: Path = tmp_path / "artifact"
    artifact.write_bytes(b"pack")
    commands: Path = tmp_path / "bin"
    commands.mkdir()

    wrangler = commands / "npx"
    wrangler.write_text("""#!/bin/sh
set -eu
key=${6#vellum-build-cache/}
[ "$key" != "$R2_TEST_FAILED_PUT" ] || exit 1
file=$8
case "$key" in *-recent-v1.txt)
  shift 9
  [ "$1" = --content-type ] && [ "$2" = text/plain ] || exit 2 ;;
esac
cp "$file" "$R2_TEST_BUCKET/$key"
""")
    wrangler.chmod(0o755)
    shell_fixture: Path = tmp_path / "mirror-functions.sh"
    shell_fixture.write_text("""curl() {
  local output key
  while [ "$#" -gt 1 ]; do
    case "$1" in
      --output) output=$2; shift 2 ;;
      --header|--max-time|--write-out) shift 2 ;;
      --silent|--show-error) shift ;;
      *) return 2 ;;
    esac
  done
  case "$1" in
    "$R2_TEST_URL/"*) key=${1#"$R2_TEST_URL/"} ;;
    *) return 2 ;;
  esac
  case "$R2_TEST_READ:$key" in
    missing:*.parts) printf 404; return ;;
    stale:*.parts) printf 'stale part list\\n' > "$output"; printf 200; return ;;
    unavailable:cloud-target-recent-v1.txt) printf 503; return ;;
  esac
  if [ -f "$R2_TEST_BUCKET/$key" ]; then
    cp "$R2_TEST_BUCKET/$key" "$output" || return
    printf 200
  else
    printf 404
  fi
}
""")
    trace: Path = tmp_path / "upload.log"

    def upload(
        name: str, *, read: str = "", failed_put: str = "", succeeds: bool = True
    ) -> None:
        with trace.open("w") as log:
            try:
                result = subprocess.run(
                    ["bash", "-x", str(script), str(artifact), name],
                    env={
                        "PATH": f"{commands}{os.pathsep}{os.defpath}",
                        "BASH_ENV": str(shell_fixture),
                        "TMPDIR": str(tmp_path),
                        "R2_TEST_BUCKET": str(bucket),
                        "R2_TEST_URL": mirror_url,
                        "R2_TEST_FAILED_PUT": failed_put,
                        "R2_TEST_READ": read,
                    },
                    # Write the trace directly so background uploads never hold a capture pipe open.
                    stdout=log,
                    stderr=subprocess.STDOUT,
                    timeout=120,
                )
            except subprocess.TimeoutExpired:
                tail = "\n".join(trace.read_text().splitlines()[-20:])
                pytest.fail(f"r2_put.sh {name} hung. Its last traced commands:\n{tail}")
        assert (result.returncode == 0) == succeeds, trace.read_text()

    commits = [f"{number:040x}" for number in range(17)]
    first = cloud_pack.pack_name(commits[0])
    second = cloud_pack.pack_name(commits[1])
    upload(cloud_builds.EXHAUST.name(commits[1]))
    exhaust = bucket / "cloud-exhaust-recent-v1.txt"
    assert exhaust.read_text() == f"{commits[1]}\n"
    assert not recent.exists()
    upload(first)
    assert (bucket / f"{first}.parts").read_text() == f"{first}.part-00 4\n"
    assert recent.read_text() == f"{commits[0]}\n"

    for read in ("missing", "stale", "unavailable"):
        upload(second, read=read, succeeds=False)
        assert recent.read_text() == f"{commits[0]}\n"
    for key in (f"{second}.part-00", f"{second}.parts", recent.name):
        upload(second, failed_put=key, succeeds=False)
        assert recent.read_text() == f"{commits[0]}\n"

    # Seed the mirror at capacity so checking the bound takes only one successful upload.
    previous = list(reversed(commits[1:]))
    recent.write_text("\n".join(previous) + "\n")
    upload(first)
    assert recent.read_text().splitlines() == [commits[0], *previous[:-1]]

    upload(second)
    expected = [commits[1], commits[0], *reversed(commits[3:])]
    assert recent.read_text().splitlines() == expected

    other = cloud_pack.ignite_name(commits[0])
    upload(other)
    assert (bucket / f"{other}.parts").read_text() == f"{other}.part-00 4\n"
    assert recent.read_text().splitlines() == expected
    binaries = bucket / "ignite-linux-recent-v1.txt"
    assert binaries.read_text() == f"{commits[0]}\n"

    # Any other kind of artifact has no list.
    upload("oracles-abc.tar.zst", read="missing")
    assert set(bucket.glob("*-recent-v1.txt")) == {recent, binaries, exhaust}


def test_builds_run_as_batch_class_runs() -> None:
    assert cloud_pack.batch(["cargo", "build"]) == [
        "ignite", "run", "--class", "batch", "--", "cargo", "build",
    ]  # fmt: skip


def test_batch_runs_carry_the_container_profile_in_the_command() -> None:
    """`ignite run` does not pass its caller's environment on, so the profile settings must be
    part of the command, or the pack's fingerprints match no container's build."""
    command = cloud_pack.batch(["cargo", "build"], {"CARGO_PROFILE_TEST_DEBUG": "x"})
    assert command == [
        "ignite", "run", "--class", "batch", "--",
        "env", "CARGO_PROFILE_TEST_DEBUG=x", "cargo", "build",
    ]  # fmt: skip


def test_setup_downloads_the_name_the_producer_uploads() -> None:
    """`fetch_ignite` in setup.sh asks the mirror for the artifact `ignite_name` names, and
    the hub keeps only the newest of them."""
    assert cloud_pack.ignite_name("abc") == "ignite-linux-abc.tar.zst"
    setup = (REPO / "tools/cloud/setup.sh").read_text()
    assert 'fetch_mirrored "ignite-linux-$commit.tar.zst"' in setup
    config = tomllib.loads((REPO / "ignite.toml").read_text())
    assert config["hub"]["artifact_keep"]["ignite-linux"] == 2


def test_a_packed_folder_is_cleaned_once_it_grows_past_the_limit() -> None:
    assert not cloud_pack.needs_clean(10**9, None)
    assert not cloud_pack.needs_clean(1_400, 1_000)
    assert cloud_pack.needs_clean(1_600, 1_000)


def test_tree_bytes_leave_out_incremental(tmp_path: Path) -> None:
    (tmp_path / "debug/incremental/x").mkdir(parents=True)
    (tmp_path / "debug/deps").mkdir(parents=True)
    (tmp_path / "debug/deps/lib.rlib").write_bytes(b"12345")
    (tmp_path / "debug/incremental/x/big").write_bytes(b"0" * 100)
    assert cloud_pack.tree_bytes(tmp_path) == 5


def test_a_run_waits_on_the_handle_until_the_command_ends(tmp_path: Path) -> None:
    """`ignite run` and `ignite wait` exit 5 while the daemon still runs the command; the
    producer waits again instead of counting the build as failed."""
    fake = tmp_path / "ignite"
    fake.write_text(
        "#!/bin/sh\n"
        f'n=$(cat "{tmp_path}/n" 2>/dev/null || echo 0); n=$((n + 1)); echo $n > "{tmp_path}/n"\n'
        'echo "$@" >> "' + str(tmp_path) + '/calls"\n'
        'if [ $n -lt 3 ]; then echo "next     ignite wait R-7"; exit 5; fi\n'
        "exit 0\n"
    )
    fake.chmod(0o755)
    env = {**os.environ, "PATH": f"{tmp_path}:{os.environ['PATH']}"}
    cloud_pack.run("build", ["ignite", "run", "--", "cargo", "build"], tmp_path, env)
    calls = (tmp_path / "calls").read_text().splitlines()
    assert calls == ["run -- cargo build", "wait R-7", "wait R-7"]


def test_a_run_that_fails_after_waiting_is_reported(tmp_path: Path) -> None:
    fake = tmp_path / "ignite"
    fake.write_text(
        "#!/bin/sh\n"
        'if [ "$1" = run ]; then echo "next     ignite wait R-8"; exit 5; fi\n'
        "echo error: it broke; exit 2\n"
    )
    fake.chmod(0o755)
    env = {**os.environ, "PATH": f"{tmp_path}:{os.environ['PATH']}"}
    with pytest.raises(cloud_pack.Failed) as failed:
        cloud_pack.run("build", ["ignite", "run", "--", "cargo"], tmp_path, env)
    assert "status 2" in failed.value.step
    assert failed.value.output[-1] == "error: it broke"


def test_a_run_retries_when_the_daemon_restarts_mid_wait(tmp_path: Path) -> None:
    """When `ignite-daemon` restarts while `ignite wait` is waiting, `ignite wait` exits 3 with
    `incomplete the daemon restarted while ...`; `run` retries the build command."""
    fake = tmp_path / "ignite"
    fake.write_text(
        "#!/bin/sh\n"
        f'n=$(cat "{tmp_path}/n" 2>/dev/null || echo 0); n=$((n + 1)); echo $n > "{tmp_path}/n"\n'
        'echo "$@" >> "' + str(tmp_path) + '/calls"\n'
        'if [ $n -eq 1 ]; then echo "next     ignite wait R-9"; exit 5; fi\n'
        "if [ $n -eq 2 ]; then printf \"%s\\n\" 'incomplete the daemon restarted while `ignite run` (R-9) ran, and it cannot be run again safely'; exit 3; fi\n"
        "exit 0\n"
    )
    fake.chmod(0o755)
    env = {**os.environ, "PATH": f"{tmp_path}:{os.environ['PATH']}"}
    cloud_pack.run("build", ["ignite", "run", "--", "cargo", "build"], tmp_path, env)
    calls = (tmp_path / "calls").read_text().splitlines()
    assert calls == ["run -- cargo build", "wait R-9", "run -- cargo build"]


def test_a_run_retries_when_the_daemon_drops_the_connection(tmp_path: Path) -> None:
    """`ignite run` exits 3 with "the connection to the daemon dropped ... before it named a
    handle" when the daemon goes away at the start; the build is run again."""
    fake = tmp_path / "ignite"
    fake.write_text(
        "#!/bin/sh\n"
        f'n=$(cat "{tmp_path}/n" 2>/dev/null || echo 0); n=$((n + 1)); echo $n > "{tmp_path}/n"\n'
        'echo "$@" >> "' + str(tmp_path) + '/calls"\n'
        "if [ $n -eq 1 ]; then echo 'unknown  the connection to the daemon dropped (reset) before it named a handle for `ignite run`, so whether it ran is unknown'; exit 3; fi\n"
        "exit 0\n"
    )
    fake.chmod(0o755)
    env = {**os.environ, "PATH": f"{tmp_path}:{os.environ['PATH']}"}
    cloud_pack.run("build", ["ignite", "run", "--", "cargo", "build"], tmp_path, env)
    calls = (tmp_path / "calls").read_text().splitlines()
    assert calls == ["run -- cargo build", "run -- cargo build"]


def test_a_non_restart_exit_3_is_not_retried(tmp_path: Path) -> None:
    fake = tmp_path / "ignite"
    fake.write_text(
        "#!/bin/sh\n"
        'echo "$@" >> "' + str(tmp_path) + '/calls"\n'
        "echo conflict: some other error; exit 3\n"
    )
    fake.chmod(0o755)
    env = {**os.environ, "PATH": f"{tmp_path}:{os.environ['PATH']}"}
    with pytest.raises(cloud_pack.Failed) as failed:
        cloud_pack.run(
            "build", ["ignite", "run", "--", "cargo", "build"], tmp_path, env
        )
    assert "status 3" in failed.value.step
    assert (tmp_path / "calls").read_text().splitlines() == ["run -- cargo build"]


def test_the_count_gate_folder_is_where_a_containers_gate_builds(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """The pack's owner stamp must be the one the cloud worker reads before building."""
    from vellum_tools import bench, count_gate

    # The pack builder and its cloud workers are x86-64, regardless of the test host.
    monkeypatch.setattr(bench.platform, "machine", lambda: "x86_64")
    build = count_gate.prebuild_command(REPO)
    script = bench.count_script("", build, bench.GATE_NAME, "/checkout", [])
    outside = cloud_pack.outside()
    assert outside["home"] == cloud_pack.GATE_HOME
    assert outside["stamps"] == [cloud_pack.GATE_STAMP]
    folder = f"$HOME/{cloud_pack.GATE_HOME}"
    assert f"CARGO_TARGET_DIR={folder} " in script
    assert f"$(cat {folder}/{cloud_pack.GATE_STAMP} 2>/dev/null)" in script


def test_the_count_gate_build_is_the_one_a_landing_runs() -> None:
    """The pack builds what a run of every `counts` check builds: the champion and tracked
    benchmarks in one `cargo bench --no-run`, read by the checkout's own code."""
    from vellum_tools import count_gate

    command = cloud_pack.gate_command(REPO)
    expected = count_gate.parallel_gate_build(
        count_gate.Gate("lucca_counts::decide::*", 0, 0.0)
    )
    assert command == [w for w in expected if not w.startswith("--message-format")]
    assert "--no-run" in command
    assert "lucca_counts" in command


@pytest.mark.skipif(not ON_LINUX, reason="The pack producer runs on Linux systemd")
def test_service_refreshes_an_obsolete_script_and_ignite_config(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    origin = tmp_path / "origin"
    script = origin / "tools/src/vellum_tools/cloud_pack.py"
    script.parent.mkdir(parents=True)
    config = origin / "ignite.toml"
    git(origin, "init", "-q", "-b", "staging")
    git(origin, "config", "user.email", "a@b.c")
    git(origin, "config", "user.name", "x")
    script.write_text(
        "import subprocess\n"
        'subprocess.run(["git", "fetch", "origin", "refs/ignite/green"], check=True)\n'
    )
    config.write_text('[repository]\ngreen = "refs/ignite/green"\n')
    git(origin, "add", ".")
    git(origin, "commit", "-qm", "old pack producer")
    clone = tmp_path / "clone"
    git(tmp_path, "clone", "-q", str(origin), str(clone))

    config.write_text('[repository]\nstaging = "staging"\n')
    script.write_text(
        "from pathlib import Path\n"
        'assert "green" not in Path("ignite.toml").read_text()\n'
        'print("refreshed producer")\n'
    )
    git(origin, "commit", "-qam", "remove green ref")

    home = tmp_path / "home"
    monkeypatch.setenv("HOME", str(home))
    monkeypatch.setattr(cloud_pack, "CLONE", clone)
    monkeypatch.setattr(cloud_pack, "STARTED", tmp_path / "pack-started.json")

    def systemctl(
        command: list[str], **kwargs: Any
    ) -> subprocess.CompletedProcess[str]:
        assert Path(command[0]).name == "systemctl"
        return subprocess.CompletedProcess(command, 0)

    with monkeypatch.context() as installing:
        installing.setattr(subprocess, "run", systemctl)
        assert cloud_pack.install(argparse.Namespace()) == 0
    assert "refs/ignite/green" in (clone / "ignite.toml").read_text()

    unit = (home / ".config/systemd/user/cloud-pack.service").read_text()
    for directive in ("ExecStartPre", "ExecStart"):
        command = next(
            line.split("=", 1)[1]
            for line in unit.splitlines()
            if line.startswith(f"{directive}=")
        )
        done = subprocess.run(
            shlex.split(command.removeprefix("-")),
            cwd=clone,
            capture_output=True,
            text=True,
            check=True,
        )
        if directive == "ExecStart":
            assert done.stdout.strip() == "refreshed producer"


def test_a_new_staging_commit_that_changes_the_script_runs_the_new_script(
    tmp_path: Path,
) -> None:
    """A direct build from an older checkout re-executes the script from the fetched tip.
    The fake hub lacks both packs on the first listing and has both after re-execution.
    """
    source = Path(cloud_pack.__file__).read_text()
    changed = source.replace(
        "    try:\n        commit = staging_commit()",
        '    print("NEW SCRIPT RUNS", flush=True)\n    try:\n        commit = staging_commit()',
        1,
    )
    assert changed != source
    script = "tools/src/vellum_tools/cloud_pack.py"
    origin = tmp_path / "origin"
    (origin / "tools/src/vellum_tools").mkdir(parents=True)
    git(origin, "init", "-q")
    git(origin, "config", "user.email", "a@b.c")
    git(origin, "config", "user.name", "x")
    (origin / script).write_text(source)
    for builds in ("cloud_builds.py", "oracle_pack.py"):
        builds = f"tools/src/vellum_tools/{builds}"
        (origin / builds).write_text((REPO / builds).read_text())
    git(origin, "add", ".")
    git(origin, "commit", "-qm", "old")
    old = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=origin, capture_output=True, text=True
    ).stdout.strip()
    (origin / script).write_text(changed)
    git(origin, "commit", "-qam", "new")
    tip = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=origin, capture_output=True, text=True
    ).stdout.strip()
    git(origin, "update-ref", "refs/heads/staging", tip)

    home = tmp_path / "home"
    clone = home / "cloud-pack" / "vellum"
    clone.parent.mkdir(parents=True)
    subprocess.run(["git", "clone", "-q", str(origin), str(clone)], check=True)
    git(clone, "checkout", "-q", "--detach", old)

    bin = tmp_path / "bin"
    bin.mkdir()
    fake = bin / "ignite"
    fake.write_text(
        "#!/bin/sh\n"
        'if [ -z "$VELLUM_CLOUD_PACK_REEXEC" ]; then echo \'{"artifacts": []}\'; exit 0; fi\n'
        f'echo \'{{"artifacts": [{{"name": "cloud-target-{tip}.tar.zst"}},'
        f'{{"name": "ignite-linux-{tip}.tar.zst"}}]}}\'\n'
    )
    fake.chmod(0o755)
    env = {
        **os.environ,
        "HOME": str(home),
        "PATH": f"{bin}:{os.environ['PATH']}",
    }
    env.pop(cloud_pack.REEXEC_VAR, None)
    # A cloud container sets it to a Cargo home outside the test's own.
    env.pop("CARGO_HOME", None)
    # The old script checks out the new commit, then runs the new script, which finds the hub
    # holding the pack and stops. Without the re-execution the first run would go on to build.
    done = subprocess.run(
        [sys.executable, str(clone / script), "build"],
        cwd=clone,
        env=env,
        capture_output=True,
        text=True,
        timeout=120,
    )
    assert done.returncode == 0, done.stdout + done.stderr
    assert done.stdout.count("NEW SCRIPT RUNS") == 1
    assert "the hub has" in done.stdout
    # The hub lacks the `cloud-ignite` pack, so the run linked a Cargo home: the test's own.
    assert (tmp_path / "cargo-alias").resolve() == (home / ".cargo").resolve()


def test_clearing_incremental_keeps_the_rest_of_the_target(tmp_path: Path) -> None:
    (tmp_path / "debug/incremental/x").mkdir(parents=True)
    (tmp_path / "debug/incremental/x/big").write_bytes(b"0" * 100)
    (tmp_path / "debug/deps").mkdir(parents=True)
    (tmp_path / "debug/deps/lib.rlib").write_bytes(b"12345")
    cloud_pack.clear_incremental(tmp_path)
    assert not (tmp_path / "debug/incremental").exists()
    assert (tmp_path / "debug/deps/lib.rlib").read_bytes() == b"12345"


def test_a_linker_failure_is_retried_once_after_clearing_incremental(
    tmp_path: Path,
) -> None:
    (tmp_path / "debug/incremental").mkdir(parents=True)
    marker = tmp_path / "ran"
    script = (
        "import pathlib, sys; m = pathlib.Path(sys.argv[1]); "
        "n = int(m.read_text()) if m.exists() else 0; m.write_text(str(n + 1)); "
        "print('rust-lld: error: undefined hidden symbol' if n == 0 else 'ok'); "
        "sys.exit(1 if n == 0 else 0)"
    )
    command = [sys.executable, "-c", script, str(marker)]
    cloud_pack.build_retrying_link("t", command, tmp_path, None, tmp_path)
    assert marker.read_text() == "2"
    assert not (tmp_path / "debug/incremental").exists()


def test_other_build_failures_are_not_retried(tmp_path: Path) -> None:
    marker = tmp_path / "ran"
    script = (
        "import pathlib, sys; m = pathlib.Path(sys.argv[1]); "
        "m.write_text(m.read_text() + 'x' if m.exists() else 'x'); "
        "print('error[E0308]: mismatched types'); sys.exit(1)"
    )
    command = [sys.executable, "-c", script, str(marker)]
    with pytest.raises(cloud_pack.Failed):
        cloud_pack.build_retrying_link("t", command, tmp_path, None, tmp_path)
    assert marker.read_text() == "x"


def test_a_clone_with_alternates_to_a_deleted_folder_is_detected(
    tmp_path: Path,
) -> None:
    info = tmp_path / ".git" / "objects" / "info"
    info.mkdir(parents=True)
    assert not cloud_pack.has_missing_alternates(tmp_path)
    (info / "alternates").write_text(str(tmp_path / "gone" / "objects") + "\n")
    assert cloud_pack.has_missing_alternates(tmp_path)
    (tmp_path / "gone" / "objects").mkdir(parents=True)
    assert not cloud_pack.has_missing_alternates(tmp_path)


def test_artifacts_retries_an_unreachable_hub_and_reports_its_error(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(cloud_pack, "UPLOAD_ATTEMPTS", 2)
    replies = [
        subprocess.CompletedProcess([], 4, "", "hub unreachable"),
        subprocess.CompletedProcess([], 0, '{"artifacts":[{"name":"a"}]}', ""),
    ]
    monkeypatch.setattr(subprocess, "run", lambda *a, **k: replies.pop(0))
    assert cloud_pack.artifacts() == [{"name": "a"}]
    assert not replies

    down = subprocess.CompletedProcess([], 4, "", "hub unreachable")
    monkeypatch.setattr(subprocess, "run", lambda *a, **k: down)
    with pytest.raises(cloud_pack.Failed) as failure:
        cloud_pack.artifacts()
    assert failure.value.output == ["hub unreachable"]


def test_failure_reporting_logs_the_ignite_error(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    def reject_ticket_list(command: list[str], **kwargs: Any) -> None:
        assert command[:3] == ["ignite", "ticket", "list"]
        raise subprocess.CalledProcessError(
            1, command, output='{"error":"repository.green was removed"}\n'
        )

    monkeypatch.setattr(subprocess, "run", reject_ticket_list)
    cloud_pack.report("The pack build failed.", file_if_none=True)
    assert "repository.green was removed" in capsys.readouterr().err


SETUP_STEPS: list[str] = re.findall(
    r'^step "(.*)" \d+ ', (REPO / "tools/cloud/setup.sh").read_text(), re.M
)


class Container:
    """A fake cloud container: the real `setup.sh` and `session_start.sh` in a git checkout,
    run with fake `curl`, `zstd`, `cargo` and `timeout` and no network. The fake `curl` serves
    files from `mirror/` and logs each request."""

    def __init__(self, root: Path) -> None:
        self.root: Path = root
        self.bin: Path = root / "bin"
        self.home: Path = root / "home"
        self.install: Path = root / "install"
        self.record: Path = root / "setup.json"
        for folder in (self.bin, self.home, self.install, root / "mirror"):
            folder.mkdir()
        origin = root / "origin"
        (origin / "tools/cloud").mkdir(parents=True)
        git(origin, "init", "-q")
        git(origin, "config", "user.email", "a@b.c")
        git(origin, "config", "user.name", "x")
        for name in ("setup.sh", "session_start.sh"):
            shutil.copy(REPO / "tools/cloud" / name, origin / "tools/cloud" / name)
        gate = Path("engine/crates/vellum_bench/count-gate.toml")
        (origin / gate.parent).mkdir(parents=True)
        shutil.copy(REPO / gate, origin / gate)
        profiles = tomllib.loads((origin / gate).read_text())["profile"]
        (valgrind,) = [
            profile["sharers"]["cloud"]["valgrind"]
            for profile in profiles.values()
            if "cloud" in profile.get("sharers", {})
        ]
        (origin / "tools/pyproject.toml").write_text('name = "vellum-tools"\n')
        (origin / "ignite").mkdir()
        (origin / "ignite/Cargo.toml").write_text("")
        (origin / "ignite.toml").write_text(
            '[repository]\nrelease = "refs/ignite/release"\n\n'
            '[hub.mirror]\nurl = "https://mirror.test/a"\n'
        )
        self.commits: list[str] = []
        for number in range(3):
            (origin / "n").write_text(str(number))
            git(origin, "add", ".")
            git(origin, "commit", "-qm", str(number))
            self.commits.append(self.rev(origin))
        # The release ref is the oldest commit; the checkout is two commits ahead of it.
        git(origin, "update-ref", "refs/ignite/release", self.commits[0])
        self.checkout: Path = root / "checkout"
        subprocess.run(
            ["git", "clone", "-q", str(origin), str(self.checkout)], check=True
        )
        self.script: Path = self.checkout / "tools/cloud/setup.sh"
        self.hook: Path = self.checkout / "tools/cloud/session_start.sh"
        self.requests: Path = root / "requests"
        self.requests.write_text("")
        self.cargo_calls: Path = root / "cargo-calls"
        self.cargo_calls.write_text("")
        self.extra_env: dict[str, str] = {}
        self.fake("timeout", 'shift\nexec "$@"')
        self.fake("python3", f'exec {shlex.quote(sys.executable)} "$@"')
        self.fake("zstd", "cat")
        # The simulated image has its packages unless a test models a missing
        # one. Never query or install packages on the host running the tests.
        self.fake("dpkg", 'test "$1" = -s')
        self.fake("dpkg-query", f"echo installed {valgrind}")
        self.fake("apt-get", "exit 1")
        for tool in ("just", "uv", "cargo-nextest"):
            self.fake(tool, "exit 0")
        self.fake("cargo", f'echo "$*" >> "{self.cargo_calls}"\nexit 1')
        self.fake(
            "curl",
            f'echo "$*" >> "{self.requests}"\n'
            "out=; url=\n"
            'while [ $# -gt 0 ]; do case "$1" in -o) out=$2; shift ;; http*) url=$1 ;; esac; '
            "shift; done\n"
            f'file="{root}/mirror/${{url##*/}}"\n'
            '[ -f "$file" ] || exit 22\n'
            'if [ -n "$out" ]; then cp "$file" "$out"; else cat "$file"; fi',
        )

    @staticmethod
    def rev(folder: Path) -> str:
        done = subprocess.run(
            ["git", "rev-parse", "HEAD"], cwd=folder, capture_output=True, text=True
        )
        return done.stdout.strip()

    def fake(self, name: str, body: str) -> None:
        path = self.bin / name
        path.write_text(f"#!/bin/sh\n{body}\n")
        path.chmod(0o755)

    def serve(self, commit: str, *, working: bool = True) -> None:
        """Publishes a release archive for `commit`, a tar holding an `ignite` that runs or
        not (the fake `zstd` is `cat`), with the index `fetch_mirrored` reads."""
        stage = self.root / f"stage-{commit}"
        stage.mkdir()
        ignite = stage / "ignite"
        ignite.write_text(
            "#!/bin/sh\n" + ("echo ignite 1\n" if working else "exit 1\n")
        )
        ignite.chmod(0o755)
        mirror = self.root / "mirror"
        name = f"ignite-linux-{commit}.tar.zst"
        subprocess.run(
            ["tar", "-cf", str(mirror / f"{commit}.part"), "-C", str(stage), "ignite"],
            check=True,
        )
        (mirror / f"{name}.parts").write_text(f"{commit}.part 0\n")

    def env(self, *, session: bool) -> dict[str, str]:
        env = {
            "PATH": f"{self.install}:{self.bin}:/usr/bin:/bin:/usr/sbin:/sbin",
            "HOME": str(self.home),
            "CARGO_HOME": str(self.home / "cargo"),
            "SETUP_BIN": str(self.install),
            "SETUP_RECORD": str(self.record),
            "VELLUM_CLOUD_CARGO_ALIAS": str(self.home / "cargo"),
            "CLAUDE_CODE_REMOTE": "true",
            "FETCH_MISSES": "3",
        }
        if session:
            env["SETUP_SESSION_START"] = "1"
        return env | self.extra_env

    def run_setup(self) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            ["bash", str(self.script)],
            env=self.env(session=True),
            capture_output=True,
            text=True,
            timeout=120,
        )

    def run_hook(self) -> str:
        (self.home / "cargo").mkdir(exist_ok=True)
        done = subprocess.run(
            ["bash", str(self.hook)],
            env=self.env(session=False),
            capture_output=True,
            text=True,
            timeout=120,
        )
        assert done.returncode == 0, done.stderr
        return done.stdout

    def write_record(self, steps: list[str]) -> None:
        script = subprocess.run(
            ["sha256sum", str(self.script)], capture_output=True, text=True
        ).stdout.split()[0]
        entries = ",".join(
            f'{{"name":"{n}","outcome":"ok","seconds":1}}' for n in steps
        )
        self.record.write_text(
            f'{{"script":"{script}","budget":300,"seconds":9,"steps":[{entries}]}}\n'
        )

    def installed(self) -> bool:
        return (self.install / "ignite").exists()

    def source_built(self) -> bool:
        return "build" in self.cargo_calls.read_text()


@pytest.fixture
def container(tmp_path: Path) -> Container:
    if not shutil.which("sha256sum"):
        pytest.skip("needs sha256sum")
    return Container(tmp_path)


def test_each_session_command_uses_the_cargo_home_of_the_unpacked_pack(
    container: Container,
) -> None:
    """A lease unpacks its pack after the hook has run, and the pack may have been built with
    another path to the registry. Cargo compiles every crate again under a different path.
    """
    env_file: Path = container.root / "session-env"
    session = container.root / "session-alias"
    packed = container.root / "pack-alias"
    packed.symlink_to(container.home / "cargo")
    container.extra_env = {
        "CLAUDE_ENV_FILE": str(env_file),
        "VELLUM_CLOUD_CARGO_ALIAS": str(session),
    }
    container.write_record(SETUP_STEPS)
    container.run_hook()

    def cargo_home() -> str:
        command = f'set -e; . "{env_file}"; printf %s "$CARGO_HOME"'
        return subprocess.run(
            ["bash", "-c", command], capture_output=True, text=True, check=True
        ).stdout

    record = container.root / ".checkout.cloud-pack-cargo-home"
    assert cargo_home() == str(session)
    record.write_text(f"{packed}\n")
    assert cargo_home() == str(packed)
    # A path that no longer leads to this container's registry is not used.
    packed.unlink()
    assert cargo_home() == str(session)


def test_a_snapshot_that_never_ran_setup_is_told_from_a_stale_one(
    container: Container,
) -> None:
    """An environment whose own script names the wrong checkout folder runs no `setup.sh` and
    leaves no record. Rebuilding its snapshot does not help, so the hook names the cause.
    """
    container.serve(container.commits[0])
    said = container.run_hook()
    assert "NEVER RAN tools/cloud/setup.sh" in said
    assert "it must run checkout/tools/cloud/setup.sh" in said
    assert "stale" not in said and container.installed()

    container.record.write_text('{"script":"0123abcd","steps":[]}\n')
    said = container.run_hook()
    assert "was stale or unfinished (the record names another version" in said
    assert "NEVER RAN" not in said


def test_a_matching_four_step_record_runs_setup_again(container: Container) -> None:
    container.serve(container.commits[0])
    container.write_record(SETUP_STEPS[:4])
    said = container.run_hook()
    assert "step ignite is not recorded as ok" in said and "finished" in said
    assert container.installed() and not container.source_built()


def test_a_missing_executable_runs_setup_again_when_every_step_is_ok(
    container: Container,
) -> None:
    container.serve(container.commits[0])
    container.write_record(SETUP_STEPS)
    assert "ignite --version does not run" in container.run_hook()
    assert container.installed()


def test_a_broken_executable_is_replaced(container: Container) -> None:
    container.serve(container.commits[0])
    container.write_record(SETUP_STEPS)
    broken = container.install / "ignite"
    broken.write_text("#!/bin/sh\nexit 1\n")
    broken.chmod(0o755)
    assert "ignite --version does not run" in container.run_hook()
    container.write_record(SETUP_STEPS)
    assert container.run_hook().startswith("The container's setup snapshot is current")


def test_a_complete_working_snapshot_skips_setup(container: Container) -> None:
    container.fake("ignite", "echo ignite 1")
    (container.install / "ignite").symlink_to(container.bin / "ignite")
    container.write_record(SETUP_STEPS)
    assert container.run_hook().startswith("The container's setup snapshot is current")
    assert container.requests.read_text() == ""


def test_an_interrupted_build_is_retried_and_reported_when_it_stays_incomplete(
    container: Container,
) -> None:
    """Nothing on the mirror and a source build that fails: the hook says it is still incomplete."""
    container.write_record(SETUP_STEPS[:4])
    said = container.run_hook()
    assert "is still incomplete" in said and "and finished" not in said
    assert not container.installed() and container.source_built()


def test_the_release_pin_is_tried_before_the_checkouts_ancestors(
    container: Container,
) -> None:
    container.serve(container.commits[0])
    done = container.run_setup()
    assert container.installed(), done.stdout
    tried = [r for r in container.requests.read_text().splitlines() if ".parts" in r]
    assert f"ignite-linux-{container.commits[0]}" in tried[0]
    assert not container.source_built()


def test_mirror_misses_are_bounded_before_the_source_build(
    container: Container,
) -> None:
    done = container.run_setup()
    indexes = [r for r in container.requests.read_text().splitlines() if ".parts" in r]
    assert len(indexes) == 3, done.stdout
    assert container.source_built()


def test_the_newest_mirrored_ignite_is_used_however_far_back_it_is(
    container: Container,
) -> None:
    """The mirror has no `ignite` for the release or any near ancestor, but its list names an
    older one: setup downloads that instead of compiling."""
    old = "d" * 40
    container.serve(old)
    (container.root / "mirror/ignite-linux-recent-v1.txt").write_text(f"{old}\n")
    done = container.run_setup()
    assert container.installed(), done.stdout
    assert not container.source_built()


def test_an_archive_whose_ignite_does_not_run_is_discarded(
    container: Container,
) -> None:
    container.serve(container.commits[0], working=False)
    container.run_setup()
    assert not container.installed()
    assert not (container.home / ".ignite/bin" / container.commits[0]).exists()


def serve_oracles(container: Container) -> Path:
    """Copies the oracle tools into the container's checkout and mirrors an archive of fake
    oracles for their key, with a JDK and an `mvn` that resolves the classpath while the
    repository holds `m2/ok`. Returns the oracles' cache."""
    source = container.checkout / "tools/src/vellum_tools"
    source.mkdir(parents=True)
    shutil.copy(REPO / "tools/src/vellum_tools/oracle_pack.py", source)
    (source / "oracles.py").write_text(
        f'X = Oracle(commit="{"a" * 40}", build=("install"))\n'
    )
    stage = container.root / "oracles"
    jar = stage / "forge/forge-gui-desktop/target"
    jar.mkdir(parents=True)
    (jar / "forge-gui-desktop-1-jar-with-dependencies.jar").write_text("")
    (stage / "xmage").mkdir()
    (stage / "m2").mkdir()
    (stage / "m2/ok").write_text("")
    for name in ("xmage", "forge"):
        (stage / f"{name}.built").write_text(f"{'a' * 40} install\n")
    key = subprocess.run(
        ["python3", "-I", str(source / "oracle_pack.py"), "key"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    mirror = container.root / "mirror"
    subprocess.run(
        ["tar", "-cf", str(mirror / "o.part"), "-C", str(stage), "."], check=True
    )
    (mirror / f"oracles-{key}.tar.zst.parts").write_text("o.part 0\n")
    jdk = container.root / "jdk"
    (jdk / "bin").mkdir(parents=True)
    (jdk / "bin/javac").write_text("")
    container.extra_env["JAVA_HOME"] = str(jdk)
    container.fake(
        "mvn",
        'out=; repo=\nfor a in "$@"; do case "$a" in -Dmdep.outputFile=*) out=${a#*=} ;; '
        "-Dmaven.repo.local=*) repo=${a#*=} ;; esac; done\n"
        '[ -f "$repo/ok" ] || { echo "[ERROR] missing artifact"; exit 1; }\n'
        'echo cp > "$out"',
    )
    return container.home / ".cache/vellum/oracles"


def oracle_outcome(container: Container) -> str:
    steps = json.loads(container.record.read_text())["steps"]
    return next(s["outcome"] for s in steps if s["name"] == "oracles")


def test_setup_installs_the_oracles_and_drops_a_marker_whose_probe_fails(
    container: Container,
) -> None:
    cache = serve_oracles(container)
    done = container.run_setup()
    assert oracle_outcome(container) == "ok", done.stdout
    (marker,) = cache.glob(".oracles-*")
    assert not list(cache.glob("*.tar.zst")) and not (cache / ".unpack").exists()
    # A cache that breaks, with the archive gone from the mirror: the step fails with the
    # probe's reason and the marker goes, so no oracle run trusts the cache offline.
    (cache / "m2/ok").unlink()
    for part in (container.root / "mirror").glob("oracles-*"):
        part.unlink()
    done = container.run_setup()
    assert oracle_outcome(container) == "failed"
    assert "missing artifact" in done.stdout and not marker.exists()


def test_stale_snapshot_transition_checks_existing_oracles_under_tight_budget(
    container: Container,
) -> None:
    """A stale snapshot whose script hash changed still verifies an already-installed oracle
    pack when 40 s remain (under the 45 s download minimum, above the 15 s check minimum),
    and reports no oracle failure."""
    container.serve(container.commits[0])
    cache = serve_oracles(container)
    done = container.run_setup()
    assert oracle_outcome(container) == "ok", done.stdout
    # Simulate an older snapshot: matching steps on disk, but a different setup.sh hash.
    record = json.loads(container.record.read_text())
    record["script"] = "0" * 64
    container.record.write_text(json.dumps(record) + "\n")
    container.extra_env["SETUP_BUDGET_SECONDS"] = "40"
    said = container.run_hook()
    assert "THE ORACLES" not in said, said
    assert oracle_outcome(container) == "ok"
    assert list(cache.glob(".oracles-*"))


def test_stale_snapshot_with_broken_oracles_and_tight_budget_skips_without_marker(
    container: Container,
) -> None:
    """When a stale snapshot's installed oracles fail their probe and fewer than 45 s remain
    for a fresh download, setup drops the false success marker, records a budget skip with the
    oracle key and reason, and session_start distinguishes it from a probe-only failure. The
    mirror has lost the archive, so the background installation cannot write the marker again.
    """
    container.serve(container.commits[0])
    cache = serve_oracles(container)
    done = container.run_setup()
    assert oracle_outcome(container) == "ok", done.stdout
    (marker,) = cache.glob(".oracles-*")
    (cache / "m2/ok").unlink()
    for part in (container.root / "mirror").glob("oracles-*"):
        part.unlink()
    record = json.loads(container.record.read_text())
    record["script"] = "0" * 64
    container.record.write_text(json.dumps(record) + "\n")
    container.extra_env["SETUP_BUDGET_SECONDS"] = "40"
    said = container.run_hook()
    assert not marker.exists()
    data = json.loads(container.record.read_text())
    step = next(s for s in data["steps"] if s["name"] == "oracles")
    assert step["outcome"] == "skipped"
    assert "budget skip" in step["detail"] and "missing artifact" in step["detail"]
    assert data["oracle_key"]
    assert "THE ORACLES WERE SKIPPED AT SETUP" in said
    assert f"oracles-{data['oracle_key']}" in said
    assert "budget skip" in said


def test_a_session_whose_setup_ran_out_of_time_gets_the_oracles_before_a_command_needs_them(
    container: Container, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Setup skips the packages and the oracles for lack of time. The hook installs both in the
    background, and a command that needs the oracles waits until they are in place."""
    if not shutil.which("flock") or not shutil.which("setsid"):
        pytest.skip("needs util-linux")
    container.serve(container.commits[0])
    cache: Path = serve_oracles(container)
    # Without its packages the container has no Maven, so the archive's probe fails.
    maven = container.bin / "mvn"
    maven.rename(container.root / "mvn")
    container.fake("dpkg", f'[ -f "{maven}" ]')
    container.fake("apt-get", f'sleep 1\ncp "{container.root}/mvn" "{maven}"')
    container.extra_env["SETUP_BUDGET_SECONDS"] = "14"
    said = container.run_hook()
    steps = json.loads(container.record.read_text())["steps"]
    outcomes = {step["name"]: step["outcome"] for step in steps}
    assert outcomes["system packages"] == outcomes["oracles"] == "skipped"
    assert "being installed in the background" in said

    # The hook returns before its child takes the lock. If the command goes first,
    # the child can overwrite its finished record with an empty one as we read it.
    # The child creates this record only after taking the lock.
    record = container.root / "setup-oracles.json"
    deadline = time.monotonic() + 10
    while not record.exists():
        assert time.monotonic() < deadline, "the background oracle setup did not start"
        time.sleep(0.01)

    for name, value in container.env(session=False).items():
        monkeypatch.setenv(name, value)
    # The hook's run and the command's must share a cache, as they do in a container.
    monkeypatch.setenv("VELLUM_CACHE", str(cache.parent))

    def ready() -> bool:
        return cloud_pack.oracle_pack.offline(cache, container.checkout)

    def refuse(*_args: object) -> bool:
        pytest.fail("the setup script left the oracles missing")

    monkeypatch.setattr(cloud_pack.oracle_pack, "fetch_prebuilt", refuse)
    monkeypatch.setattr(
        cloud_pack.oracle_pack.cloud_provision, "__defaults__", (container.checkout,)
    )
    cache.mkdir(parents=True, exist_ok=True)
    cloud_pack.oracle_pack.fetch_missing(cache, ready)
    assert ready() and cloud_pack.oracle_pack.probe(cache, container.checkout) is None
    later = json.loads(record.read_text())
    assert [step["outcome"] for step in later["steps"]] == ["ok", "ok"]


def test_simulated_oracle_failure_distinguishes_missing_archive_from_probe_error_and_retries(
    container: Container,
) -> None:
    """Missing archives and failing probes record distinct diagnostics with the oracle key,
    never keep a false success marker, and a retry after fixing the archive succeeds."""
    container.serve(container.commits[0])
    container.fake("cargo", "exit 0")
    cache = serve_oracles(container)
    mirror = container.root / "mirror"
    (parts_file,) = list(mirror.glob("oracles-*.parts"))
    parts_content = parts_file.read_text()
    # 1. Missing archive on mirror and hub.
    parts_file.unlink()
    said = container.run_hook()
    data = json.loads(container.record.read_text())
    step = next(s for s in data["steps"] if s["name"] == "oracles")
    assert step["outcome"] == "failed"
    assert "archive missing" in step["detail"]
    assert "THE ORACLES CANNOT RUN IN THIS CONTAINER" in said
    assert f"oracles-{data['oracle_key']}" in said
    assert "archive missing" in said
    assert not list(cache.glob(".oracles-*"))

    # 2. Archive present, but its probe fails (simulated broken m2).
    parts_file.write_text(parts_content)
    stage = container.root / "oracles"
    (stage / "m2/ok").unlink()
    subprocess.run(
        ["tar", "-cf", str(mirror / "o.part"), "-C", str(stage), "."],
        check=True,
    )
    said = container.run_hook()
    data = json.loads(container.record.read_text())
    step = next(s for s in data["steps"] if s["name"] == "oracles")
    assert step["outcome"] == "failed"
    assert "probe failed" in step["detail"] and "missing artifact" in step["detail"]
    assert "probe failed" in said and not list(cache.glob(".oracles-*"))

    # 3. Retry once the archive is fixed: succeeds and writes the marker.
    (stage / "m2/ok").write_text("")
    subprocess.run(
        ["tar", "-cf", str(mirror / "o.part"), "-C", str(stage), "."],
        check=True,
    )
    said = container.run_hook()
    assert "and finished" in said and "THE ORACLES" not in said
    assert oracle_outcome(container) == "ok"
    assert list(cache.glob(".oracles-*"))


def test_clippy_names_the_cargo_home_proxy_as_its_workspace_wrapper(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # Cargo hashes the workspace wrapper's path into every workspace unit, so the command
    # names it under `CARGO_HOME` as given (the pack's symlink), never the toolchain's folder.
    from vellum_tools.ignite import rust

    alias = tmp_path / "pack-cargo-home"
    monkeypatch.setenv("CARGO_HOME", str(alias))
    monkeypatch.setenv("RUSTUP_HOME", str(tmp_path / "elsewhere"))
    assert rust._clippy_prefix() == ["cargo", "clippy", "--locked"]
    driver = (
        alias
        / "bin"
        / ("clippy-driver.exe" if sys.platform == "win32" else "clippy-driver")
    )
    driver.parent.mkdir(parents=True)
    driver.write_text("")
    assert rust._clippy_prefix() == [
        "cargo",
        "check",
        "--locked",
        "--config",
        f"build.rustc-workspace-wrapper='{driver}'",
    ]


def _clippy_outputs(crate: Path) -> set[str]:
    """Cargo 1.101 puts each unit's outputs under build/<package>/<hash>/out."""
    from vellum_tools.ignite import rust

    build = crate / rust.CLIPPY_TARGET / "debug" / "build"
    outputs = {str(path.relative_to(build)) for path in build.glob("*/*/out/*")}
    assert any(name.startswith("tiny/") and name.endswith(".rmeta") for name in outputs)
    assert any(
        name.startswith("shared/") and name.endswith(".rmeta") for name in outputs
    )
    return outputs


def _clippy_units(
    crate: Path, alias: Path, monkeypatch: pytest.MonkeyPatch, verbose: bool = False
) -> tuple[set[str], str]:
    """Run the engine's Clippy command on a tiny package and report its units."""
    from vellum_tools.ignite import rust

    monkeypatch.setenv("CARGO_HOME", str(alias))
    prefix = rust._clippy_prefix()
    assert prefix[1] == "check"
    monkeypatch.setattr(rust, "_CLIPPY_PREFIX", prefix)
    command = rust.clippy_command(["-p", "tiny"])
    run = subprocess.run(
        [*command, *(["-v"] if verbose else [])],
        cwd=crate,
        capture_output=True,
        text=True,
        check=True,
    )
    return _clippy_outputs(crate), run.stderr


@pytest.mark.skipif(ON_WINDOWS, reason="the pack's CARGO_HOME alias is a symlink")
def test_clippy_units_are_reused_behind_the_same_cargo_home_and_rebuilt_after_an_edit(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capfd: pytest.CaptureFixture[str]
) -> None:
    # A container's `CARGO_HOME` is the pack's path, symlinked to a home whose driver lives in
    # another folder than the producer's. The units must keep their names there, and an edit
    # must still recheck the crate and report its lint.
    from vellum_tools import paths, workspace
    from vellum_tools.ignite import clippy_iteration

    home = Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo")
    proxy = home / "bin" / "clippy-driver"
    if shutil.which("cargo") is None or not proxy.is_file():
        pytest.skip("no rustup clippy-driver proxy")
    crate = tmp_path / "tiny"
    (crate / "src").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["shared", "dependent"]\nresolver = "3"\n'
        '[package]\nname = "tiny"\nversion = "0.1.0"\nedition = "2024"\n'
        '[dependencies]\nshared = { path = "shared" }\n'
    )
    shared = crate / "shared"
    (shared / "src").mkdir(parents=True)
    (shared / "Cargo.toml").write_text(
        '[package]\nname = "shared"\nversion = "0.1.0"\nedition = "2024"\n'
    )
    (shared / "src/lib.rs").write_text("pub fn f() -> u8 { 1 }\n")
    dependent = crate / "dependent"
    (dependent / "src").mkdir(parents=True)
    (dependent / "Cargo.toml").write_text(
        '[package]\nname = "dependent"\nversion = "0.1.0"\nedition = "2024"\n'
        '[dependencies]\ntiny = { path = ".." }\n'
    )
    (dependent / "src/lib.rs").write_text('compile_error!("dependent was checked");\n')
    source = crate / "src/lib.rs"
    source.write_text("pub fn f() -> u8 { shared::f() }\n")
    shutil.copyfile(REPO / "rust-toolchain.toml", crate / "rust-toolchain.toml")
    subprocess.run(
        ["cargo", "generate-lockfile"], cwd=crate, check=True, capture_output=True
    )
    sysroot = subprocess.run(
        ["rustc", "--print", "sysroot"],
        cwd=crate,
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    producer, container = tmp_path / "producer", tmp_path / "container"
    for side, driver in (
        (producer, proxy),
        (container, Path(sysroot) / "bin/clippy-driver"),
    ):
        (side / "bin").mkdir(parents=True)
        (side / "bin/clippy-driver").symlink_to(driver)
    alias = tmp_path / "pack-cargo-home"
    alias.symlink_to(producer)
    # Exercise the build override with a build script. Cargo must reuse both
    # that script and the library when the setup script supplies the settings.
    (crate / "build.rs").write_text("fn main() {}\n")
    setup = (REPO / "tools/cloud/setup.sh").read_text()
    block = re.search(r"CARGO_SETTINGS='(.*?)'", setup, re.S)
    assert block is not None
    (container / "config.toml").write_text(block.group(1))
    for key in cloud_pack.CARGO_ENV:
        monkeypatch.delenv(key, raising=False)
    monkeypatch.setenv("CARGO_HOME", str(alias))
    engine = ["cargo", "build", "--locked", "--profile", "test", "-v"]
    with monkeypatch.context() as pack:
        for key, value in cloud_pack.CARGO_ENV.items():
            pack.setenv(key, value)
        subprocess.run(engine, cwd=crate, capture_output=True, check=True)
        built, _ = _clippy_units(crate, alias, pack)
    alias.unlink()
    alias.symlink_to(container)
    warm = subprocess.run(engine, cwd=crate, capture_output=True, text=True, check=True)
    assert "Fresh tiny" in warm.stderr
    restored, output = _clippy_units(crate, alias, monkeypatch, verbose=True)
    assert restored == built
    assert "Fresh tiny" in output

    # The worker inherits its own Cargo home. The lease's record lets the
    # iteration command find the prepared wrapper through the producer's alias.
    (tmp_path / ".tiny.cloud-pack-cargo-home").write_text(str(alias))
    monkeypatch.setenv("CARGO_HOME", str(container))
    monkeypatch.setenv("CARGO_TERM_VERBOSE", "true")
    monkeypatch.setattr(paths, "REPO", crate)
    monkeypatch.setattr(paths, "ENGINE", crate)
    monkeypatch.setattr(
        workspace, "side_packages", lambda _: ("tiny", "shared", "dependent")
    )
    assert clippy_iteration.lint(["tiny"]) == 0
    output = capfd.readouterr().err
    assert "Fresh tiny" in output and "Fresh shared" in output
    assert "Running `" not in output

    source.write_text("pub fn f() -> u8 { shared::f() + 1 }\n")
    assert clippy_iteration.lint(["tiny"]) == 0
    output = capfd.readouterr().err
    assert "Fresh shared" in output
    assert "--crate-name tiny" in output
    assert "--crate-name shared" not in output
    assert _clippy_outputs(crate) == built

    source.write_text("pub fn f() -> u8 { return shared::f(); }\n")
    for _ in range(2):
        assert clippy_iteration.lint(["tiny"]) == 101
        output = capfd.readouterr().err
        assert "error: unneeded `return` statement" in output
        assert "clippy::needless_return" in output


def test_upload_ignite_pack_writes_scoped_manifest_and_preserves_started(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    root: Path = tmp_path / "vellum"
    (root / "engine/crates/a").mkdir(parents=True)
    (root / "engine/crates/a/lib.rs").write_text("// engine\n")
    (root / "ignite/crates/ignite_core").mkdir(parents=True)
    (root / "ignite/crates/ignite_core/lib.rs").write_text("// ignite\n")
    (root / "ignite/Cargo.toml").write_text("[workspace]\nmembers = []\n")
    (root / "ignite/checks").mkdir(parents=True)
    (root / "ignite/checks/rest.toml").write_text("""
[family.ignite]
kind = "regression"
platforms = ["macos", "linux"]
needs = ["ignite-tests"]

[family.ignite-clippy]
kind = "regression"
platforms = ["macos", "linux"]
needs = ["python-env"]

[product.ignite-tests]
dir = "ignite"
build = "cargo nextest run --no-run --locked {packages}"
outputs = ["ignite/target/debug"]
""")
    (root / "ignite.toml").write_text("[pool.cloud]\n")
    git(root, "init", "-q")
    git(root, "add", ".")
    commit = "b" * 40
    started_file = tmp_path / "pack-started.json"
    started_file.write_text(json.dumps({cloud_pack.pack_name("a" * 40): 100.0}))

    captured_manifest: dict[str, object] = {}
    uploaded: list[str] = []

    def fake_build(
        step: str, command: list[str], cwd: Path, env: object, target: Path
    ) -> None:
        (root / "ignite/target/debug").mkdir(parents=True, exist_ok=True)
        (root / "ignite/target/debug/unit.rlib").write_bytes(b"1234")
        if step == "ignite-clippy":
            (root / "ignite/target/clippy").mkdir(parents=True, exist_ok=True)
            (root / "ignite/target/clippy/clippy.rmeta").write_bytes(b"56")

    def fake_pack(
        pack_root: Path, out: Path, folders: tuple[str, ...], include_gate: bool = True
    ) -> None:
        assert folders == ("ignite/target",)
        assert include_gate is False
        captured_manifest.update(
            json.loads((pack_root / cloud_pack.MANIFEST).read_text())
        )
        out.write_bytes(b"pack")

    monkeypatch.setattr(cloud_pack, "CLONE", root)
    monkeypatch.setattr(cloud_pack, "STARTED", started_file)
    monkeypatch.setattr(cloud_pack, "build_retrying_link", fake_build)
    monkeypatch.setattr(cloud_pack, "pack", fake_pack)
    monkeypatch.setattr(cloud_pack, "upload", lambda name, *args: uploaded.append(name))

    expected = cloud_builds.IGNITE.name(commit)
    name = cloud_pack.upload_extra_pack(
        cloud_builds.IGNITE, root, commit, tmp_path / "cargo", 200.0
    )
    assert name == expected
    assert uploaded == [expected]
    assert captured_manifest["outside"] == []
    assert dict(captured_manifest["parts"]) == {"ignite/target/clippy": 2}  # type: ignore[arg-type]
    timed_paths = {path for path, _ in captured_manifest["times"]}  # type: ignore[misc]
    assert "ignite/crates/ignite_core/lib.rs" in timed_paths
    assert "engine/crates/a/lib.rs" not in timed_paths
    recorded = cloud_pack.pack_started(started_file)
    assert recorded[cloud_pack.pack_name("a" * 40)] == 100.0
    assert recorded[expected] == 200.0


@pytest.mark.parametrize("kind", ["cloud-ignite", "cloud-exhaust"])
def test_extra_pack_is_configured_for_mirror_and_retention(kind: str) -> None:
    config = tomllib.loads((REPO / "ignite.toml").read_text())
    assert config["hub"]["artifact_keep"][kind] == 1
    assert config["hub"]["mirror"]["refresh_hours"][kind] == 18
    mirror = (REPO / "tools/cloud/r2_put.sh").read_text()
    assert kind in mirror
    lifecycle = json.loads((REPO / "tools/cloud/r2_lifecycle.json").read_text())
    prefixes = {rule["conditions"]["prefix"] for rule in lifecycle["rules"]}
    assert f"{kind}-" in prefixes


def test_slim_checkout_fetches_only_the_exhaust_build_on_demand(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A recent default pack can be missing both release directories."""
    root: Path = tmp_path / "producer"
    checks = root / "ignite/checks"
    checks.mkdir(parents=True)
    shutil.copyfile(REPO / "ignite/checks/rest.toml", checks / "rest.toml")
    shutil.copyfile(REPO / "ignite.toml", root / "ignite.toml")
    (root / "engine/cards").mkdir(parents=True)
    (root / "engine/cards/card.rs").write_text("// card\n")
    git(root, "init", "-q")
    git(root, "add", ".")
    extra: cloud_builds.ExtraPack = cloud_builds.EXHAUST
    commit: str = "a" * 40
    stored: list[dict[str, Any]] = [
        {"name": name, "bytes": 1}
        for name in (
            cloud_pack.pack_name(commit),
            cloud_builds.IGNITE.name(commit),
            cloud_pack.ignite_name(commit),
        )
    ]
    monkeypatch.setattr(cloud_pack, "CLONE", root)
    monkeypatch.setattr(cloud_pack, "STARTED", tmp_path / "started")
    monkeypatch.setattr(cloud_pack, "staging_commit", lambda: commit)
    monkeypatch.setattr(cloud_pack, "artifacts", lambda: stored)
    monkeypatch.setattr(cloud_pack, "git", lambda *args: commit)
    monkeypatch.setattr(cloud_pack, "reexec_if_changed", lambda commit: None)
    monkeypatch.setattr(cloud_pack, "ensure_pack_cargo_home", lambda: tmp_path)
    monkeypatch.setattr(cloud_pack, "toolchain", lambda root: "current")
    (tmp_path / "exhaust-toolchain").write_text("old")
    target: Path = root / extra.target
    target.mkdir(parents=True)
    (target / "obsolete").touch()

    def build(
        step: str, command: list[str], cwd: Path, env: object, output: Path
    ) -> None:
        assert step == "exhaust-tests" and cwd == root / "engine"
        assert output == target and not (output / "obsolete").exists()
        assert command[-4:] == ["-p", "vellum_cards", "--test", "cards"]
        (output / "release/deps").mkdir(parents=True)
        (output / "release/deps/cards").write_bytes(b"warm")

    manifests: list[dict[str, Any]] = []

    def pack(
        checkout: Path, out: Path, folders: tuple[str, ...], include_gate: bool = True
    ) -> None:
        assert folders == (extra.target,) and not include_gate
        manifests.append(json.loads((checkout / cloud_pack.MANIFEST).read_text()))
        out.write_bytes(b"pack")

    def upload(name: str, file: Path, cwd: Path) -> None:
        assert name == extra.name(commit)
        stored.append({"name": name, "bytes": file.stat().st_size})

    monkeypatch.setattr(cloud_pack, "build_retrying_link", build)
    monkeypatch.setattr(cloud_pack, "pack", pack)
    monkeypatch.setattr(cloud_pack, "upload", upload)
    assert cloud_pack.build_once() is None
    assert cloud_pack.build_once() is None
    (manifest,) = manifests
    assert manifest["commit"] == commit
    assert manifest["sizes"] == [[extra.target, 4]]
    assert not manifest["parts"] and not manifest["outside"]
    assert manifest["products"] == [
        {"name": "exhaust-tests", "state": "built", "reason": ""}
    ]
    assert "engine/cards/card.rs" in dict(manifest["times"])
    assert extra.target not in dict(manifest["times"])

    # Ignite requests an extra pack by the first output of a compiling product.
    config = tomllib.loads((root / "ignite.toml").read_text())
    dirs = config["pool"]["cloud"]["packs"]["cloud-exhaust"]["dirs"]
    assert dirs == [extra.target]
    products = cloud_builds.declared(REPO, "product")
    assert products["exhaust-tests"]["outputs"] == dirs
    assert not cloud_builds.under_packed(extra.target)
    assert not any(
        cloud_builds.under_packed(build.outputs[0], tuple(dirs))
        for build in cloud_builds.declared_builds(REPO)
    )


class ReleaseFixture:
    """A repository with a release ref, the publisher's clone of it, and fakes for the hub's
    artifact list and upload, the fleet's machine state and the cross-build."""

    def __init__(self, tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
        self.origin: Path = tmp_path / "origin"
        self.origin.mkdir()
        git(self.origin, "init", "-q", "-b", "staging")
        self.commit: str = self.release("1")
        clone = tmp_path / "pack" / "vellum"
        clone.parent.mkdir()
        git(tmp_path, "clone", "-q", str(self.origin), str(clone))
        self.built: list[str] = []
        self.uploaded: list[str] = []
        self.during_build: list[str] = []
        self.cygnus_off = True
        self.now = 1000.0
        monkeypatch.setattr(cloud_pack, "CLONE", clone)
        monkeypatch.setattr(cloud_pack, "artifacts", self.artifacts)
        monkeypatch.setattr(cloud_pack, "upload", self.upload)
        monkeypatch.setattr(cloud_ignite, "machine_off", lambda _: self.cygnus_off)
        monkeypatch.setattr(cloud_ignite, "cross_build", self.cross_build)
        monkeypatch.setattr(time, "time", lambda: self.now)

    def release(self, source: str) -> str:
        """Lands an Ignite change and moves the release ref to it."""
        (self.origin / "ignite").mkdir(exist_ok=True)
        (self.origin / "ignite/main.rs").write_text(source)
        git(self.origin, "add", ".")
        git(self.origin, "commit", "-qm", source)
        git(self.origin, "update-ref", cloud_ignite.RELEASE_REF, "HEAD")
        head = ["git", "rev-parse", "HEAD"]
        return subprocess.check_output(head, cwd=self.origin, text=True).strip()

    def artifacts(self) -> list[dict[str, Any]]:
        return [{"name": name} for name in self.uploaded]

    def upload(self, name: str, file: Path, cwd: Path) -> None:
        self.uploaded.append(name)

    def cross_build(self, commit: str) -> int:
        self.built.append(commit)
        release = cloud_ignite.target_dir() / "x86_64-unknown-linux-gnu/release"
        release.mkdir(parents=True, exist_ok=True)
        (release / "ignite").write_text(commit)
        for source in self.during_build[:1]:
            del self.during_build[0]
            self.release(source)
        return 0

    def round(self) -> None:
        assert cloud_ignite.publish("cygnus", 600.0) == 0


@pytest.mark.skipif(ON_WINDOWS, reason="only a Mac runs the publisher")
def test_a_mac_publishes_each_release_cygnus_did_not(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fixture = ReleaseFixture(tmp_path, monkeypatch)
    fixture.round()
    fixture.round()
    assert fixture.uploaded == [cloud_builds.ignite_name(fixture.commit)]
    assert fixture.built == [fixture.commit]

    # A release that arrives during the build replaces the one being built.
    second = fixture.release("2")
    fixture.during_build = ["3"]
    fixture.round()
    third = fixture.built[-1]
    assert fixture.built == [fixture.commit, second, third]
    assert fixture.uploaded[1:] == [cloud_builds.ignite_name(third)]

    # Releases that arrive during every build give up only one of them.
    fixture.release("4")
    fixture.during_build = ["5", "6"]
    fixture.round()
    assert len(fixture.built) == 5
    assert fixture.uploaded[2:] == [cloud_builds.ignite_name(fixture.built[-1])]


@pytest.mark.skipif(ON_WINDOWS, reason="only a Mac runs the publisher")
def test_a_mac_waits_for_a_running_cygnus_and_skips_what_it_published(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    fixture = ReleaseFixture(tmp_path, monkeypatch)
    fixture.cygnus_off = False
    fixture.round()
    fixture.now += 599
    # A newer release does not restart the wait.
    fixture.release("2")
    fixture.round()
    assert fixture.built == []
    fixture.now += 1
    fixture.round()
    assert len(fixture.uploaded) == 1

    # Cygnus publishes a later commit with the same Ignite source as the release.
    third = fixture.release("3")
    (fixture.origin / "unrelated").write_text("")
    git(fixture.origin, "add", ".")
    git(fixture.origin, "commit", "-qm", "unrelated")
    head = ["git", "rev-parse", "HEAD"]
    later = subprocess.check_output(head, cwd=fixture.origin, text=True).strip()
    fixture.uploaded.append(cloud_builds.ignite_name(later))
    fixture.cygnus_off = True
    fixture.round()
    assert later != third
    assert len(fixture.built) == 1


@pytest.mark.parametrize("measured", [True, False])
def test_a_commit_counts_as_counted_only_when_the_gate_wrote_its_count(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, measured: bool
) -> None:
    clone = tmp_path / "clone"
    publisher = clone / "tools/src/vellum_tools/count_publish.py"
    publisher.parent.mkdir(parents=True)
    publisher.touch()

    def gate(command: list[str], *_: object) -> int:
        if measured:
            Path(command[-1]).write_text("{}")
        # What `ignite run` exits with for a count over the bar and for a failed count.
        return 2

    monkeypatch.setattr(cloud_pack, "CLONE", clone)
    monkeypatch.setattr(cloud_pack, "run_waiting", gate)
    cloud_pack.publish_count("a1")

    assert (tmp_path / "count-published").is_file() == measured
