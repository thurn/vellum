"""The client's families for Ignite: what each check reads, how each tool's output becomes one
result per check, and that the adapter imports none of the orchestration the switch deletes.
Running the programs is left to the families' own runs, which need the `client` build.
"""

from __future__ import annotations

import importlib.util
import json
import os
import re
import subprocess
import sys
import tomllib
from collections.abc import Callable
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import calibration, card_files, card_store, paths
from vellum_tools.system import WINDOWS
from vellum_tools.client import frame_profiles, gate, pack
from vellum_tools.ignite import Listed, RESULTS_ENV, Result
from vellum_tools.ignite import client as adapter
from vellum_tools.ignite import interface_matrix, rust
from vellum_tools.ignite import client_build, client_validation, client_windows
from vellum_tools.ignite import recording_references
from vellum_tools.ignite.client_profile_digests import PROFILE_FILES, ProfileDigests

from .test_client_pack import encode
from .test_ignite_inputs import client_packages, read_by

MANIFEST: Path = paths.REPO / "ignite" / "checks" / "client.toml"

FORBIDDEN: list[str] = str(
    "tokens lanes step_runner selection rust_fit python_fit runlog runstore verdicts budget "
    "hang flaky bisect slow_ci sweep nightly warm caches incidents deadline clock check_value "
    "checks"
).split()


def manifest() -> dict[str, dict[str, dict[str, object]]]:
    return tomllib.loads(MANIFEST.read_text())


@pytest.mark.parametrize(
    ("failure", "diagnostic"),
    [
        (
            "failures:\n\n---- bugs::capture stdout ----\n"
            "thread 'bugs::capture' panicked at bugs.rs:12:5:\n"
            "assertion failed: report contains the captured replay time\n\n"
            "failures:\n    bugs::capture\n\n"
            "test result: FAILED. 0 passed; 1 failed\n\n",
            "assertion failed: report contains the captured replay time",
        ),
        ("", "process didn't exit successfully: all.exe (exit code: 1)"),
    ],
)
def test_windows_runner_keeps_a_failed_target_before_later_passes(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    failure: str,
    diagnostic: str,
) -> None:
    passed: str = "running 50 tests\n" + "a successful test printed this line\n" * 150
    output: str = (
        "     Running tests/all/main.rs (all.exe)\n"
        "running 1 test\n\n"
        + failure
        + "error: test failed, to rerun pass `-p vellum_client --test all`\n"
    )
    if not failure:
        output += f"\nCaused by:\n  {diagnostic}\n"
    output += (
        "     Running tests/peak_allocation.rs (peak_allocation.exe)\n"
        + passed
        + "test result: ok. 50 passed; 0 failed\n"
        "error: 1 target failed:\n    `-p vellum_client --test all`\n"
    )
    wine = tmp_path / "wine"
    monkeypatch.setattr(client_windows.windows_cross, "missing", lambda: None)
    monkeypatch.setattr(
        client_windows.windows_cross, "wine_ready", lambda: (wine, None)
    )
    monkeypatch.setattr(client_windows.windows_cross, "environment", dict)
    monkeypatch.setattr(
        client_windows.windows_cross, "wine_environment", lambda _, env: env
    )
    recordings: Path = tmp_path / "recordings"
    recordings.write_bytes(b"")
    snapshot = tmp_path / "snapshot"
    recorder: Path = adapter.exe(snapshot / "client/target/debug/record")
    recorder.parent.mkdir(parents=True)
    recorder.touch()
    monkeypatch.setenv("IGNITE_PROGRAMS", str(snapshot))

    def record(program: Path) -> Path:
        assert program == recorder
        return recordings

    monkeypatch.setattr(pack, "record", record)
    monkeypatch.setattr(
        subprocess, "check_output", lambda *args, **kwargs: "recordings\n"
    )

    def command(_: Path, crate: str) -> list[str]:
        text, status = (output, 1) if crate == "vellum_client" else (passed, 0)
        return [
            sys.executable,
            "-c",
            f"import sys\nprint({text!r}, end='')\nsys.exit({status})",
        ]

    monkeypatch.setattr(client_windows, "test_command", command)
    check = "client-windows-test:vellum_client"
    desktop_check = "client-windows-test:vellum_desktop"
    failed, succeeded = client_windows.run_tests(tmp_path, [check, desktop_check])
    assert succeeded == Result(desktop_check, "pass")
    assert failed.check == check
    assert failed.outcome == "fail"
    assert "Running tests/all/main.rs (all.exe)" in failed.message
    assert diagnostic in failed.message
    if failure:
        assert "bugs::capture" in failed.message
    log = capsys.readouterr().err
    assert output + passed in log
    assert "\n".join(log.splitlines()[-40:]).endswith(
        f"{check} failed:\n{failed.message}"
    )


def test_the_adapter_imports_no_orchestration() -> None:
    code = (
        "import sys, vellum_tools.ignite.client; "
        "print(' '.join(m for m in sys.modules if m.startswith('vellum_tools.')))"
    )
    loaded = subprocess.run(
        [sys.executable, "-c", code], capture_output=True, text=True, check=True
    ).stdout.split()
    assert not [m for m in loaded if m.removeprefix("vellum_tools.") in FORBIDDEN]


def test_profile_changes_require_the_interface_and_native_tests_in_the_gate() -> None:
    families = manifest()["family"]
    interface = families["client-interface"]
    assert not interface.get("always")
    assert "always_when" not in interface
    native = families["client-test"]
    assert native["always"] is True
    assert native["always_when"] == ["data/client/profiles/*.json"]
    # An always-set family runs every test it has, and none of this one's reads a profile's
    # window list: such a landing spent 10 minutes on its 1,051 tests.
    platform = families["client-platform-test"]
    assert not platform.get("always")
    assert "always_when" not in platform


def test_client_level_rules_have_their_own_listed_inputs() -> None:
    family = manifest()["family"]["client-source"]
    assert family["always"] is True
    inputs = family["inputs"]
    assert isinstance(inputs, list)
    assert {
        "client/**",
        "data/client/*.json",
        "data/client/levels.json",
    }.isdisjoint(inputs)
    listed = {entry.check: entry.inputs for entry in adapter.LISTS["client-source"]()}
    assert "client-source:levels" not in listed
    assert adapter.source_run(["client-source:levels"]) == []
    levels = "data/client/levels.json"
    manifests = "client/crates/*/Cargo.toml"
    assert listed["client-source:crate-dependencies"] == [
        levels,
        "Cargo.toml",
        manifests,
    ]
    assert listed["client-source:toolkit-vocabulary"] == [levels, "client/crates/**"]
    assert "client-source:crate-size" not in listed
    assert listed["client-source:profile-words"] == ["client/crates/**/*.rs"]


