"""Every Ignite check family's commands run as Ignite runs them.

Ignite splits a family's `list` and `run` commands on whitespace and runs them without a shell
(`words` in ignite/crates/ignite_daemon/src/checks/adapters.rs), so quotes reach the program as
characters. For a `nextest` family it appends `-E <filterset>` naming the tests to run, and reads
each test's outcome from the libtest JSON in the command's output; `{checks}` is replaced only in
a `jsonl` family's `run`. The first landing gate after the switch to Ignite failed on both: the
`client-test` family's run passed nextest the literal filterset `{checks}`, and the `rust` family's
list passed `'not` and `binary(allocations)'` as two arguments. A `nextest` family's commands run
in the directory of the first product it needs (`nextest_dir` in
ignite/crates/ignite_daemon/src/checks/execute.rs), so the `rust` family, run in rust/, named
rust/engine/Cargo.toml as its manifest.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any
from unittest.mock import patch

from vellum_tools import paths
from vellum_tools.ignite import gate_targets

REPO: Path = Path(__file__).resolve().parents[2]
COMMANDS: tuple[str, ...] = ("list", "run", "next")


def tables(kind: str) -> dict[str, dict[str, Any]]:
    found: dict[str, dict[str, Any]] = {}
    for manifest in sorted((REPO / "ignite" / "checks").glob("*.toml")):
        found.update(tomllib.loads(manifest.read_text()).get(kind, {}))
    return found


def families() -> dict[str, dict[str, Any]]:
    return tables("family")


def test_no_command_quotes_an_argument() -> None:
    quoted = {
        f"{name}.{key}": word
        for name, family in families().items()
        for key in COMMANDS
        for word in str(family.get(key) or "").split()
        if "'" in word or '"' in word
    }
    assert quoted == {}


def test_nextest_reads_dep_info_from_the_shared_build_directory() -> None:
    # Ignite looks under the first output of the first product for Cargo's dep-info
    # and build-script output. Cargo writes both under its configured build directory.
    products = tables("product")
    checks = families()
    for name in ("rust", "iroh", "client-test", "client-platform-test"):
        product = products[checks[name]["needs"][0]]
        # test_cli_build checks Cargo's build_directory on both sides of the workspace.
        assert REPO / product["dir"] in (paths.ENGINE, paths.CLIENT), name
        assert REPO / product["outputs"][0] == paths.BUILD_DIR, name


def test_nextest_runs_name_no_tests_and_print_libtest_json() -> None:
    nextest = {n: f for n, f in families().items() if f.get("adapter") == "nextest"}
    assert nextest, "no nextest family found"
    for name, family in nextest.items():
        run = str(family.get("run") or "").split()
        if not run:
            continue  # Ignite's default run command
        assert "{checks}" not in run, name
        assert "-E" not in run, name
        assert "libtest-json-plus" in run, name
        assert run[run.index("libtest-json-plus") - 1] == "--message-format", name


def manifest_exists(directory: Path, words: list[str], root: Path) -> bool:
    if "--manifest-path" in words:
        manifest = words[words.index("--manifest-path") + 1]
        return (directory / manifest).is_file()
    # Cargo searches the working directory and its parents for a manifest.
    return any(
        (parent / "Cargo.toml").is_file()
        for parent in (directory, *directory.parents)
        if parent == root or root in parent.parents
    )


def test_manifest_discovery(tmp_path: Path) -> None:
    directory = tmp_path / "client"
    directory.mkdir()
    assert not manifest_exists(directory, [], tmp_path)
    (tmp_path / "Cargo.toml").touch()
    assert manifest_exists(directory, [], tmp_path)
    assert not manifest_exists(directory, ["--manifest-path", "Cargo.toml"], tmp_path)
    assert manifest_exists(directory, ["--manifest-path", "../Cargo.toml"], tmp_path)


def test_nextest_manifest_paths_resolve_where_the_commands_run() -> None:
    products = tables("product")
    for name, family in families().items():
        if family.get("adapter") != "nextest":
            continue
        needs = family.get("needs") or []
        dir_name = products[needs[0]].get("dir", "") if needs else ""
        for key in ("list", "run"):
            words = str(family.get(key) or "").split()
            assert manifest_exists(REPO / dir_name, words, REPO), f"{name}.{key}"


def test_ignite_gate_and_tip_select_the_same_packages_but_different_targets() -> None:
    products: dict[str, dict[str, Any]] = tables("product")
    checks = families()
    gate, tip = checks["ignite"], checks["ignite-integration"]
    assert gate["needs"] != tip["needs"]
    assert gate["scope_dependents"] == ["ignite_cli"]
    selector = "tools/src/vellum_tools/ignite/gate_targets.py"
    assert selector in products[gate["needs"][0]]["inputs"]
    assert selector in products[tip["needs"][0]]["inputs"]
    assert products[tip["needs"][0]].get("reuse_packages") is True
    for family in (gate, tip):
        assert "ignite/crates/*/Cargo.toml" in family["inputs"]
        assert "crate-closure" in family["inputs"]

    def package(name: str, *targets: tuple[str, str]) -> dict[str, Any]:
        return {
            "id": name,
            "name": name,
            "targets": [
                {"kind": [kind], "name": target, "test": True}
                for kind, target in targets
            ],
        }

    sim_manifest = tomllib.loads(
        (REPO / "ignite/crates/ignite_sim/Cargo.toml").read_text()
    )
    (sim_bin,) = sim_manifest["bin"]
    assert sim_bin["test"] is False
    assert sim_bin["bench"] is False
    sim = package("ignite_sim", ("lib", "ignite_sim"), ("test", "builds"))
    sim["targets"].append(
        {"kind": ["bin"], "name": sim_bin["name"], "test": sim_bin["test"]}
    )
    packages = [
        package("ignite_cli", ("bin", "ignite"), ("test", "integration")),
        package("ignite_daemon", ("lib", "ignite_daemon")),
        package("ignite_git", ("lib", "ignite_git"), ("test", "trees")),
        sim,
    ]

    def args(family: dict[str, Any], verb: str, scope: str) -> list[str]:
        source = products[family["needs"][0]] if verb == "build" else family
        # The complementary list filters are checked in test_ignite_rest.
        cmd = source[verb].split(" -E ")[0]
        assert "{packages}" in cmd.split()
        return cmd.replace("{packages}", scope).split()

    # A daemon edit also selects the CLI for its features. An integration edit
    # selects just the CLI. When features differ, Ignite selects the workspace.
    cli = "-p ignite_cli"
    scopes = (
        (
            f"-p ignite_daemon {cli}",
            "--bin ignite --lib",
            "--lib --test integration -p ignite_daemon -p ignite_cli",
        ),
        (cli, "--bin ignite", "--test integration -p ignite_cli"),
        ("-p ignite_daemon", "--tests", "--lib -p ignite_daemon"),
        (
            f"-p ignite_sim {cli}",
            "--bin ignite --lib --test builds",
            "--test integration -p ignite_cli",
        ),
        (
            "--workspace",
            "--bin ignite --lib --test trees --test builds",
            "--lib --test integration -p ignite_daemon -p ignite_cli",
        ),
    )
    for scope, gate_flags, tip_flags in scopes:
        for verb in ("build", "list", "run"):
            ordinary = args(gate, verb, scope)
            full = args(tip, verb, scope)
            script = ordinary.index(f"../{selector}")
            tip_script = full.index(f"../{selector}")
            actual_gate = gate_targets.command(ordinary[script + 1 :], packages)
            actual_tip = gate_targets.command(full[tip_script + 1 :], packages)
            sub = "list" if verb == "list" else "run"
            assert actual_gate[:3] == ["cargo", "nextest", sub]
            assert actual_tip[:3] == ["cargo", "nextest", sub]
            assert ("--no-run" in actual_gate) == (verb == "build")
            assert ("--no-run" in actual_tip) == (verb == "build")
            assert actual_gate[3 : 3 + len(gate_flags.split())] == gate_flags.split()
            assert actual_tip[3 : 3 + len(tip_flags.split())] == tip_flags.split()
            assert "--workspace" not in actual_tip
            assert "ignite_git" not in actual_tip

    # Express uses the same metadata for target selection and nextest. The
    # dependency graph can reorder members and include test targets from
    # outside the workspace.
    inventory: bytes = json.dumps(
        {
            "workspace_members": [p["id"] for p in packages],
            "packages": [*reversed(packages), package("outside", ("test", "foreign"))],
        }
    ).encode()
    express = tomllib.loads((REPO / "ignite.toml").read_text())["express"]["commands"]
    wrapped = next(
        cmd.split(" -- ", 1)[1].split() for cmd in express if selector in cmd
    )
    expected_args: tuple[str, ...] = tuple(scopes[-1][1].split() + wrapped[3:])
    metadata_files: list[Path] = []

    def run_nextest(args: list[str]) -> int:
        assert args[:4] == ["cargo", "nextest", "run", "--cargo-metadata"]
        path = Path(args[4])
        assert path.read_bytes() == inventory
        metadata_files.append(path)
        assert tuple(args[5:]) == expected_args
        return 100

    with (
        patch("subprocess.check_output", return_value=inventory) as metadata,
        patch("subprocess.call", side_effect=run_nextest),
    ):
        assert gate_targets.main(["--", *wrapped]) == 100
    metadata.assert_called_once_with(
        [
            "cargo",
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--all-features",
            "--filter-platform",
            "host-tuple",
        ]
    )
    assert len(metadata_files) == 1
    assert not metadata_files[0].exists()

    # An unfamiliar target uses Cargo's --tests selection, which also
    # respects test = false on the simulator binary.
    unknown = package("ignite_unknown", ("unknown-kind", "future-test"))
    assert gate_targets.command(["--", *wrapped], [*packages, unknown]) == [
        *wrapped[:3],
        "--tests",
        *wrapped[3:],
    ]

    # Every gate verb of both families shares one query with nextest, so each
    # invocation runs one `cargo metadata` and passes it on, where it used to
    # run two (its own `--no-deps` one and nextest's).
    queries = 0
    for family in (gate, tip):
        for verb in ("build", "list", "run"):
            words = args(family, verb, "-p ignite_daemon -p ignite_cli")
            script = words.index(f"../{selector}")
            with (
                patch("subprocess.check_output", return_value=inventory) as query,
                patch("subprocess.call", return_value=0) as nextest,
            ):
                assert gate_targets.main(words[script + 1 :]) == 0
            query.assert_called_once()
            assert "--no-deps" not in query.call_args.args[0]
            assert nextest.call_args.args[0][3] == "--cargo-metadata"
            queries += 1
    assert queries == 6


def test_express_formatting_probes_do_not_open_the_python_project() -> None:
    # The lock file decides which formatter `uv run --project` runs, and it is
    # part of the key a passing check is remembered by. So the version command
    # needs only uv's own version, and need not discover and sync the project.
    express = tomllib.loads((REPO / "ignite.toml").read_text())["express"]
    locked = [
        check
        for check in express["formatting"]
        if check["command"].startswith("uv run ")
    ]
    assert locked, "no formatting check runs through uv"
    for check in locked:
        assert check["command"] in express["commands"]
        assert {"tools/pyproject.toml", "tools/uv.lock"} <= set(check["inputs"])
        assert check["version"] == "uv --version"


def test_named_ignite_integration_runs_build_only_the_requested_harnesses() -> None:
    run = families()["ignite-integration"]["run"].split()
    args = run[run.index("integration") :]
    args[args.index("{packages}")] = "--workspace"
    inventory = [
        {"name": name} for name in ("ignite_cli", "ignite_daemon", "ignite_sim")
    ]
    cli = "(binary_id(=ignite_cli::integration) & test(=ticket_cli::a))"
    cli_other = "(binary_id(=ignite_cli::integration) & test(=ticket_cli::b))"
    daemon = "(binary_id(=ignite_daemon) & test(=trees::tests::a))"
    both = ["--lib", "--test", "integration"]

    # Ignite may widen a run to the workspace when one package alone would
    # resolve different features. Keep both packages in Cargo's scope.
    for filter_args, targets in (
        (["-E", f"{cli} | {cli_other}"], ["--test", "integration"]),
        (["-E", daemon], ["--lib"]),
        (["-E", cli, "-E", daemon], both),
        (["-E", f"{cli} | {daemon}"], both),
        ([], both),
        (["-E", f"!{cli}"], both),
        (["-E", daemon, "--filterset=all()"], both),
    ):
        actual = gate_targets.command([*args, *filter_args], inventory)
        assert actual == [
            "cargo",
            "nextest",
            "run",
            *targets,
            "-p",
            "ignite_daemon",
            "-p",
            "ignite_cli",
            *(arg for arg in args[2:] if arg != "--workspace"),
            *filter_args,
        ]


def test_ignite_integration_prebuild_skips_packages_with_no_selected_suite() -> None:
    product = tables("product")["ignite-integration-tests"]
    build = product["build"].split()
    args = build[build.index("integration") :]
    args[args.index("{packages}")] = "--workspace"
    args.extend(["--exclude", "ignite_cli", "--exclude", "ignite_daemon"])
    packages = [
        {"id": name, "name": name}
        for name in ("ignite_cli", "ignite_daemon", "ignite_sim")
    ]
    inventory = {
        "workspace_members": [package["id"] for package in packages],
        "packages": packages,
    }
    with (
        patch("subprocess.check_output", return_value=json.dumps(inventory).encode()),
        patch("subprocess.call") as nextest,
    ):
        assert gate_targets.main(args) == 0
        args[args.index("--workspace") :] = ["-p", "ignite_sim"]
        assert gate_targets.main(args) == 0
    nextest.assert_not_called()


def test_ignite_integration_prebuild_builds_every_binary_its_listing_names() -> None:
    family = families()["ignite-integration"]
    named = set(re.findall(r"binary_id\(=([\w:]+)\)", family["list"]))
    build = tables("product")[family["needs"][0]]["build"].split()
    args = build[build.index("integration") :]
    args[args.index("{packages}") : args.index("{packages}") + 1] = [
        *["-p", "ignite_daemon"],
        *["-p", "ignite_cli"],
    ]
    inventory = [{"name": "ignite_cli"}, {"name": "ignite_daemon"}]
    command = gate_targets.command(args, inventory)

    # A cold prebuild has no test names yet, and the listing that follows it
    # discovers tests in both binaries, so neither harness can be left out.
    assert named == {"ignite_cli::integration", "ignite_daemon"}
    assert command[3:6] == ["--lib", "--test", "integration"]


def test_a_target_name_that_members_share_is_passed_to_cargo_once() -> None:
    def package(name: str, *tests: str) -> dict[str, Any]:
        targets = [{"kind": ["lib"], "name": name, "test": True}]
        targets += [{"kind": ["test"], "name": t, "test": True} for t in tests]
        return {"name": name, "targets": targets}

    cli = package("ignite_cli", "integration")
    git = package("ignite_git", "trees")
    run = ["run", "--workspace"]
    before = ["cargo", "nextest", "run", "--lib", "--test", "trees", "--workspace"]
    assert gate_targets.command(run, [cli, git]) == before

    # A manifest change: a member gains a test that shares a name, and a new one.
    hub = package("ignite_hub", "trees", "actions")
    assert gate_targets.command(run, [cli, git, hub]) == [
        *before[:-1],
        "--test",
        "actions",
        "--workspace",
    ]


def test_fuzz_audit_prebuild_matches_both_runtime_harnesses() -> None:
    from vellum_tools.ignite import rest

    family = families()["fuzz"]
    builds = tables("product")
    assert family["needs"] == ["fuzz-tests", "python-env"]
    assert family["list_needs"] == ["python-env"]
    product = builds["fuzz-tests"]
    assert product["dir"] == "engine"
    assert "engine/target/release" in product["outputs"]
    command = product["build"].split()
    assert command[:3] == ["cargo", "test", "--release"]
    assert "--locked" in command
    assert "--no-run" in command
    for setting in ("debug-assertions", "overflow-checks"):
        assert f"profile.release.{setting}=true" in command

    scope = command[command.index("-p") : command.index("--test")]
    assert scope == rest.FUZZ_CARGO_SCOPE
    targets = command[command.index("--test") :]
    assert targets == ["--test", "search_fuzz", "--test", "session_fuzz"]
    assert set(targets[1::2]) == {
        harness for (harness, _), _ in rest.FUZZ_TARGETS.values()
    }


def test_ignite_builds_discard_the_games_outputs_before_their_own_caches() -> None:
    """A listed directory that no product declares would never be deleted, and one that Ignite's
    build writes would take the caches that the list is there to keep."""
    cloud = tomllib.loads((REPO / "ignite.toml").read_text())["pool"]["cloud"]
    products = tables("product")
    discarded = cloud["discard_first"]["ignite-tests"]
    assert cloud["discard_first"]["ignite-integration-tests"] == discarded
    declared = {o for product in products.values() for o in product.get("outputs", [])}
    assert set(discarded) <= declared
    # The crates that the game's products share take most of a build pack.
    assert discarded[-1] == products["rust-tests"]["outputs"][0]
    for own in products["ignite-tests"]["outputs"]:
        assert not any(f"{own}/".startswith(f"{path}/") for path in discarded)


def test_cloud_checks_keep_the_shared_clippy_target_for_later_gate_passes() -> None:
    cloud = tomllib.loads((REPO / "ignite.toml").read_text())["pool"]["cloud"]
    products = tables("product")
    clippy_outputs = products["clippy"]["outputs"]
    assert products["client-clippy"]["outputs"] == clippy_outputs
    assert clippy_outputs
    # Check commands can reclaim every target listed here, even if the current gate will need
    # that target again. Keep Clippy available across builds and replays of the gate.
    reclaimable = {path for paths in cloud["reclaim"].values() for path in paths}
    assert not any(
        Path(output).is_relative_to(path) or Path(path).is_relative_to(output)
        for output in clippy_outputs
        for path in reclaimable
    )
    declared = {
        path for product in products.values() for path in product.get("outputs", [])
    }
    assert reclaimable <= declared


def test_ignites_clippy_keeps_incremental_caches_outside_windows() -> None:
    from vellum_tools.ignite import rest

    with patch.dict("os.environ", clear=True):
        assert "CARGO_INCREMENTAL" not in rest.ignite_env("linux")
        assert "CARGO_INCREMENTAL" not in rest.ignite_env("darwin")
        assert rest.ignite_env("win32")["CARGO_INCREMENTAL"] == "0"


def test_client_completion_stays_out_of_landing_gate() -> None:
    family = families()["client-completion"]
    assert family["stage"] == "candidate"
    assert family["legacy_stage"] == "tip"
    assert not any(
        str(pattern).startswith("engine/cards/") for pattern in family["inputs"]
    )


# Reports each file of the workspace that importing the adapters, then building the scopes, opens
# or lists, apart from the Python the interpreter loads.
AUDIT = """\
import sys
from pathlib import Path

repo = Path(sys.argv[1])
seen = []


def hook(event, args):
    if event in ("open", "os.scandir", "os.listdir") and isinstance(args[0], str):
        path = Path(args[0]).resolve()
        if path.is_relative_to(repo):
            seen.append(path.relative_to(repo).as_posix())


sys.addaudithook(hook)
from vellum_tools import paths, workspace
from vellum_tools.ignite import client, client_build, rust

imported = [p for p in seen if p.startswith(("Cargo", "engine", "client"))]
rust.clippy()
rust.client_clippy()
client_build.shared_build()
listed = [p for p in seen if p.startswith("engine/cards")]
print(imported, listed)
"""


def test_cargo_commands_do_not_read_card_files() -> None:
    done = subprocess.run(
        [sys.executable, "-c", AUDIT, str(REPO)],
        capture_output=True,
        text=True,
        check=True,
    )
    assert done.stdout.strip() == "[] []"
