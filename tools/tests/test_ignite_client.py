"""The client's families for Ignite: what each check reads, how each tool's output becomes one
result per check, and that the adapter imports none of the orchestration the switch deletes.
Running the programs is left to the families' own runs, which need the `client` build.
"""

from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import calibration, paths
from vellum_tools.system import WINDOWS
from vellum_tools.client import frame_profiles, gate, pack
from vellum_tools.ignite import Listed, RESULTS_ENV, Result
from vellum_tools.ignite import client as adapter
from vellum_tools.ignite import rust
from vellum_tools.ignite import client_build, client_validation, client_windows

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
    monkeypatch.setattr(pack, "record", lambda _: tmp_path / "recordings")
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


def test_the_validations_use_the_shared_build_and_source_checks_run_anywhere() -> None:
    loaded = manifest()
    families = loaded["family"]
    assert families["client-source"]["platforms"] == "any"
    assert families["client-source"]["needs"] == ["python-env"]
    source_checks = {entry.check for entry in adapter.LISTS["client-source"]()}
    assert "client-source:data-names" in source_checks
    assert source_checks.isdisjoint({"client-source:b3d-data", "client-source:corpus"})
    assert "client-headless" in cast(list[str], families["client-validation"]["needs"])
    assert {
        "client-validation:tuning",
        "client-validation:corpus",
    } <= {entry.check for entry in adapter.LISTS["client-validation"]()}
    assert "{packages}" in str(loaded["product"]["client-tests"]["build"])
    assert "client-tests" in cast(list[str], families["client-test"]["list_needs"])
    assert "client-headless" in cast(list[str], families["client-test"]["needs"])
    assert "{packages}" in str(families["client-test"]["list"])
    assert "{packages}" in str(families["client-test"]["run"])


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
        assert options["cwd"] == adapter.WORKSPACE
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
        "client-tests",
        "client-windows-build",
    ):
        assert audio.issubset(cast(list[str], products[name]["inputs"])), name
    suites = {check.check: check.inputs for check in client_windows.test_checks()}
    for crate in ("vellum_client", "vellum_host"):
        assert audio.issubset(suites[f"{client_windows.TEST_FAMILY}:{crate}"]), crate


def test_cygnus_counts_client_frames_natively_with_its_own_profile() -> None:
    family = cast(dict[str, list[str]], manifest()["family"]["client-frame-counts"])
    assert "linux" in family["platforms"] and "linux" in family["defer_platforms"]
    machines = cast(
        dict[str, dict[str, list[str]]],
        tomllib.loads((paths.REPO / "ignite.toml").read_text())["machine"],
    )
    assert "client-frame-counts" in machines["cygnus"]["families"]
    assert "client-frame-counts" in machines["cygnus"]["tip_families"]
    profiles = cast(
        dict[str, dict[str, dict[str, dict[str, str]]]],
        json.loads((paths.REPO / "data/client/frame-calibration.json").read_text())[
            "instructions"
        ],
    )
    own = profiles["m-7502c9a2"]
    assert own["runtime"]["backend"] == "native"
    assert "sharers" not in profiles["m-1d943bdd"]


def test_shared_build_enables_dev_only_workspace_features() -> None:
    """`[product.client]` builds every library in one workspace invocation with the features
    that `[dev-dependencies]` activate in `[product.client-tests]`, so both products share
    identical library units in `client/target/debug`.
    """
    idx = adapter.SHARED_BUILD.index("--features")
    features = set(adapter.SHARED_BUILD[idx + 1].split(","))
    assert features == {"game_play/driver", "vellum_host/drive", "tools"}
    assert "--lib" in adapter.SHARED_BUILD
    assert "--workspace" in adapter.SHARED_BUILD
    assert not hasattr(adapter, "VELLUM_BUILD")


def test_client_product_links_only_the_binaries_its_consumers_run() -> None:
    """The families that need `[product.client]` run `vellum` and use `record` to find or build a pack.
    The inspector's `client` and `gate` come from `[product.client-headless]`."""
    from vellum_tools.ignite import autoplay

    command = adapter.SHARED_BUILD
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
    headless = client_build.HEADLESS_BUILD
    assert {headless[i + 1] for i, word in enumerate(headless) if word == "--bin"} >= {
        "client",
        "gate",
        "record",
    }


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
        "crate-lib:vellum_client",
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
    assert product["outputs"] == ["client/target/clippy"]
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

    assert "--all-targets" in adapter.CLIPPY
    assert adapter.CLIPPY[adapter.CLIPPY.index("--target-dir") + 1] == str(
        Path("target/clippy")
    )
    assert 'build.build-dir="target/clippy"' in adapter.CLIPPY
    assert "profile.dev.debug=0" in adapter.CLIPPY
    assert 'profile.dev.package."*".opt-level=0' in adapter.CLIPPY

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
    assert seen == [(adapter.CLIPPY, adapter.WORKSPACE)]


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
        assert options["cwd"] == adapter.WORKSPACE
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

    `data/client/corpus.txt` names the default recordings pack and the recordings the inspector
    tests, and `data/client/conventions/**` is read at run time by one inspector test file.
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
    readers = {
        package
        for package, extra in package_inputs.items()
        if "data/client/corpus.txt" in extra
    }
    assert readers == {
        "vellum_client",
        "vellum_inspect",
        "vellum_inspect_tests",
        "vellum_pictures",
    }
    for package, extra in package_inputs.items():
        assert ("data/client/conventions/**" in extra) == (
            package == "vellum_inspect_tests"
        )