def test_locked_client_resolution_catches_transitive_path_changes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    family = manifest()["family"]["client-source"]
    assert family["always"] is True and family["platforms"] == "any"
    assert family["needs"] == ["python-env"]
    inputs = {entry.check: entry.inputs for entry in adapter.LISTS["client-source"]()}
    assert inputs["client-source:lockfile"] == [
        "Cargo.lock",
        "Cargo.toml",
        "client/.cargo/config.toml",
        "client/crates/*/Cargo.toml",
        "engine/crates/*/Cargo.toml",
        "engine/cards/*/Cargo.toml",
        ".cargo/config.toml",
        "rust-toolchain.toml",
    ]

    def write(name: str, content: str) -> None:
        path = tmp_path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)

    def crate(name: str, dependencies: str = "") -> None:
        write(
            f"{name}/Cargo.toml",
            f'[package]\nname = "{Path(name).name}"\nversion = "0.1.0"\n'
            f'edition = "2021"\n{dependencies}',
        )
        write(f"{name}/src/lib.rs", "")

    write(
        "Cargo.toml",
        '[workspace]\nmembers = ["engine/crates/*", "client"]\nresolver = "2"\n',
    )
    crate("engine/crates/base")
    crate("engine/crates/extra")
    crate("client", '[dependencies]\nbase = { path = "../engine/crates/base" }\n')
    monkeypatch.setattr(adapter.paths, "REPO", tmp_path)
    monkeypatch.setenv("CARGO_NET_OFFLINE", "true")
    subprocess.run(
        ["cargo", "generate-lockfile", "--offline"],
        cwd=tmp_path / "client",
        check=True,
        capture_output=True,
    )
    assert adapter.source_run(["client-source:lockfile"])[0].outcome == "pass"
    crate("engine/crates/base", '[dependencies]\nextra = { path = "../extra" }\n')
    stale = adapter.source_run(["client-source:lockfile"])[0]
    assert stale.outcome == "fail" and "Cargo.lock" in stale.message
    subprocess.run(
        ["cargo", "generate-lockfile", "--offline"],
        cwd=tmp_path / "client",
        check=True,
        capture_output=True,
    )
    assert adapter.source_run(["client-source:lockfile"])[0].outcome == "pass"
    assert not (tmp_path / "client/target").exists()


def test_frame_budgets_are_advisory_and_client_expectations_are_test_paths() -> None:
    families = manifest()["family"]
    for name in (adapter.FRAME_LIMITS_FAMILY, "client-gate"):
        assert families[name]["kind"] == "exploration", name
    config = tomllib.loads((paths.REPO / "ignite.toml").read_text())
    assert {
        "data/client/budgets.json",
        "data/client/gates.json",
        "data/client/conventions/**",
        "data/client/screens.json",
    } <= set(config["repository"]["test_paths"])


def frame(index: int, **counts: float) -> dict[str, object]:
    keys = [
        *gate.COUNTERS,
        *gate.LOAD,
        *gate.BLENDED_AREA,
        *gate.BLENDED_AREAS_BY_BAND,
        "frame_allocations",
    ]
    every = {c: 1.0 for c in keys}
    every["frame_allocations"] = 0
    return {"frame": index, "ms": index * 16, "phase": "rest", **every, **counts}


@pytest.fixture
def frame_profile(monkeypatch: pytest.MonkeyPatch) -> None:
    profile = calibration.Profile(
        "fixture", "a" * 40, "client-frame-native/v1", {}, {"base": "budgets.json"}
    )
    monkeypatch.setattr(frame_profiles, "native", lambda: profile)


@pytest.mark.usefixtures("frame_profile")
def test_gate_reports_budget_failures_and_missing_boards(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    output: str = json.dumps(
        {
            "boards": [
                {
                    "name": name,
                    "frames": [frame(0, resolved=1), frame(1, elements=3, resolved=1)],
                    "handle_allocations": 0,
                    "first_frame_allocation": None,
                }
                for name in ("held", "over", "baseline-only")
            ],
            "enhanced": [
                {
                    "name": f"{name} enhanced",
                    "frames": [
                        frame(0, particles=1, resolved=1),
                        frame(1, particles=1, resolved=1),
                    ],
                }
                for name in ("held", "over")
            ],
        }
    )
    board = gate.parse(output)[0]
    held: dict[str, gate.Budget] = {
        m.key: gate.Budget(max=gate.number(m.key, m.value) + 1, why="test budget")
        for m in gate.measure(board)
        if m.key != "frame_allocations"
    }
    budgets: gate.Budgets = {
        "boards": {
            "held": held,
            "over": {**held, "worst_frame_elements": {"max": 2, "why": "test budget"}},
            "baseline-only": held,
        },
        "enhanced": {"particles": {"max": 2, "why": "test budget"}},
        "scaling": {},
        "trend": {"adjacent_percent": 5, "weekly_percent": 10},
    }

    def run(command: list[str]) -> subprocess.CompletedProcess[str]:
        return subprocess.CompletedProcess[str](command, 0, output, "")

    monkeypatch.setattr(adapter, "run_out", run)
    monkeypatch.setattr(gate, "read_budgets", lambda: budgets)
    results = adapter.gate_run(
        [f"client-gate:{name}" for name in ("held", "over", "absent", "baseline-only")]
    )
    assert [(r.check, r.outcome) for r in results] == [
        ("client-gate:held", "pass"),
        ("client-gate:over", "fail"),
        ("client-gate:absent", "incomplete"),
        ("client-gate:baseline-only", "incomplete"),
    ]
    assert "over its budget 2" in results[1].message
    assert "status 0 without a complete" in results[2].message
    assert "client-gate:over: over" in capsys.readouterr().err


@pytest.mark.parametrize(
    ("returncode", "stdout", "stderr", "evidence"),
    [
        (1, "", "", "without a complete"),
        (2, "runner progress", "runner error", "without a complete"),
        (0, "truncated report", "", "invalid board output"),
    ],
)
@pytest.mark.usefixtures("frame_profile")
def test_gate_runner_failures_report_incomplete_rows(
    returncode: int,
    stdout: str,
    stderr: str,
    evidence: str,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    def run(command: list[str]) -> subprocess.CompletedProcess[str]:
        return subprocess.CompletedProcess(command, returncode, stdout, stderr)

    def budgets() -> gate.Budgets:
        return {
            "boards": {},
            "enhanced": {},
            "scaling": {},
            "trend": {"adjacent_percent": 5, "weekly_percent": 10},
        }

    monkeypatch.setattr(adapter, "run_out", run)
    monkeypatch.setattr(gate, "read_budgets", budgets)
    target = tmp_path / "results.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(target))
    monkeypatch.setattr(pack, "record", lambda _: tmp_path / "recordings")
    checks = ["client-gate:pay-default", "client-gate:stress-verbs"]
    assert adapter.main(["client-gate", "run", *checks]) == 0
    rows = [json.loads(line) for line in target.read_text().splitlines()]
    assert [(row["check"], row["outcome"]) for row in rows] == [
        (check, "incomplete") for check in checks
    ]
    assert all(f"status {returncode}" in row["message"] for row in rows)
    assert all(evidence in row["message"] for row in rows)
    log = capsys.readouterr().err
    assert f"gate exited with status {returncode}" in log
    assert stdout in log and stderr in log


def test_native_gate_without_a_profile_cannot_pass(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("IGNITE_MACHINE", "unknown-test-verifier")
    monkeypatch.setattr(adapter, "cards_by_recording", lambda: {})
    monkeypatch.setattr(adapter, "gate_boards", lambda: ["stress-255"])
    (listed,) = adapter.gate_list()
    assert listed.check == "client-gate:stress-255"
    assert not listed.digest
    (result,) = adapter.gate_run([listed.check])
    assert result.outcome == "incomplete"
    assert "unknown-test-verifier" in result.message


def test_b3d_clippy_preserves_diagnostics_after_an_unsuccessful_exit(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    output: str = "\n".join(
        json.dumps(row)
        for row in [
            {
                "reason": "compiler-artifact",
                "package_id": "path+file:///w/crates/kit_scene#0.1.0",
            },
            {
                "reason": "compiler-message",
                "package_id": "path+file:///w/crates/app_client#0.1.0",
                "message": {
                    "level": "error",
                    "rendered": "error: mismatched types",
                    "spans": [
                        {
                            "file_name": "crates/app_client/src/lib.rs",
                            "line_start": 17,
                            "is_primary": True,
                        }
                    ],
                },
            },
        ]
    )

    def run(command: list[str], **options: object) -> subprocess.CompletedProcess[str]:
        assert options["cwd"] == paths.ENGINE
        print("Finished `dev` profile", file=sys.stderr)
        return subprocess.CompletedProcess(command, 1, output)

    monkeypatch.setattr(subprocess, "run", run)
    results = adapter.clippy_run(
        ["client-clippy:kit_scene", "client-clippy:app_client"]
    )
    assert results == [
        Result(
            "client-clippy:kit_scene",
            "incomplete",
            "cargo clippy exited with status 1 before confirming the package result",
        ),
        Result(
            "client-clippy:app_client",
            "fail",
            "error: mismatched types",
            "client/crates/app_client/src/lib.rs:17",
        ),
    ]
    log = capsys.readouterr().err
    assert "Finished `dev` profile" in log
    assert "client-clippy:kit_scene: cargo clippy exited with status 1" in log
    assert "client-clippy:app_client: error: mismatched types" in log


def test_format_results_blame_the_package_that_holds_the_file() -> None:
    root = paths.REPO / "client" / "crates"
    output = f"Diff in {root}/app_client/src/lib.rs:12:\n-a\n+b\n"
    dirs = {
        "app_client": "client/crates/app_client",
        "vellum_inspect": "client/crates/vellum_inspect",
    }
    results = adapter.format_results(1, output, dirs, ["app_client", "vellum_inspect"])
    assert results == [
        Result(
            "client-format:app_client",
            "fail",
            "not formatted (run `just fmt`):\nclient/crates/app_client/src/lib.rs",
            "client/crates/app_client/src/lib.rs:12",
        ),
        Result("client-format:vellum_inspect", "pass"),
    ]


def test_boundary_adapter_leaves_compilation_to_the_required_product(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    name = "client-boundary"
    check = f"{name}:typecheck"
    checks = manifest()
    family = checks["family"][name]
    assert family["list_needs"] == ["python-env"]
    assert family["needs"] == ["python-env", name]
    assert family["builds"] and checks["product"][name]["compiles"]

    def unexpected_command(*args: object, **kwargs: object) -> None:
        pytest.fail("listing or reporting the boundary check started a command")

    monkeypatch.setattr(subprocess, "run", unexpected_command)
    monkeypatch.delenv(RESULTS_ENV, raising=False)
    assert adapter.main([name, "list"]) == 0
    assert [json.loads(line) for line in capsys.readouterr().out.splitlines()] == [
        {"check": check}
    ]
    assert adapter.main([name, "run", check]) == 0
    assert [json.loads(line) for line in capsys.readouterr().out.splitlines()] == [
        {"check": check, "outcome": "pass"}
    ]


def test_client_build_products_and_windows_suites_hash_embedded_audio() -> None:
    audio = {"data/audio/manifest.json", "data/audio/loops.json"}
    products = manifest()["product"]
    # Native test verdicts pick up embedded files from Cargo's dep-info. The
    # products that build the binaries still need the files in their own keys.
    for name in (
        "client",
        "client-boundary",
        "client-clippy",
        "client-headless",
        "client-frames",
        "client-recorder",
        "client-tests",
        "client-windows-build",
    ):
        assert audio.issubset(cast(list[str], products[name]["inputs"])), name
    suites = {check.check: check.inputs for check in client_windows.test_checks()}
    for crate in ("vellum_client", "vellum_host"):
        assert audio.issubset(suites[f"{client_windows.TEST_FAMILY}:{crate}"]), crate


def test_frame_counts_sweep_keeps_guest_coverage() -> None:
    name = "client-frame-counts"
    family = cast(dict[str, list[str]], manifest()["family"][name])
    assert family["platforms"] == ["macos", "windows"]
    assert family["defer_platforms"] == ["windows"]
    machines = cast(
        dict[str, dict[str, list[str]]],
        tomllib.loads((paths.REPO / "ignite.toml").read_text())["machine"],
    )
    assert name not in machines["cygnus"]["families"]
    assert name not in machines["cygnus"]["tip_families"]


def test_cygnus_keeps_its_native_frame_count_profile() -> None:
    profiles = cast(
        dict[str, dict[str, dict[str, dict[str, str]]]],
        json.loads((paths.REPO / "data/client/frame-calibration.json").read_text())[
            "instructions"
        ],
    )
    own = profiles["m-7502c9a2"]
    assert own["runtime"]["backend"] == "native"
    assert "sharers" not in profiles["m-1d943bdd"]


def test_client_test_commands_select_the_same_cargo_targets() -> None:
    config = manifest()
    product = config["product"]["client-tests"]
    assert product["dir"] == "client"
    assert product["grows"] is True
    assert product["outputs"] == ["target", "client/target/debug"]
    scope = "--locked --cargo-quiet {packages} --tests"
    assert product["build"] == f"cargo nextest run --no-run {scope}"
    for name in ("client-test", "client-platform-test"):
        family = config["family"][name]
        assert family["list_needs"] == ["client-tests"]
        assert "client-tests" in cast(list[str], family["needs"])
        assert str(family["list"]).startswith(
            f"cargo nextest list {scope} --cargo-message-format "
        )
        assert f" tests cargo nextest run {scope} --profile ignite " in str(
            family["run"]
        )


def test_shared_build_enables_dev_only_workspace_features() -> None:
    """`[product.client]` builds every library in one workspace invocation with the features
    that `[dev-dependencies]` activate in `[product.client-tests]`, so both products share
    identical library units in `client/target/debug`.
    """
    idx = client_build.shared_build().index("--features")
    features = set(client_build.shared_build()[idx + 1].split(","))
    assert features == {"game_play/driver", "vellum_host/drive", "tools"}
    assert "--lib" in client_build.shared_build()
    assert "--workspace" in client_build.shared_build()
    assert not hasattr(adapter, "VELLUM_BUILD")


def test_checks_run_the_copies_of_the_clients_programs(tmp_path: Path) -> None:
    """A check that runs for minutes must not hold `client/target/debug`, which every client
    build writes. Ignite copies each program that a client product links, and the adapters run
    the copy of whichever product their family needs."""
    products = manifest()["product"]
    for product, command, run in (
        ("client-headless", client_build.HEADLESS_BUILD, "client.DEBUG / 'client'"),
        ("client-recorder", client_build.RECORDER_BUILD, "client.DEBUG / 'record'"),
        ("client-frames", client_build.FRAME_BUILD, "client.DEBUG / 'gate'"),
        ("client", client_build.shared_build(), "autoplay.BINARY"),
    ):
        linked = {command[i + 1] for i, word in enumerate(command) if word == "--bin"}
        copied = cast(list[str], products[product]["programs"])
        assert set(copied) == {f"client/target/debug/{name}" for name in linked}
        snapshot = tmp_path / product
        for program in copied:
            copy = adapter.exe(snapshot / program)
            copy.parent.mkdir(parents=True, exist_ok=True)
            copy.touch()
        # A new process, because the adapters find the programs when they are imported.
        found = subprocess.run(
            [
                sys.executable,
                "-c",
                "from vellum_tools.ignite import autoplay, client\n"
                f"print(client.DEBUG / 'record', {run}, sep='\\n')",
            ],
            env={**os.environ, "IGNITE_PROGRAMS": str(snapshot)},
            capture_output=True,
            encoding="utf-8",
            check=True,
        ).stdout.splitlines()
        assert [Path(line).parent for line in found] == [
            snapshot / "client/target/debug"
        ] * 2


def test_client_product_links_only_the_binaries_its_consumers_run() -> None:
    """The families that need `[product.client]` run `vellum` and use `record` to find or build a pack.
    Only the headless families run the inspector and the allocation gate."""
    from vellum_tools.ignite import autoplay

    command = client_build.shared_build()
    linked = {command[i + 1] for i, word in enumerate(command) if word == "--bin"}
    assert linked == {"record", "vellum"}
    assert autoplay.BINARY.name.removesuffix(".exe") in linked
    families = manifest()["family"]
    consumers = {
        name
        for name, family in families.items()
        if "client" in cast(list[str], family.get("needs", []))
    }
    assert consumers == {
        "client-autoplay",
        "client-completion",
        "client-autoplay-explore",
    }


def test_headless_products_only_link_the_programs_their_families_run() -> None:
    config = manifest()
    for product, programs, consumers in (
        (
            "client-recorder",
            {"record"},
            {
                "client-test",
                "client-test-sweeps",
                "client-platform-test",
                "client-recording-pack",
                "client-windows-test",
            },
        ),
        (
            "client-headless",
            {"client", "record"},
            {
                "client-validation",
                "client-interface",
                "client-interface-nightly",
                "client-interface-frame-limits",
                "client-corpus",
                "client-corpus-coverage",
            },
        ),
        (
            "client-frames",
            {"gate", "record"},
            {"client-gate", "client-frame-counts", "client-frame-trend"},
        ),
    ):
        spec = config["product"][product]
        verb = str(spec["build"]).split()[-1]
        command = client_build.HEADLESS_BUILDS[verb]
        assert {
            command[i + 1] for i, word in enumerate(command) if word == "--bin"
        } == programs
        assert {
            name
            for name, family in config["family"].items()
            if product in cast(list[str], family.get("needs", []))
        } == consumers
        # Each program links the inspector library, and each snapshot includes record.
        inputs = set(cast(list[str], config["product"]["client-headless"]["inputs"]))
        if product == "client-frames":
            assert "vellum_frames" in command
            inputs.add("crate-lib:vellum_frames")
        assert set(cast(list[str], spec["inputs"])) == inputs
        assert spec["program_scope"] == "machine"


def test_a_headless_build_supplies_the_recorder_without_a_second_cold_build() -> None:
    products = manifest()["product"]
    recorder, headless = products["client-recorder"], products["client-headless"]
    assert recorder["programs_from"] == "client-headless"
    # Reuse is sound only while the larger command builds all the smaller one does.
    smaller = client_build.RECORDER_BUILD
    assert client_build.HEADLESS_BUILD[: len(smaller)] == smaller
    programs = set(cast(list[str], headless["programs"]))
    assert set(cast(list[str], recorder["programs"])) <= programs
    assert recorder["inputs"] == headless["inputs"]


def test_client_product_uses_crate_lib_inputs_without_broad_globs() -> None:
    inputs = manifest()["product"]["client"]["inputs"]
    assert isinstance(inputs, list)
    for broad in (
        "client/**",
        "engine/crates/**",
        "engine/cards/**",
        "tools/src/vellum_tools/ignite/client_validation.py",
        "tools/src/vellum_tools/ignite/client_windows.py",
        "tools/src/vellum_tools/windows_cross.py",
    ):
        assert broad not in inputs, broad
    for required in (
        "crate-lib:vellum_app",
        "crate-lib:vellum_inspect",
        "crate-lib:vellum_record",
        "crate-lib:vellum_desktop",
        "crate-lib:vellum_pictures",
        "crate-lib:client_workspace_hack",
        "client/.cargo/config.toml",
    ):
        assert required in inputs, required


def test_client_clippy_uses_dedicated_product_and_unoptimized_profile(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    loaded = manifest()
    product = loaded["product"]["client-clippy"]
    assert product["compiles"] is True
    assert product["dir"] == "client"
    # The engine's Clippy builds here too, so each engine unit is checked once.
    assert product["outputs"] == ["engine/target/clippy"]
    assert str(product["build"]).endswith("client client-clippy build {packages}")
    product_inputs = product["inputs"]
    assert isinstance(product_inputs, list)
    assert "crate-closure" in product_inputs

    family = loaded["family"]["client-clippy"]
    assert family["always"] is True
    assert "client/**" in cast(list[str], family["always_when"])
    assert family["builds"] is True
    assert family["needs"] == ["python-env", "client-clippy"]
    assert family["list_needs"] == ["python-env"]
    family_inputs = family["inputs"]
    assert isinstance(family_inputs, list)
    assert "engine/crates/**" not in family_inputs
    assert "engine/cards/**" not in family_inputs

    assert "--all-targets" in rust.client_clippy()
    assert rust.client_clippy()[rust.client_clippy().index("--target-dir") + 1] == str(
        Path("target/clippy")
    )
    assert 'build.build-dir="target/clippy"' in rust.client_clippy()
    assert "profile.dev.debug=0" in rust.client_clippy()
    assert 'profile.dev.package."*".opt-level=0' in rust.client_clippy()

    monkeypatch.setattr(adapter, "packages", lambda: ["kit_scene", "app_client"])
    assert adapter.LISTS["client-clippy"]() == [
        Listed("client-clippy:kit_scene", ["crate:kit_scene"], "kit_scene"),
        Listed("client-clippy:app_client", ["crate:app_client"], "app_client"),
    ]

    seen: list[tuple[list[str], object]] = []

    def fake_run(
        command: list[str], **options: object
    ) -> subprocess.CompletedProcess[str]:
        seen.append((command, options.get("cwd")))
        return subprocess.CompletedProcess(command, 0)

    monkeypatch.setattr(subprocess, "run", fake_run)
    assert adapter.main(["client-clippy", "build"]) == 0
    assert seen == [(rust.client_clippy(), paths.ENGINE)]


@pytest.mark.parametrize(
    ("packages", "source", "lint", "message"),
    [
        (
            ["app_client_tests"],
            "tests/all/surveil_safe_area.rs",
            "too_many_lines",
            "this function has too many lines (115/100)",
        ),
        (
            ["kit_scene", "app_client_tests"],
            "tests/all/targets.rs",
            "large_stack_arrays",
            "allocating a local array larger than 16384 bytes",
        ),
    ],
)
def test_client_clippy_replays_warnings_in_the_built_packages(
    monkeypatch: pytest.MonkeyPatch,
    packages: list[str],
    source: str,
    lint: str,
    message: str,
) -> None:
    # A test edit selects its package. A library edit also selects its dependents.
    # Cargo succeeds in both cases and replays warnings from the cached artifacts.
    package = packages[0]
    file = f"crates/{package}/{source}"
    warning = {
        "level": "warning",
        "code": {"code": f"clippy::{lint}"},
        "message": message,
        "rendered": f"warning: {message}\n",
        "spans": [{"is_primary": True, "file_name": file, "line_start": 12}],
    }
    artifacts = [
        {
            "reason": "compiler-artifact",
            "package_id": f"path+file:///w/client/crates/{name}#0.1.0",
            "fresh": True,
        }
        for name in packages
    ]
    output: str = "\n".join(
        json.dumps(row)
        for row in [
            *artifacts,
            {
                "reason": "compiler-message",
                "package_id": artifacts[0]["package_id"],
                "message": warning,
            },
            {"reason": "build-finished", "success": True},
        ]
    )
    seen: list[list[str]] = []

    def run(command: list[str], **options: object) -> subprocess.CompletedProcess[str]:
        assert options["cwd"] == paths.ENGINE
        seen.append(command)
        return subprocess.CompletedProcess(command, 0, stdout=output)

    monkeypatch.setattr(subprocess, "run", run)
    scope = [arg for name in packages for arg in ("-p", name)]
    assert adapter.main(["client-clippy", "build", *scope]) == 0
    checks = [f"client-clippy:{name}" for name in packages]
    assert adapter.clippy_run(checks) == [
        Result(checks[0], "fail", f"warning: {message}", f"client/{file}:12"),
        *(Result(check, "pass") for check in checks[1:]),
    ]
    build, replay = seen
    assert "--workspace" not in build
    start = len(rust._CLIPPY_PREFIX)
    assert build[start : start + len(scope)] == scope
    assert "--all-targets" in build
    assert replay == [*build, "--message-format=json"]


def test_client_test_keys_hash_runtime_only_data_in_its_readers_alone() -> None:
    """A corpus edit must not rerun packages that never read the corpus.

    `data/client/corpus.txt` and `data/client/conventions/**` name the recordings the default
    pack holds, and inspector tests read both.
    Neither is a compile-time read, so observed reads do not cover them: each package that reads
    one declares it in `package_inputs`, and the family's own `inputs` leave both out.
    """
    families = manifest()["family"]
    family = families["client-test"]
    inputs = cast(list[str], family["inputs"])
    package_inputs = {
        **cast(dict[str, list[str]], family["package_inputs"]),
        **cast(
            dict[str, list[str]], families["client-platform-test"]["package_inputs"]
        ),
    }
    assert "data/client/corpus.txt" not in inputs
    assert "data/client/conventions/**" not in inputs
    for data in ("data/client/corpus.txt", "data/client/conventions/**"):
        readers = {
            package for package, extra in package_inputs.items() if data in extra
        }
        assert readers == {
            "vellum_client",
            "vellum_inspect",
            "vellum_inspect_tests",
            "vellum_pictures",
        }


@pytest.mark.parametrize("verb", ["build", "headless", "recorder", "frames"])
def test_binary_build_and_tuning_leave_the_recorder_idle(
    verb: str, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    commands: list[list[str]] = []

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        commands.append(command)
        return subprocess.CompletedProcess[str](command, 0, "", "")

    monkeypatch.setattr(subprocess, "run", run)
    assert adapter.main([verb]) == 0
    assert (
        client_validation.run(adapter.DEBUG, ["client-validation:tuning"])[0].outcome
        == "pass"
    )
    build = (
        client_build.shared_build()
        if verb == "build"
        else client_build.HEADLESS_BUILDS[verb]
    )
    assert commands == [build, [str(adapter.exe(adapter.DEBUG / "client")), "data"]]
    output = capsys.readouterr()
    assert output.out == ""
    assert "build took" in output.err and "recording pack" not in output.err


@pytest.mark.parametrize(
    ("family", "product"),
    [("client-gate", "frames"), ("client-interface", "headless")],
)
def test_listing_with_only_the_recorder_builds_the_missing_program(
    family: str, product: str, monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    monkeypatch.setattr(adapter, "DEBUG", tmp_path)
    adapter.exe(tmp_path / "record").touch()
    calls: list[str] = []

    def build(*, product: str, to_stderr: bool) -> int:
        assert to_stderr
        calls.append(product)
        return 2

    monkeypatch.setattr(adapter, "build", build)
    assert adapter.dispatch([family, "list"]) == 2
    assert calls == [product]


def test_tuning_inputs_cover_the_inspector_readers() -> None:
    tuning_source = paths.REPO / "client/crates/kit_base/src/data/tuning.rs"
    files = re.findall(r'^    \w+: \w+ = "([^"]+)";$', tuning_source.read_text(), re.M)
    assert files
    tuning = client_validation.checks()[0]
    assert all(
        any(Path("data/client", file).full_match(pattern) for pattern in tuning.inputs)
        for file in files
    )
    assert {"data/client/profiles/**", "data/client/effects/**"} <= set(tuning.inputs)


def test_card_only_additions_skip_corpus_validation_in_gate(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    """In the landing gate, card-only additions that do not touch corpus, fixtures,
    conventions, or client crates skip `client-validation:corpus`, while candidate
    and tip verification (with `IGNITE_GATE_PATHS` unset) keep every check. A card
    can bring a new mechanic, so card edits select `client-validation:mechanics`."""
    data = tmp_path / "data/client"
    conventions = data / "conventions"
    conventions.mkdir(parents=True)
    (data / "corpus.txt").write_text("damping-sphere/cast\n", encoding="utf-8")
    (conventions / "settled.json").write_text(
        json.dumps({"entries": {"Rule": {"recording": "conv-card/shown"}}}),
        encoding="utf-8",
    )
    card_dir = tmp_path / "engine/cards/cards_2025/tdm"
    card_dir.mkdir(parents=True)
    (card_dir / "new_card.rs").write_text("//! New Card\n", encoding="utf-8")
    (card_dir / "dandan.rs").write_text("//! Dandân\n", encoding="utf-8")

    monkeypatch.setattr(client_validation.repo_paths, "REPO", tmp_path)
    monkeypatch.setattr(client_validation.paths, "DATA", data)
    monkeypatch.delenv("IGNITE_GATE_PATHS", raising=False)

    # Candidate and tip verification list both checks with full inputs.
    full = [c.check for c in client_validation.checks()]
    assert full == [
        "client-validation:tuning",
        "client-validation:corpus",
        "client-validation:mechanics",
    ]

    def gate_names(edited: list[str]) -> list[str]:
        monkeypatch.setenv("IGNITE_GATE_PATHS", json.dumps(edited))
        return [
            c.check
            for c in client_validation.checks()
            if c.check != "client-validation:mechanics"
        ]

    def selects_mechanics(path: str) -> bool:
        monkeypatch.setenv("IGNITE_GATE_PATHS", json.dumps([path]))
        return "client-validation:mechanics" in [
            c.check for c in client_validation.checks()
        ]

    assert selects_mechanics("engine/cards/cards_2025/tdm/new_card.rs")
    assert selects_mechanics("data/client/mechanics/crew.json")
    assert not selects_mechanics("data/client/card.json")

    assert gate_names([]) == []
    assert gate_names(["data/card-store.tsv"]) == []
    assert (
        gate_names(["data/card-store.tsv", "engine/cards/cards_2025/tdm/new_card.rs"])
        == []
    )
    assert gate_names(["data/client/card.json"]) == ["client-validation:tuning"]
    assert gate_names(
        ["data/card-store.tsv", "engine/cards/cards_2018/dom/damping_sphere.rs"]
    ) == ["client-validation:corpus"]
    assert gate_names(
        ["data/card-store.tsv", "engine/cards/cards_2025/tdm/conv_card.rs"]
    ) == ["client-validation:corpus"]
    assert gate_names(
        ["data/card-store.tsv", "engine/cards/cards_2025/tdm/dandan.rs"]
    ) == ["client-validation:corpus"]
    assert gate_names(["data/client/mechanics/crew.json"]) == []
    assert gate_names(["data/client/corpus.txt"]) == ["client-validation:corpus"]
    assert gate_names(["data/client/fixtures.json"]) == ["client-validation:corpus"]
    assert gate_names(["data/client/conventions/settled.json"]) == [
        "client-validation:corpus"
    ]
    assert gate_names(["client/crates/vellum_record/src/recorder.rs"]) == [
        "client-validation:corpus"
    ]
    assert gate_names(["engine/crates/vellum_rules/src/lib.rs"]) == [
        "client-validation:corpus"
    ]
    assert gate_names(["client/crates/kit_base/src/data/tuning.rs"]) == [
        "client-validation:tuning",
        "client-validation:corpus",
    ]
    monkeypatch.setenv("IGNITE_GATE_PATHS", "{}")
    with pytest.raises(ValueError, match="JSON array of strings"):
        client_validation.checks()


def test_validation_and_landing_replay_reuse_unchanged_results(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    """Model Ignite's input hash with the inputs from both listings and the shared build."""
    client_packages()
    config = manifest()
    family = config["family"]["client-validation"]
    product = config["product"]["client-headless"]
    patterns: list[str] = cast(list[str], family["digest_inputs"])
    inherited: list[str] = cast(list[str], product["inputs"])
    corpus_file: str = "data/client/corpus.txt"
    fixture_file: str = "data/client/fixtures.json"
    tuning_file: str = "data/client/card.json"
    shared_file: str = "Cargo.lock"
    corpus_sources = [
        "data/client/conventions/layout.json",
        fixture_file,
        "engine/cards/one/set/card.rs",
        "engine/crates/vellum_rules/src/lib.rs",
    ]
    tuning_sources = [
        tuning_file,
        "data/client/profiles/desktop.json",
        "data/client/effects/palette.json",
    ]
    tree: dict[str, str] = {}
    for path in [*corpus_sources, *tuning_sources, shared_file]:
        tree[path] = "good"
    corpus: Path = tmp_path / "corpus.txt"
    corpus.write_text("fixture\n")
    monkeypatch.setattr(client_validation.paths, "DATA", tmp_path)
    monkeypatch.setattr(client_validation, "unmade_fixtures", lambda *_: [])
    # The mechanic records have their own tests (`test_client_mechanics.py`).
    monkeypatch.setattr(client_validation.mechanics, "problems", lambda *_: [])
    monkeypatch.setattr(client_validation.calendar, "all_mechanics", frozenset)
    commands: list[str] = []

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        commands.append(command[1])
        if command[1:] == [pack.MANIFEST, "--verify", "--stop-on-missing"]:
            names = "" if tree[fixture_file] == "removed" else "fixture\t0\t2\n"
            return subprocess.CompletedProcess[str](command, 0, names)
        assert command[1:] == ["data"]
        bad = tree[tuning_file] == "bad"
        error = "card.json: width must be positive" if bad else ""
        return subprocess.CompletedProcess[str](command, int(bad), "", error)

    monkeypatch.setattr(subprocess, "run", run)
    cache: dict[tuple[object, ...], Result] = {}

    def landing_pass() -> tuple[dict[str, str], list[str]]:
        before = len(commands)
        outcomes: dict[str, str] = {}
        files = {**tree, corpus_file: corpus.read_text()}
        for check in client_validation.checks():
            read = tuple(
                (path, contents)
                for path, contents in files.items()
                if read_by(path, check.inputs)
                or (
                    (read_by(path, inherited) or path == shared_file)
                    and not (check.digest and read_by(path, patterns))
                )
            )
            key = (check.check, check.digest, read)
            if key not in cache:
                cache[key] = client_validation.run(adapter.DEBUG, [check.check])[0]
            outcomes[check.check.split(":")[1]] = cache[key].outcome
        return outcomes, commands[before:]

    passed = {"tuning": "pass", "corpus": "pass", "mechanics": "pass"}
    assert landing_pass() == (passed, ["data", pack.MANIFEST])
    tree[tuning_file] = "edited"
    assert landing_pass() == (passed, ["data"])
    assert commands.count(pack.MANIFEST) == 1
    assert landing_pass() == (passed, [])
    for path in tuning_sources:
        tree[path] = "changed again"
        assert landing_pass() == (passed, ["data"]), path
    for path in corpus_sources:
        tree[path] = "edited"
        assert landing_pass() == (passed, [pack.MANIFEST]), path
    tree[shared_file] = "edited"
    assert landing_pass() == (passed, ["data", pack.MANIFEST])

    corpus.write_text("missing\n")
    assert landing_pass() == (
        {"tuning": "pass", "corpus": "fail", "mechanics": "pass"},
        [pack.MANIFEST],
    )
    corpus.write_text("fixture\n")
    tree[fixture_file] = "removed"
    assert landing_pass() == (
        {"tuning": "pass", "corpus": "fail", "mechanics": "pass"},
        [pack.MANIFEST],
    )
    tree[fixture_file] = "edited"
    tree[tuning_file] = "bad"
    assert landing_pass() == (
        {"tuning": "fail", "corpus": "pass", "mechanics": "pass"},
        ["data"],
    )


def test_a_landing_retry_reads_unchanged_card_references_once(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    """A second landing pass after `staging` moved an engine crate reruns the corpus check
    against the new manifest, while the card and fixture references still match their inputs.
    """
    source: str = "client-source:corpus-references"
    corpus: str = "client-validation:corpus"
    card: str = "engine/cards/one/set/card.rs"
    crate: str = "engine/crates/vellum_rules/src/lib.rs"
    inputs: dict[str, list[str]] = {
        source: adapter.SOURCE_INPUTS["corpus-references"],
        corpus: client_validation.CORPUS_INPUTS,
    }
    tree: dict[str, str] = {card: "good", crate: "good"}
    scans: list[str] = []

    def references(_repo: Path) -> list[str]:
        scans.append(tree[card])
        return ["unknown card"] if tree[card] == "gone" else []

    (tmp_path / "corpus.txt").write_text("card/cast\n")
    monkeypatch.setattr(client_validation.paths, "DATA", tmp_path)
    monkeypatch.setattr(recording_references, "static_problems", references)
    monkeypatch.setattr(
        client_validation,
        "recording_manifest",
        lambda _, **_options: set() if tree[crate] == "broken" else {("card/cast", 0)},
    )
    cache: dict[tuple[object, ...], str] = {}

    def landing_pass() -> dict[str, str]:
        outcomes: dict[str, str] = {}
        for check, patterns in inputs.items():
            read = tuple(text for path, text in tree.items() if read_by(path, patterns))
            if (check, *read) not in cache:
                run = (
                    adapter.source_run
                    if check == source
                    else lambda names: client_validation.run(adapter.DEBUG, names)
                )
                cache[check, *read] = run([check])[0].outcome
            outcomes[check] = cache[check, *read]
        return outcomes

    assert landing_pass() == {source: "pass", corpus: "pass"}
    tree[crate] = "moved"
    assert landing_pass() == {source: "pass", corpus: "pass"}
    assert scans == ["good"]
    tree[crate] = "broken"
    assert landing_pass() == {source: "pass", corpus: "fail"}
    tree[card] = "gone"
    assert landing_pass()[source] == "fail"


def test_corpus_names_use_one_verified_manifest_and_zero_full_packs(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    data = tmp_path / "data/client"
    data.mkdir(parents=True)
    cards = tmp_path / "engine/cards/one/set"
    cards.mkdir(parents=True)
    card: Path = cards / "card.rs"
    card.write_text("//! Card {1}\n")
    fixtures: Path = data / "fixtures.json"
    fixtures.write_text('{"fixtures":[{"name":"fixture"}]}')
    corpus = data / "corpus.txt"
    corpus.write_text("fixture\ncard/cast\ncard/generated-1-old\n")
    monkeypatch.setattr(client_validation.paths, "DATA", data)
    monkeypatch.setattr(client_validation, "unmade_fixtures", lambda *_: [])
    commands: list[list[str]] = []

    def run(command: list[str], **_options: object) -> subprocess.CompletedProcess[str]:
        commands.append(command)
        names = [row["name"] for row in json.loads(fixtures.read_text())["fixtures"]]
        if card.exists():
            names.extend([moment, "card/generated-2-current"])
        return subprocess.CompletedProcess[str](
            command, 0, "".join(f"{name}\t0\t2\n" for name in names)
        )

    monkeypatch.setattr(subprocess, "run", run)
    checks = ["client-validation:corpus"]
    moment: str = "card/cast"
    assert recording_references.static_problems(tmp_path) == []
    assert client_validation.run(adapter.DEBUG, checks)[0].outcome == "pass"
    moment = "card/renamed"
    assert client_validation.run(adapter.DEBUG, checks)[0].message == (
        pack.stale_corpus_error(2, "card/cast")
    )

    corpus.write_text("fixture\ncard/renamed\n")
    fixtures.write_text('{"fixtures":[]}')
    card.unlink()
    assert recording_references.static_problems(tmp_path) == [
        pack.corpus_error(1, "fixture"),
        pack.corpus_error(2, "card/renamed"),
    ]
    assert client_validation.run(adapter.DEBUG, checks)[0].message.splitlines() == [
        pack.stale_corpus_error(1, "fixture"),
        pack.stale_corpus_error(2, "card/renamed"),
    ]
    record = str(adapter.exe(adapter.DEBUG / "record"))
    assert commands == [[record, pack.MANIFEST, "--verify", "--stop-on-missing"]] * 3


def test_the_daily_pack_check_requires_a_generated_pack(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    family = manifest()["family"]["client-recording-pack"]
    assert (family["stage"], family["native_tier"], family["schedule_hours"]) == (
        "nightly",
        "scheduled",
        24,
    )
    expected: set[tuple[str, int]] = {("cast", 0)}
    monkeypatch.setattr(client_validation, "recording_manifest", lambda _: expected)
    monkeypatch.setattr(client_validation, "recordings", lambda _: Path("full.pack"))

    def inspect(path: Path, entries: set[tuple[str, int]]) -> list[str]:
        assert path == Path("full.pack") and entries == expected
        return ["Failed recording: 'cast', seat 0"]

    monkeypatch.setattr(pack, "check_recordings", inspect)
    results = tmp_path / "results.jsonl"
    monkeypatch.setenv(RESULTS_ENV, str(results))
    check = "client-recording-pack:corpus"
    assert client_validation.main(["run", check]) == 1
    assert json.loads(results.read_text(encoding="utf-8")) == {
        "check": check,
        "outcome": "fail",
        "message": "Failed recording: 'cast', seat 0",
    }


@pytest.mark.parametrize("verb", ["list", "next"])
def test_frame_trend_discovery_needs_no_recorder(
    verb: str, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    from vellum_tools.ignite import client_frame_trend

    def unexpected(binary: Path) -> Path:
        pytest.fail(f"Unexpected recorder call to {binary}")

    row = {"check": "client-frame-trend:abc", "digest": "abc"}
    monkeypatch.setattr(client_frame_trend, "next_checks", lambda: [row])
    monkeypatch.setattr(pack, "record", unexpected)
    assert adapter.main(["client-frame-trend", verb]) == 0
    assert json.loads(capsys.readouterr().out) == row


def test_interface_listing_and_corpus_validation_request_different_manifest_work(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    commands: list[list[str]] = []

    def run(command: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        commands.append(command)
        return subprocess.CompletedProcess[str](command, 0, "fixture\t0\t2\n")

    monkeypatch.setattr(subprocess, "run", run)
    assert (
        pack.interface_manifest(adapter.exe(tmp_path / "record")) == "fixture\t0\t2\n"
    )
    assert client_build.recording_manifest(tmp_path, stop_on_missing=True) == {
        ("fixture", 0)
    }
    assert [command[1:] for command in commands] == [
        ["--manifest", "--interface"],
        ["--manifest", "--verify", "--stop-on-missing"],
    ]


def test_interface_listing_reuses_pack_cards_and_the_card_inventory(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    profiles: Path = tmp_path / "data" / "client" / "profiles"
    profiles.mkdir(parents=True)
    for profile in PROFILE_FILES:
        name = f"{profile}.json"
        (profiles / name).write_bytes(
            (paths.REPO / "data/client/profiles" / name).read_bytes()
        )
    cards = tmp_path / "engine" / "cards"
    island = cards / "cards_a" / "lea" / "island.rs"
    split = cards / "cards_a" / "apc" / "fire_ice.rs"
    for path in (island, split):
        path.parent.mkdir(parents=True)
        path.touch()
    island_input = island.relative_to(tmp_path).as_posix()
    split_input = split.relative_to(tmp_path).as_posix()
    store_file: Path = tmp_path / "store.tsv"

    def write_store(island_set: str) -> None:
        card_store.write(
            store_file,
            [
                card_store.line("card", "Fire // Ice", {"first_set": "apc"}),
                card_store.line("card", "Island", {"first_set": island_set}),
            ],
        )

    write_store("lea")
    selected = tmp_path / "recordings-first.bin"
    selected.write_bytes(
        encode([("card/moment", seat, '["Island", "Ice"]') for seat in (0, 1)])
    )
    cache = tmp_path / "cache"
    names: list[str] = [
        "card/moment/you/393x759",
        "card/moment/opponent/393x759/doubled",
    ]
    lookups: list[Path] = []
    decoded: list[tuple[str, int]] = []
    record_of: Callable[
        [Path, card_store.Store, dict[str, tuple[str, ...]]],
        tuple[str, card_store.Json] | None,
    ] = card_files.record_of
    messages: Callable[[pack.Entry], str] = pack.Entry.messages

    def lookup(
        path: Path, store: card_store.Store, modules: dict[str, tuple[str, ...]]
    ) -> tuple[str, card_store.Json] | None:
        lookups.append(path)
        return record_of(path, store, modules)

    def decode(entry: pack.Entry) -> str:
        decoded.append((entry.name, entry.seat))
        return messages(entry)

    monkeypatch.setattr(paths, "REPO", tmp_path)
    monkeypatch.setattr(paths, "cache_root", lambda: cache)
    monkeypatch.setattr(card_store, "STORE", store_file)
    monkeypatch.setattr(card_files, "record_of", lookup)
    monkeypatch.setattr(pack.Entry, "messages", decode)
    monkeypatch.setattr(adapter, "CARDS", cards)
    monkeypatch.setattr(adapter, "pack_path", lambda *_groups: selected)
    monkeypatch.setattr(adapter, "test_names", lambda *_groups: names)
    monkeypatch.setattr(adapter, "fixture_deck_cards", lambda _names: {})
    faults: dict[str, object] = {}
    monkeypatch.setattr(adapter, "load_test_faults", lambda: faults)

    def expected(inputs: list[str]) -> list[Listed]:
        profiles_for_checks = ProfileDigests(profiles)
        return [
            interface_matrix.Replay(
                f"client-interface:{name}",
                inputs,
                digest=profiles_for_checks.digest(
                    "393x759", faults.get(f"client:{name}")
                ),
            )
            for name in names
        ]

    assert adapter.interface_list(groups=("card",)) == expected(
        [split_input, island_input]
    )
    assert len(lookups) == 2
    assert decoded == [("card/moment", 0)]
    assert adapter.interface_list(groups=("card",)) == expected(
        [split_input, island_input]
    )
    assert adapter.card_names() == {
        "Fire // Ice": split_input,
        "Fire": split_input,
        "Ice": split_input,
        "Island": island_input,
    }
    assert len(lookups) == 2
    assert decoded == [("card/moment", 0)]

    write_store("bro")
    selected = tmp_path / "recordings-changed.bin"
    selected.write_bytes(encode([("card/moment", 1, '["Island", "Fire"]')]))
    faults[f"client:{names[1]}"] = {"overlap": ["different allowance"]}
    assert adapter.interface_list(groups=("card",)) == expected([split_input])
    assert len(lookups) == 4
    assert decoded == [("card/moment", 0), ("card/moment", 1)]


def test_full_interface_batch_keeps_every_window_and_variant(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    names: list[str] = [
        f"card-{n}/moment/you/{window}{suffix}"
        for n in range(interface_matrix.MOST_RECORDINGS + 1)
        for window in ("375x647", "1440x900")
        for suffix in ("", "/doubled", "/japanese", "/@150")
    ]
    checks = [f"client-interface:{name}" for name in names]

    def replay(arguments: list[str], input: str) -> dict[str, object]:
        assert arguments == ["--tests-file", "-"]
        assert os.environ[pack.PACK_ENV] == "full-pack"
        assert input.splitlines() == names
        return {"results": [{"test": name, "outcome": "pass"} for name in names]}

    monkeypatch.delenv(RESULTS_ENV, raising=False)
    monkeypatch.setattr(pack, "record", lambda binary: Path("full-pack"))
    monkeypatch.setattr(adapter, "replay_output", replay)
    assert adapter.main(["client-interface", "run", "--stage", "legacy", *checks]) == 0
    output = capsys.readouterr().out.splitlines()
    assert [json.loads(line)["check"] for line in output] == checks


def test_a_pack_failure_stops_replay_before_check_results(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    def fail(binary: Path, *_: str) -> Path:
        raise subprocess.CalledProcessError(1, [str(binary)])

    monkeypatch.setattr(pack, "record", fail)
    assert adapter.main(["client-interface", "run", "client-interface:example"]) != 0
    output = capsys.readouterr()
    assert not output.out
    assert "recording pack took" in output.err and "Cannot prepare" in output.err


@pytest.mark.parametrize(
    ("packages", "evicted_before_pin"),
    [
        (["--workspace"], False),
        (["-p", "kit_ui"], False),
        (["-p", "kit_ui", "-p", "vellum_inspect_tests"], False),
        (["-p", "vellum_pictures"], True),
    ],
)
def test_only_rust_packages_reading_the_pack_keep_one_for_the_run(
    packages: list[str],
    evicted_before_pin: bool,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    readers = {
        name
        for family in ("client-test", "client-platform-test")
        for name, inputs in cast(
            dict[str, list[str]], manifest()["family"][family]["package_inputs"]
        ).items()
        if "crate:vellum_record" in inputs
    }
    assert readers == client_build.PACK_READERS
    command = [
        "cargo",
        "nextest",
        "run",
        *packages,
        "--tests",
        "-E",
        "test(=some_test)",
    ]
    recorder: list[str] = [str(adapter.exe(adapter.DEBUG / "record"))]
    source: Path = tmp_path / "recordings.bin"
    seen: list[list[str]] = []
    pinned: Path | None = None

    def run(
        args: list[str], *, env: dict[str, str] | None = None, **_options: object
    ) -> subprocess.CompletedProcess[str]:
        nonlocal pinned
        seen.append(args)
        if args == recorder:
            if not evicted_before_pin or seen.count(recorder) > 1:
                source.write_bytes(b"recordings")
            return subprocess.CompletedProcess[str](args, 0, str(source), "")
        if packages == ["-p", "kit_ui"]:
            assert env is None
        else:
            assert env is not None
            pinned = Path(env[pack.PACK_ENV])
            assert pinned != source
            source.unlink()
            assert pinned.read_bytes() == b"recordings"
        return subprocess.CompletedProcess[str](args, 0, "", "")

    def record(binary: Path, *selection: str) -> Path:
        return Path(run([str(binary), *selection]).stdout)

    monkeypatch.setattr(subprocess, "run", run)
    monkeypatch.setattr(pack, "record", record)
    assert adapter.main(["tests", *command]) == 0
    if packages == ["-p", "kit_ui"]:
        assert seen == [command]
    else:
        assert seen == [recorder] * (2 if evicted_before_pin else 1) + [command]
        assert pinned is not None and not pinned.exists()


@pytest.mark.skipif(WINDOWS, reason="the stub client is a shebang script")
def test_replay_output_forwards_progress_while_running(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capfd: pytest.CaptureFixture[str]
) -> None:
    """Progress lines on stderr reach ours before `client test` exits, and stdout is still parsed."""
    import threading
    import time

    go = tmp_path / "go"
    stub = tmp_path / "client"
    stub.write_text(
        f"#!{sys.executable}\n"
        "import pathlib, sys, time\n"
        "print('replayed 1/2 a 0.1 s', file=sys.stderr, flush=True)\n"
        f"for _ in range(200):\n"
        f"    if pathlib.Path({str(go)!r}).exists():\n"
        "        break\n"
        "    time.sleep(0.05)\n"
        "print('replayed 2/2 b 0.1 s', file=sys.stderr, flush=True)\n"
        "print('{\"tests\": 2}')\n"
    )
    stub.chmod(0o755)
    monkeypatch.setattr(adapter, "DEBUG", tmp_path)
    found: list[dict[str, object] | None] = []
    worker = threading.Thread(target=lambda: found.append(adapter.replay_output([])))
    worker.start()
    seen = ""
    # The stub gives up by itself after 10 s, counted from its start. macOS can take longer than that
    # to start a file it has not seen before.
    while "replayed 1/2" not in seen and worker.is_alive():
        seen += capfd.readouterr().err
        time.sleep(0.05)
    still_running = worker.is_alive()
    go.write_text("")
    worker.join(timeout=10)
    assert "replayed 1/2" in seen
    assert still_running
    assert found == [{"tests": 2}]


def test_frame_counts_are_keyed_by_what_a_count_reads() -> None:
    """A retry after an unrelated landing keeps the frame counts' key, so no board is counted
    again. A change to anything a count reads gives a new key, so the next run measures.
    """
    config = manifest()
    family: list[str] = cast(
        list[str], config["family"]["client-frame-counts"]["inputs"]
    )
    product: list[str] = cast(list[str], config["product"]["client-frames"]["inputs"])

    def keyed(path: str) -> bool:
        return any(Path(path).full_match(pattern) for pattern in [*family, *product])

    for unrelated in (
        "tools/src/vellum_tools/client/app.py",
        "tools/src/vellum_tools/client/cli.py",
        "tools/src/vellum_tools/client/phone.py",
        "tools/src/vellum_tools/client/swap_run.py",
        "tools/src/vellum_tools/client/startup.py",
        "tools/tests/test_client_counts.py",
        "docs/ignite.md",
    ):
        assert (paths.REPO / unrelated).is_file()
        assert not keyed(unrelated), unrelated
    for read in (
        "tools/src/vellum_tools/client/counts.py",
        "tools/src/vellum_tools/client/gate.py",
        "tools/src/vellum_tools/client/source.py",
        "tools/src/vellum_tools/client/vm.py",
        "tools/src/vellum_tools/deps.py",
        "data/client/fixtures.json",
        "data/client/frame-calibration.json",
        "data/design-tokens.json",
    ):
        assert (paths.REPO / read).is_file()
        assert keyed(read), read