@pytest.mark.parametrize("verb", ["build", "headless"])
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
    build = adapter.SHARED_BUILD if verb == "build" else client_build.HEADLESS_BUILD
    assert commands == [build, [str(adapter.exe(adapter.DEBUG / "client")), "data"]]
    output = capsys.readouterr()
    assert output.out == ""
    assert "build took" in output.err and "recording pack" not in output.err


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


def test_a_pack_failure_stops_replay_before_check_results(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    def fail(binary: Path) -> Path:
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
    command = ["cargo", "nextest", "run", *packages, "-E", "test(=some_test)"]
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

    monkeypatch.setattr(subprocess, "run", run)
    monkeypatch.setattr(pack.cache_prune, "prune_hourly", lambda: None)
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
    deadline = time.monotonic() + 10
    while "replayed 1/2" not in seen and time.monotonic() < deadline:
        seen += capfd.readouterr().err
        time.sleep(0.05)
    still_running = worker.is_alive()
    go.write_text("")
    worker.join(timeout=10)
    assert "replayed 1/2" in seen
    assert still_running
    assert found == [{"tests": 2}]


@pytest.mark.parametrize("warm", [False, True])
def test_source_gate_catches_a_new_spell_chosen_for_another_cards_recording(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, warm: bool
) -> None:
    monkeypatch.setattr(adapter.paths, "REPO", tmp_path)
    history = tmp_path / "history.json"
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(history))
    corpus = tmp_path / "data/client/corpus.txt"
    corpus.parent.mkdir(parents=True)
    stale = "undercity-sewers/generated-9-spend-black-mana-on-deaths-shadow-on-the-battlefield"
    current: str = stale.replace("deaths-shadow", "cabal-trainee")
    other: str = "island/generated-1-play-from-hand"
    corpus.write_text(f"opening-hand\n{other}\n{stale}\n")
    cards = tmp_path / "engine/cards/one/set"
    cards.mkdir(parents=True)
    (cards / "island.rs").write_text("//! Island {0}\n")
    (cards / "undercity_sewers.rs").write_text("//! Undercity Sewers {0}\n")
    trainee = "engine/cards/cards_2002/jud/cabal_trainee.rs"
    (tmp_path / trainee).parent.mkdir(parents=True)
    (tmp_path / trainee).write_text("//! Cabal Trainee {B}\n")
    batches: list[list[str]] = []

    def generate(args: list[str], **kwargs: object) -> subprocess.CompletedProcess[str]:
        if args[0] == "cargo":
            assert args[-2:] == ["--bin", "vellum_cli"]
            return subprocess.CompletedProcess[str](args, 0, "", "")
        assert args[1] == "corpus-names"
        batches.append(Path(args[2]).read_text().splitlines())
        return subprocess.CompletedProcess[str](args, 0, f"{other}\n{current}\n", "")

    monkeypatch.setattr(subprocess, "run", generate)
    if warm:
        library = "engine/crates/vellum_cards/src/library/island.rs"
        (tmp_path / library).parent.mkdir(parents=True)
        (tmp_path / library).write_text("const ISLAND: &str = names::ISLAND;")
        history.write_text(json.dumps({"changed_paths": [library]}))
        previous = client_validation.corpus_gate()[0]
        assert adapter.source_run([previous.check])[0].outcome == "pass"
        assert batches.pop() == [other]

    history.write_text(json.dumps({"changed_paths": [trainee]}))
    check = client_validation.corpus_gate()[0]
    assert "engine/cards/*/*/*.rs" in check.inputs
    if warm:
        assert check.digest != previous.digest
    failed = adapter.source_run([check.check])[0]
    assert failed.outcome == "fail"
    assert failed.message == f"data/client/corpus.txt:3: no recording named '{stale}'"
    assert batches == [[other, stale]]
    corpus.write_text(f"opening-hand\n{other}\n{current}\n")
    assert adapter.source_run([check.check])[0].outcome == "pass"
    assert batches == [[other, stale], [other, current]]
    history.write_text(json.dumps({"changed_paths": ["tools/AGENTS.md"]}))
    assert client_validation.corpus_gate() == []
