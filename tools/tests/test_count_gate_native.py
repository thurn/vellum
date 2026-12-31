"""The count gate on a Linux host, with no VM, and its relative mode."""

import argparse
import json
import os
import shlex
import shutil
import subprocess
import sys
import tomllib
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pytest

from vellum_tools import (
    bench,
    calibration,
    cloud_count_setup,
    count_gate,
    count_relative,
    progress,
    vm_host,
)
from vellum_tools.ignite import rest

GATE = count_gate.Gate("lucca_counts::decide::*", 0, 1.0)


@pytest.fixture
def native(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(bench.vm_host, "NATIVE", True)


def summary(benchmark: str, instructions: int) -> str:
    module, _, id_ = benchmark.rpartition("::")
    metrics = {"Ir": {"values": {"new": instructions}}}
    profile = {"tool": "Callgrind", "data": {"total": {"metrics": metrics}}}
    return json.dumps({"module_path": module, "id": id_, "profiles": [profile]})


def run_output(rollout: int) -> str:
    return "\n".join(
        [
            summary("lucca_counts::decide::pairing::deck_a_deck_a", rollout),
            json.dumps({"pairing": "deck-a--deck-a", "steps": 100}),
        ]
    )


def counts(out: str) -> count_relative.Counts:
    found = count_relative.read_counts(out, GATE.benchmark)
    assert isinstance(found, count_relative.Counts)
    return found


def test_a_linux_host_runs_the_guest_script_in_a_local_shell_from_the_checkout(
    native: None, tmp_path: Path
) -> None:
    command = bench.vm_command("pwd", workdir=str(tmp_path))
    assert command[:2] == ["bash", "-c"]
    assert command[2].startswith(f"cd {tmp_path}\n")
    assert bench.vm_ensure() == 0
    # With no VM to blame, a failed script's code is the count's own.
    assert bench.vm_host.vm_failed(255, bench.VM) == 255


def test_a_relative_count_can_build_a_base_with_an_engine_lock(
    native: None, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    engine = tmp_path / "engine"
    engine.mkdir()
    (engine / "Cargo.lock").write_text(
        '[[package]]\nname = "gungraun"\nversion = "0.20.0"\n'
    )
    monkeypatch.setattr(bench, "toolchain", lambda _: "stable")
    monkeypatch.setattr(bench.paths, "worktree_names", lambda: [])
    monkeypatch.setattr(bench, "count_script", lambda *args, **kwargs: "pwd")
    assert bench.run_count(["cargo", "bench"], "gate", root=tmp_path) == (
        0,
        f"{engine}\n",
    )


def test_lima_builds_with_two_jobs_whatever_ignite_granted(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(bench.vm_host, "NATIVE", False)
    monkeypatch.setattr(bench.system, "WINDOWS", False)
    monkeypatch.setenv("IGNITE_CORES", "6")
    script = bench.count_script("", ["cargo", "bench"], "gate", "/repo", [])
    assert "CARGO_BUILD_JOBS=2\n" in script


def test_a_linux_host_exports_the_cloud_pack_cargo_home_alias(
    native: None, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = tmp_path / "tree-01"
    (repo / "engine").mkdir(parents=True)
    (repo / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "stable"\n')
    (repo / "Cargo.lock").write_text(
        '[[package]]\nname = "gungraun"\nversion = "0.20.0"\n'
    )
    real_cargo = tmp_path / "real-cargo"
    real_cargo.mkdir()
    alias_cargo = tmp_path / "alias-cargo"
    alias_cargo.symlink_to(real_cargo, target_is_directory=True)
    (tmp_path / ".tree-01.cloud-pack-cargo-home").write_text(f"{alias_cargo}\n")
    monkeypatch.setenv("CARGO_HOME", str(real_cargo))
    monkeypatch.setattr(bench.paths, "REPO", repo)
    monkeypatch.setattr(bench.paths, "ENGINE", repo / "engine")
    monkeypatch.setattr(bench.paths, "worktree_names", lambda: [])
    monkeypatch.setattr(bench, "provision_script", lambda *_: "")

    seen: list[str] = []

    def capture(
        cmd: list[str], *_a: object, **_kw: object
    ) -> subprocess.CompletedProcess[str]:
        seen.append(cmd[2])
        return subprocess.CompletedProcess[str](cmd, 0, "", "")

    monkeypatch.setattr(bench, "relayed", capture)
    assert bench.run_count(["cargo", "bench"], bench.GATE_NAME, root=repo)[0] == 0
    assert seen and f"export CARGO_HOME={alias_cargo}" in seen[0]


def test_a_linux_host_builds_with_the_ignite_grant(
    native: None, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("IGNITE_CORES", "4")
    assert bench.count_jobs() == 4
    script = bench.count_script("", ["cargo", "bench"], "gate", "/repo", [])
    assert "CARGO_BUILD_JOBS=4" in script


def test_provisioning_needs_no_sudo_as_root_and_keeps_a_rustup_on_the_path() -> None:
    script = bench.provision_script("1.98.1", "0.20.0")
    assert 'if [ "$(id -u)" = 0 ]; then sudo=; fi' in script
    assert "$sudo apt-get" in script and "\n  sudo apt-get" not in script
    assert "! command -v rustup" in script
    assert 'if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi' in script


def test_a_vm_counts_no_other_checkout(tmp_path: Path) -> None:
    if bench.vm_host.NATIVE:
        pytest.skip("a Linux host counts any checkout")
    assert bench.run_count(["cargo", "bench"], "gate", root=tmp_path) == (2, "")


def test_relative_mode_runs_only_on_a_linux_host(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(bench.vm_host, "NATIVE", False)
    assert count_relative.relative_gate("HEAD") == 2


def test_a_small_rise_passes_and_reports_both_counts() -> None:
    before = counts(run_output(1_000_000))
    after = counts(run_output(1_004_000))
    ok, lines = count_relative.judge_relative(GATE, before, after)
    assert ok
    assert "1,000,000 instructions before, 1,004,000 after, +0.400%" in lines[0]
    assert "deck-a: 10,000 instructions per step before, 10,040 after" in lines[1]


def test_a_rise_past_the_tolerance_fails() -> None:
    before = counts(run_output(1_000_000))
    ok, lines = count_relative.judge_relative(
        GATE, before, counts(run_output(1_010_001))
    )
    assert not ok and "over the 1.0% tolerance" in lines[0]


def test_a_side_with_no_count_says_what_is_missing() -> None:
    assert "no count" in str(count_relative.read_counts("", GATE.benchmark))


def gate_args(*args: str) -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    count_gate.register(parser.add_subparsers())
    return parser.parse_args(["count-gate", *args])


@pytest.mark.parametrize(
    ("candidate_count", "base_fails", "base_channel", "expected"),
    [
        (1005, False, "1.101.0", 0),
        (1020, False, "1.101.0", 1),
        (1005, True, "1.101.0", 1),
        (1005, False, "1.100.0", 0),
    ],
)
def test_relative_count_reuses_the_absolute_build(
    native: None,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    candidate_count: int,
    base_fails: bool,
    base_channel: str,
    expected: int,
) -> None:
    if sys.platform == "win32":
        pytest.skip("uses a local Unix shell")
    candidate = tmp_path / "candidate"
    base = tmp_path / "base"
    candidate_channel = "1.101.0"
    for checkout, channel in ((candidate, candidate_channel), (base, base_channel)):
        (checkout / "engine").mkdir(parents=True)
        lib = checkout / "engine/crates/vellum_bench/src/lib.rs"
        lib.parent.mkdir(parents=True)
        lib.touch()
        (lib.parent.parent / "corpus").mkdir()
        os.utime(lib, (1000, 1000))
        (checkout / "rust-toolchain.toml").write_text(
            f'[toolchain]\nchannel = "{channel}"\n'
        )
        (checkout / "engine/side").write_text(checkout.name)
        git(checkout, "init", "-q")
        (checkout / "Cargo.lock").write_text(
            '[[package]]\nname = "gungraun"\nversion = "0.20.0"\n'
        )
    gate_file = candidate / count_gate.GATE_FILE
    gate_file.write_text(f'benchmark = "{GATE.benchmark}"\ntolerance_percent = 1.0\n')
    setup = count_gate.CalibratedGate(
        calibration.Profile("fixture", "revision", "fixture", {}, {}),
        count_gate.Gate(GATE.benchmark, 2000, 1.0),
    )
    monkeypatch.setattr(count_gate, "load_gate", lambda _: setup)
    monkeypatch.setattr(count_gate, "measured_commit", lambda _: None)
    monkeypatch.setattr(count_gate, "observe_runtime", lambda _: {"rustc": "fake"})
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "count-cache"))
    (tmp_path / "count-cache").mkdir()
    monkeypatch.setattr(bench.paths, "REPO", candidate)
    monkeypatch.setattr(bench.paths, "worktree_names", lambda: [])
    monkeypatch.setenv("HOME", str(tmp_path))
    monkeypatch.setenv("IGNITE_CORES", "1")
    monkeypatch.setenv("PATH", f"{tmp_path}{os.pathsep}{os.environ['PATH']}")
    if sys.platform == "darwin":
        # Run the Linux commands on macOS with one job and no concurrent counts.
        arch = bench.count_target().split("-", 1)[0]
        for name, command in (
            ("flock", "exit 0"),
            ("nproc", "echo 1"),
            ("uname", f"echo {arch}"),
        ):
            shim = tmp_path / name
            shim.write_text(f"#!/bin/sh\n{command}\n")
            shim.chmod(0o755)
    log = tmp_path / "commands"
    monkeypatch.setenv("COMMAND_LOG", str(log))
    tar = tmp_path / "tar"
    tar.write_text(
        f'#!/bin/sh\nprintf "%s\\n" extract >>"$COMMAND_LOG"\n'
        f'exec {shlex.quote(shutil.which("tar") or "/usr/bin/tar")} "$@"\n'
    )
    tar.chmod(0o755)
    toolchains = tmp_path / "toolchains"
    libdir = toolchains / candidate_channel / bench.count_target()
    libdir.mkdir(parents=True)
    (libdir / "libstd-fake.rlib").touch()

    tracked = next(iter(count_gate.TRACKED.values()))
    tracked_summaries = {
        name: summary(name, 500) for name in count_gate.TRACKED.values()
    }
    script = f"""#!{sys.executable}
import json, os, shutil, sys
from pathlib import Path
side = Path("side").read_text()
program = Path(sys.argv[0])
args = sys.argv[1:]
with open(os.environ["COMMAND_LOG"], "a") as log:
    action = args[-1] if program.name == "lucca_counts" else args[0]
    if program.name == "rustup":
        action = " ".join(args)
    print(side, program.name, action, file=log)
if program.name == "rustup":
    toolchains = Path({str(toolchains)!r})
    if args[0] == "run":
        assert args[2:6] == ["rustc", "--print", "target-libdir", "--target"]
        print(toolchains / args[1] / args[6])
    else:
        assert args[:3] == ["target", "add", "--toolchain"]
        libdir = toolchains / args[3] / args[4]
        libdir.mkdir(parents=True)
        (libdir / "libstd-fake.rlib").touch()
elif program.name == "gungraun-runner":
    assert args == ["--version"]
    print("gungraun-runner 0.20.0")
elif program.name == "cargo":
    target = Path({str(tmp_path / "targets" / bench.GATE_NAME)!r})
    if args[0] == "clean":
        (target / "lucca_counts").unlink(missing_ok=True)
        sys.exit(0)
    for i, flag in enumerate(args[:-1]):
        if flag != "--bench":
            continue
        name = args[i + 1]
        executable = target / name
        lib = Path("crates/vellum_bench/src/lib.rs").stat()
        if not executable.exists() or executable.stat().st_mtime_ns < lib.st_mtime_ns:
            shutil.copy(program.with_name(name), executable)
            with open(os.environ["COMMAND_LOG"], "a") as log:
                print(side, "built", name, file=log)
        if "--no-run" in args:
            print(json.dumps({{"reason": "compiler-artifact", "target": {{"name": name}},
                              "executable": str(executable)}}))
        else:
            flags = args[args.index("--") + 1:] if "--" in args else ["--bench"]
            os.execv(executable, [executable, *flags])
elif program.name == "lucca_counts":
    if side == "base" and {base_fails!r}:
        sys.exit(17)
    flag = "--envs=LUCCA_STEPS="
    steps = next(arg.removeprefix(flag) for arg in args if arg.startswith(flag))
    if args[-1] in {tracked_summaries!r}:
        print({tracked_summaries!r}[args[-1]])
    else:
        print(Path("crates/vellum_bench/corpus/result").read_text())
        with open(steps, "a") as file:
            print({json.dumps({"pairing": "deck-a--deck-a", "steps": 10})!r}, file=file)
"""
    binaries = {
        "cargo",
        "cc",
        "gungraun-runner",
        "rustup",
        "valgrind",
        "lucca_counts",
    }
    binaries.update(name.split("::")[0] for name in count_gate.TRACKED.values())
    for name in binaries:
        binary = tmp_path / name
        binary.write_text(script)
        binary.chmod(0o755)

    base_count = 1000 if base_channel == candidate_channel else 997
    (base / "engine/crates/vellum_bench/corpus/result").write_text(
        run_output(base_count).splitlines()[0]
    )
    # The base's files come from git's objects, so they are committed and then removed.
    git(base, "add", ".")
    git(base, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base")
    git(base, "branch", "base")
    git(candidate, "fetch", "-q", str(base), "base:base")
    shutil.rmtree(base)
    result = candidate / "engine/crates/vellum_bench/corpus/result"
    result.write_text(run_output(900).splitlines()[0])
    # This checkout already built the target, as the cloud pack leaves it.
    owner = bench.count_owner_stamp(count_gate.parallel_gate_build(GATE))
    stamp = tmp_path / "targets" / bench.GATE_NAME / owner
    stamp.parent.mkdir(parents=True)
    stamp.write_text(f"{candidate}\n")
    executable = stamp.parent / "lucca_counts"
    executable.write_text("#!/bin/sh\nexit 99\n")
    executable.chmod(0o755)
    os.utime(executable, (2000, 2000))
    report = tmp_path / "measurement.json"
    assert count_gate.count_gate(gate_args("--measure", str(report))) == 0
    trace = log.read_text().splitlines()
    assert [line for line in trace if " cargo " in line] == ["candidate cargo bench"]
    assert "candidate built lucca_counts" in trace
    assert "extract" not in trace
    measurement = json.loads(report.read_text())
    assert (measurement["measured"], measurement["tracked"]) == (
        900,
        dict.fromkeys(count_gate.TRACKED, 500),
    )
    assert stamp.read_text().strip() == "streamed"

    result.write_text(run_output(2050).splitlines()[0])
    log.write_text("")
    assert count_gate.count_gate(gate_args("--measure", str(report))) == 1
    refreshed = log.read_text().splitlines()
    assert "candidate built lucca_counts" not in refreshed
    assert "extract" not in refreshed
    assert json.loads(report.read_text())["measured"] == 2050

    capsys.readouterr()
    result.write_text(run_output(candidate_count).splitlines()[0])
    log.write_text("")
    assert count_gate.count_gate(gate_args("--relative", "base")) == expected
    warm_report = capsys.readouterr().err
    warm = log.read_text().splitlines()
    assert not [line for line in warm if " cargo clean" in line]
    expected_sides = ["base"] if base_fails else ["base", "candidate"]
    assert warm.count("extract") == 1
    target = bench.count_target()
    setup_commands = [
        f"base rustup run {base_channel} rustc --print target-libdir --target {target}",
    ]
    if base_channel != candidate_channel:
        setup_commands.append(
            f"base rustup target add --toolchain {base_channel} {target}"
        )
    if not base_fails:
        setup_commands.append(
            f"candidate rustup run {candidate_channel} rustc --print target-libdir --target {target}"
        )
    assert [line for line in warm if " rustup " in line] == setup_commands
    assert [line for line in warm if " cargo bench" in line] == [
        f"{side} cargo bench" for side in expected_sides
    ]
    assert [line for line in warm if " lucca_counts " in line] == [
        f"{side} lucca_counts {benchmark}"
        for side in expected_sides
        for benchmark in (GATE.benchmark, *count_gate.TRACKED.values())
    ]

    # Repeating the comparison keeps the shared target and the base's count. A base that
    # failed stored nothing, so it is counted again and fails again.
    log.write_text("")
    assert count_gate.count_gate(gate_args("--relative", "base")) == expected
    cold_report = capsys.readouterr().err
    cold = log.read_text().splitlines()
    assert not [line for line in cold if " cargo clean" in line]
    again = "base" if base_fails else "candidate"
    assert cold.count("extract") == (1 if base_fails else 0)
    assert [line for line in cold if " cargo bench" in line] == [f"{again} cargo bench"]
    assert [line for line in cold if " rustup " in line] == [
        line for line in setup_commands if line.startswith(f"{again} rustup run ")
    ]
    sides = [line.split()[0] for line in cold if f" lucca_counts {tracked}" in line]
    assert sides == [again]
    verdicts = [line for line in warm_report.splitlines() if " before," in line]
    assert verdicts == [line for line in cold_report.splitlines() if " before," in line]
    if base_fails:
        assert not verdicts
    else:
        assert (
            f"{base_count:,} instructions before, {candidate_count:,} after"
            in verdicts[0]
        )
        assert (
            f"{base_count / 10:,.0f} instructions per step before, "
            f"{candidate_count / 10:,.0f} after"
            in verdicts[1 + len(count_gate.TRACKED)]
        )

    # The calibrated worker also builds and counts each side once when it needs a base.
    log.write_text("")
    setup.rollout.instructions = 980
    base_commit = git(candidate, "rev-parse", "base").strip()
    monkeypatch.setattr(count_relative, "started_from", lambda: base_commit)
    monkeypatch.setattr(count_gate, "report_drift", lambda *_: None)
    assert count_gate.count_gate(gate_args()) == expected
    compared = log.read_text().splitlines()
    assert compared.count("extract") == 1
    assert [line for line in compared if " rustup " in line] == [
        f"candidate rustup run {candidate_channel} rustc --print target-libdir --target {target}",
        f"base rustup run {base_channel} rustc --print target-libdir --target {target}",
    ]
    assert [line for line in compared if " cargo bench" in line] == [
        "candidate cargo bench",
        "base cargo bench",
    ]


def test_an_over_budget_count_without_a_base_cannot_pass(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    setup = count_gate.CalibratedGate(
        calibration.Profile("fixture", "revision", "fixture", {}, {}),
        count_gate.Gate(GATE.benchmark, 1000, 1.0),
    )
    monkeypatch.setattr(count_gate, "load_gate", lambda _: setup)
    monkeypatch.setattr(count_gate, "measured_commit", lambda _: None)
    monkeypatch.setattr(count_relative, "started_from", lambda: None)
    monkeypatch.setattr(bench, "run_count", lambda *a, **kw: (0, run_output(1020)))

    assert count_gate.count_gate(gate_args()) == 2
    assert "cannot identify the base commit" in capsys.readouterr().err


def test_relative_defaults_to_where_the_work_started(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    calls: list[str | None] = []
    monkeypatch.setattr(
        count_relative, "relative_gate", lambda base: calls.append(base) or 0
    )
    assert count_gate.count_gate(gate_args("--relative")) == 0
    assert count_gate.count_gate(gate_args("--relative", "abc123")) == 0
    assert calls == [None, "abc123"]


def no_calibration(_root: Path) -> count_gate.CalibratedGate:
    raise count_gate.calibration.SetupError("no calibration for verifier cloud-x")


def test_an_uncalibrated_linux_host_compares_with_where_the_work_started(
    native: None, monkeypatch: pytest.MonkeyPatch
) -> None:
    calls: list[str | None] = []
    monkeypatch.setattr(count_gate, "load_gate", no_calibration)
    monkeypatch.setattr(
        count_relative, "relative_gate", lambda base: calls.append(base) or 1
    )
    assert count_gate.count_gate(gate_args()) == 1
    assert calls == [None]
    # Ignite's counts family needs the calibrated verdict, so it gets no stand-in.
    assert (
        count_gate.count_gate(gate_args("--measure", "m.json")) == count_gate.CANNOT_RUN
    )
    assert len(calls) == 1


def test_an_uncalibrated_vm_reports_that_it_cannot_run(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(bench.vm_host, "NATIVE", False)
    monkeypatch.setattr(count_gate, "load_gate", no_calibration)
    assert count_gate.count_gate(gate_args()) == count_gate.CANNOT_RUN


def git(repo: Path, *args: str) -> str:
    return subprocess.run(
        ["git", "-C", str(repo), *args], capture_output=True, text=True, check=True
    ).stdout.strip()


def test_the_work_starts_where_the_branch_meets_the_landing_branch(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    git(tmp_path, "init", "-q")
    commit = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "--allow-empty",
    ]
    git(tmp_path, *commit, "-m", "start")
    start = git(tmp_path, "rev-parse", "HEAD")
    git(tmp_path, *commit, "-m", "work")
    monkeypatch.setattr(count_relative.paths, "REPO", tmp_path)
    assert count_relative.started_from() is None
    git(tmp_path, "update-ref", "refs/remotes/origin/master", start)
    assert count_relative.started_from() == start


SHARED_GATE = """
fixture = "test-decks/v1"
benchmark = "lucca_counts::decide::*"
tolerance_percent = 1.0
[profile.cygnus]
revision = "ffffffffffffffffffffffffffffffffffffffff"
fixture = "test-decks/v1"
runtime = { backend = "wsl", guest = "ubuntu 24.04", rustc = "1" }
limits = { instructions = 100 }
[profile.cygnus.sharers.cloud]
valgrind = "1:3.22.0-0ubuntu3"
"""

CLOUD_RUNTIME = {
    "backend": "native",
    "guest": "ubuntu 24.04",
    "rustc": "1",
    "dpkg:valgrind": "1:3.22.0-0ubuntu3",
}


def test_a_cloud_container_judges_against_the_profile_it_shares(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    gate = tmp_path / count_gate.GATE_FILE
    gate.parent.mkdir(parents=True)
    gate.write_text(SHARED_GATE)
    monkeypatch.setattr(count_gate, "observe_runtime", lambda root: CLOUD_RUNTIME)

    # Ignite names a container's pseudo-machine `cloud-<session>`.
    monkeypatch.setenv("IGNITE_MACHINE", "cloud-cse_1")
    setup = count_gate.load_gate(tmp_path)
    assert setup.rollout.instructions == 100
    assert (setup.profile.verifier, setup.profile.sharer) == ("cygnus", "cloud")

    # A command run by hand in a container has only `CLAUDE_CODE_REMOTE`.
    monkeypatch.delenv("IGNITE_MACHINE")
    monkeypatch.setenv("IGNITE_HOME", str(tmp_path / "no-registration"))
    monkeypatch.setenv("CLAUDE_CODE_REMOTE", "true")
    assert count_gate.load_gate(tmp_path).profile.sharer == "cloud"

    # A Codex worker's batch command sees the active Ignite cloud session.
    monkeypatch.delenv("CLAUDE_CODE_REMOTE")
    monkeypatch.setenv("IGNITE_CLOUD_DIR", str(tmp_path / "session"))
    with pytest.raises(calibration.SetupError, match="no registered Ignite verifier"):
        count_gate.load_gate(tmp_path)
    (tmp_path / "session").mkdir()
    (tmp_path / "session/session.json").touch()
    assert count_gate.load_gate(tmp_path).profile.sharer == "cloud"

    # An Ubuntu update to a shared package leaves the container without a calibration.
    updated = {**CLOUD_RUNTIME, "dpkg:valgrind": "1:3.22.0-0ubuntu4"}
    monkeypatch.setattr(count_gate, "observe_runtime", lambda root: updated)
    with pytest.raises(
        count_gate.calibration.SetupError,
        match=r"cloud \(sharing cygnus's\).*dpkg:valgrind",
    ):
        count_gate.load_gate(tmp_path)
    monkeypatch.setattr(count_gate.paths, "REPO", tmp_path)
    assert (
        count_gate.count_gate(gate_args("--measure", "unused")) == count_gate.CANNOT_RUN
    )

    # The tools must still match the owner's, other than how the guest is reached.
    other = {**CLOUD_RUNTIME, "guest": "ubuntu 26.04"}
    monkeypatch.setattr(count_gate, "observe_runtime", lambda root: other)
    with pytest.raises(count_gate.calibration.SetupError, match="guest"):
        count_gate.load_gate(tmp_path)

    # The owner itself is judged on its tools alone, whatever packages its guest reports.
    monkeypatch.setenv("IGNITE_MACHINE", "cygnus")
    owner = {**CLOUD_RUNTIME, "backend": "wsl", "dpkg:valgrind": "1:3.22.0-0ubuntu1"}
    monkeypatch.setattr(count_gate, "observe_runtime", lambda root: owner)
    setup = count_gate.load_gate(tmp_path)
    assert (setup.profile.verifier, setup.profile.sharer) == ("cygnus", None)


def test_the_checked_in_cloud_sharer_names_every_probed_package() -> None:
    data = tomllib.loads((bench.paths.REPO / count_gate.GATE_FILE).read_text())
    shared = [
        found["sharers"]["cloud"]
        for found in data["profile"].values()
        if "cloud" in found.get("sharers", {})
    ]
    assert len(shared) == 1
    assert set(shared[0]) == set(count_gate.PROBED_PACKAGES)
    debian = [
        found["sharers"]["cloud:debian 13"]
        for found in data["profile"].values()
        if "cloud:debian 13" in found.get("sharers", {})
    ]
    assert len(debian) == 1
    assert set(debian[0]) - {"runtime"} == set(count_gate.PROBED_PACKAGES)
    assert debian[0]["runtime"]["guest"] == "debian 13"
    assert debian[0]["runtime"]["valgrind"].startswith("valgrind-")


@pytest.fixture
def cloud_profile(monkeypatch: pytest.MonkeyPatch) -> calibration.Profile:
    gate = tomllib.loads((bench.paths.REPO / count_gate.GATE_FILE).read_text())
    monkeypatch.setenv("IGNITE_MACHINE", "cloud-test")
    monkeypatch.setattr(cloud_count_setup.platform, "machine", lambda: "x86_64")
    monkeypatch.setattr(
        cloud_count_setup.platform,
        "freedesktop_os_release",
        lambda: {"ID": "ubuntu", "VERSION_ID": "24.04"},
    )
    return calibration.registered(gate["profile"], gate["fixture"])


@pytest.mark.parametrize(
    ("available", "status"),
    [(True, "installed"), (False, "installed"), (False, "config-files")],
    ids=["available", "unavailable", "removed"],
)
def test_claude_setup_requires_the_calibrated_valgrind_package(
    tmp_path: Path,
    native: None,
    cloud_profile: calibration.Profile,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    available: bool,
    status: str,
) -> None:
    repo = bench.paths.REPO
    setup_path: str = "tools/cloud/setup.sh"
    for relative in (setup_path, count_gate.GATE_FILE):
        path = tmp_path / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes((repo / relative).read_bytes())
    runner = cloud_profile.runtime["gungraun"].split()[-1]
    (tmp_path / "Cargo.lock").write_text(f'name = "gungraun"\nversion = "{runner}"\n')
    (tmp_path / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "stable"\n')
    assert cloud_profile.packages is not None
    required = cloud_profile.packages["valgrind"]
    observed = required + ".1" if status == "installed" else "missing"
    (tmp_path / "installed").write_text(required if observed == "missing" else observed)
    bin_dir: Path = tmp_path / "bin"
    bin_dir.mkdir()
    (bin_dir / "python3").symlink_to(sys.executable)

    def shim(name: str, body: str) -> None:
        executable = bin_dir / name
        executable.write_text(f"#!/bin/sh\n{body}\n")
        executable.chmod(0o755)

    for tool in ("cargo", "cargo-nextest", "dpkg", "just", "uv"):
        shim(tool, "exit 0")
    shim("timeout", 'shift; exec "$@"')
    shim("uname", "echo x86_64")
    for tool, key in (
        ("valgrind", "valgrind"),
        ("rustc", "rustc"),
        ("gungraun-runner", "gungraun"),
    ):
        shim(tool, f'echo "{cloud_profile.runtime[key]}"')
    shim(
        "dpkg-query",
        r"""version=$(cat "$HOME/installed")
case "$2" in
    '-f=${db:Status-Status} dpkg:${Package}=${Version}\n') echo "$FIXTURE_DPKG_STATUS dpkg:valgrind=$version" ;;
    '-f=${db:Status-Status} ${Version}') echo "$FIXTURE_DPKG_STATUS $version" ;;
    '-f=${db:Status-Status}\n') echo "$FIXTURE_DPKG_STATUS" ;;
    *) exit 1 ;;
esac""",
    )
    install = (
        f"install -y -qq --no-install-recommends --allow-downgrades valgrind={required}"
    )
    result = f'printf %s {required} > "$HOME/installed"' if available else "exit 1"
    shim(
        "apt-get",
        f"""echo "$*" >> "$HOME/apt-calls"
if [ "$1" = update ]; then
    touch "$HOME/refreshed"
    exit 0
fi
[ -e "$HOME/refreshed" ] && [ "$*" = '{install}' ] || exit 1
{result}""",
    )
    monkeypatch.setenv("PATH", str(bin_dir), prepend=os.pathsep)
    monkeypatch.setenv("FIXTURE_DPKG_STATUS", status)
    monkeypatch.setenv("HOME", str(tmp_path))
    monkeypatch.setenv("CARGO_HOME", str(tmp_path / "cargo"))
    monkeypatch.setenv("SETUP_BIN", str(bin_dir))
    monkeypatch.setenv("SETUP_RECORD", str(tmp_path / "setup.json"))
    monkeypatch.delenv("VELLUM_CODEX_HOME", raising=False)
    monkeypatch.setattr(bench, "provision_script", lambda *_: "true")
    monkeypatch.setattr(
        bench,
        "vm_command",
        lambda script, **_: [
            "bash",
            "-c",
            script.replace(". /etc/os-release", "ID=ubuntu; VERSION_ID=24.04"),
        ],
    )
    incomplete = rest.list_counts(tmp_path)
    assert "digest" not in incomplete[0]
    diagnostic = f"dpkg:valgrind (required {required}, observed {observed})"
    assert diagnostic in capsys.readouterr().err

    def run_setup() -> dict[str, object]:
        subprocess.run(["bash", str(tmp_path / setup_path)], check=True, timeout=15)
        steps = json.loads((tmp_path / "setup.json").read_text())["steps"]
        return next(step for step in steps if step["name"] == "calibrated Valgrind")

    step = run_setup()
    apt_calls = tmp_path / "apt-calls"
    assert apt_calls.read_text().splitlines() == [install, "update -qq", install]
    if available:
        assert step["outcome"] == "ok"
        assert rest.list_counts(tmp_path) == [
            {**incomplete[0], "digest": cloud_profile.digest}
        ]
        assert run_setup()["outcome"] == "ok"
        assert apt_calls.read_text().splitlines() == [install, "update -qq", install]
    else:
        assert step["outcome"] == "failed"
        assert step["detail"] == (
            f"valgrind requires {required}, found {observed} after APT install"
        )
        assert rest.list_counts(tmp_path) == incomplete
        assert diagnostic in capsys.readouterr().err


def test_codex_refuses_an_unsupported_image_before_reading_packages(
    tmp_path: Path, cloud_profile: calibration.Profile, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(
        cloud_count_setup.platform,
        "freedesktop_os_release",
        lambda: {"ID": "alpine", "VERSION_ID": "3.20"},
    )
    packages: list[str] = []
    monkeypatch.setattr(cloud_count_setup, "installed_version", packages.append)
    with pytest.raises(calibration.SetupError, match="alpine 3.20.*ubuntu 24.04"):
        cloud_count_setup.provision(tmp_path, cloud_profile)
    assert packages == []


def test_codex_accepts_debian_13_with_pinned_valgrind(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    gate = tomllib.loads((bench.paths.REPO / count_gate.GATE_FILE).read_text())
    monkeypatch.setenv("IGNITE_MACHINE", "cloud-test")
    monkeypatch.setenv("VELLUM_CODEX_HOME", str(tmp_path))
    monkeypatch.setenv("CARGO_HOME", str(tmp_path))
    monkeypatch.setattr(calibration.sys, "platform", "linux")
    monkeypatch.setattr(
        calibration.platform,
        "freedesktop_os_release",
        lambda: {"ID": "debian", "VERSION_ID": "13"},
    )
    monkeypatch.setattr(
        cloud_count_setup.platform,
        "freedesktop_os_release",
        lambda: {"ID": "debian", "VERSION_ID": "13"},
    )
    monkeypatch.setattr(cloud_count_setup.platform, "machine", lambda: "x86_64")
    profile = calibration.registered(gate["profile"], gate["fixture"])
    assert profile.packages == {"valgrind": "1:3.24.0-3"}
    assert profile.sharer_runtime == {
        "guest": "debian 13",
        "valgrind": "valgrind-3.24.0",
    }

    (tmp_path / "valgrind").mkdir()
    (tmp_path / "valgrind/version").write_text("1:3.24.0-3\n")
    (tmp_path / "Cargo.lock").write_text(
        '[[package]]\nname = "gungraun"\nversion = "0.99.1"\n'
        '[[package]]\nname = "gungraun-runner"\nversion = "0.99.1"\n'
    )
    (tmp_path / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.99.1"\n')
    monkeypatch.setattr(
        bench,
        "output",
        lambda *args: (
            ""
            if args[0] == "dpkg-query"
            else (
                "x86_64-unknown-linux-musl\n"
                if args[0] == "rustup"
                else "gungraun-runner 0.99.1\n"
            )
        ),
    )
    monkeypatch.setattr(
        cloud_count_setup.shutil,
        "which",
        lambda _: str(tmp_path / "bin/gungraun-runner"),
    )
    cloud_count_setup.provision(tmp_path, profile)

    live = {
        "backend": "native",
        "guest": "debian 13",
        "arch": "x86_64",
        "valgrind": "valgrind-3.24.0",
        "rustc": profile.runtime["rustc"],
        "gungraun": profile.runtime["gungraun"],
        "dpkg:valgrind": "1:3.24.0-3",
    }
    calibration.require_runtime(profile, live)

    with pytest.raises(calibration.SetupError, match="dpkg:valgrind"):
        calibration.require_runtime(profile, {**live, "dpkg:valgrind": "1:3.24.0-4"})


def test_codex_installs_the_locked_tools_only_when_missing(
    tmp_path: Path, cloud_profile: calibration.Profile, monkeypatch: pytest.MonkeyPatch
) -> None:
    pins = cloud_profile.packages
    assert pins is not None
    installed = {**pins, "valgrind": ""}
    runner = tmp_path / "bin/gungraun-runner"
    commands: list[list[str]] = []
    installed_targets = ""
    monkeypatch.setenv("CARGO_HOME", str(tmp_path))
    monkeypatch.setattr(cloud_count_setup, "installed_version", installed.__getitem__)
    monkeypatch.setattr(cloud_count_setup.shutil, "which", lambda _: None)
    monkeypatch.setattr(cloud_count_setup.os, "geteuid", lambda: 0, raising=False)
    monkeypatch.setattr(cloud_count_setup.os, "access", lambda *_: True)
    monkeypatch.setattr(subprocess, "run", lambda argv, **_: commands.append(argv))
    monkeypatch.setattr(
        bench,
        "output",
        lambda *args: (
            installed_targets if args[0] == "rustup" else "gungraun-runner 0.99.1\n"
        ),
    )
    (tmp_path / "Cargo.lock").write_text(
        '[[package]]\nname = "gungraun"\nversion = "0.99.1"\n'
        '[[package]]\nname = "gungraun-runner"\nversion = "0.99.1"\n'
    )
    (tmp_path / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.99.1"\n')

    cloud_count_setup.provision(tmp_path, cloud_profile)
    helper = cloud_count_setup.PACKAGE_INSTALLER
    assert commands[:2] == [
        [helper, "update"],
        [helper, "install", *(f"{p}={v}" for p, v in pins.items())],
    ]
    assert commands[2] == [
        "rustup",
        "target",
        "add",
        "--toolchain",
        "1.99.1",
        "x86_64-unknown-linux-musl",
    ]
    assert commands[3] == [
        "cargo",
        "+1.99.1",
        "install",
        "--locked",
        "--force",
        "--root",
        str(tmp_path),
        "--version",
        "=0.99.1",
        "gungraun-runner",
    ]

    commands.clear()
    installed.update(pins)
    installed_targets = "x86_64-unknown-linux-gnu\nx86_64-unknown-linux-musl\n"
    monkeypatch.setattr(cloud_count_setup.shutil, "which", lambda _: str(runner))
    cloud_count_setup.provision(tmp_path, cloud_profile)
    assert commands == []

    installed["valgrind"] += ".1"
    with pytest.raises(
        calibration.SetupError, match="incompatible calibration for valgrind"
    ):
        cloud_count_setup.provision(tmp_path, cloud_profile)
    assert commands == []


def test_a_retry_collects_the_running_count_for_only_its_input(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # The guest cannot finish until the adapter sees the retry join it.
    # Buffering until exit or starting two guests would leave both without a verdict.
    release: Path = tmp_path / "joined"
    calls = tmp_path / "guests"
    script = f"""
import sys, time
from pathlib import Path
from vellum_tools import bench, calibration, count_gate

setup = count_gate.CalibratedGate(
    calibration.Profile("verifier", "rev", "fixture", {{}}, {{}}),
    count_gate.Gate("lucca_counts::decide::*", 1000, 1.0),
)
count_gate.load_gate = lambda root: setup
count_gate.measured_commit = lambda root: sys.argv[1]
count_gate.base_share = lambda *_: None

def guest(*args, key, **kwargs):
    with Path("guests").open("a") as log:
        print(key, file=log)
    print("bench-progress: VM queue: next in line", file=sys.stderr)
    deadline = time.monotonic() + 20
    while not Path("joined").exists():
        if time.monotonic() > deadline:
            return 2, ""
        time.sleep(0.01)
    print("bench-progress: VM turn: this run holds the VM", file=sys.stderr)
    print("   Compiling vellum_bench", file=sys.stderr)
    return 0, {run_output(999)!r} if sys.argv[1].endswith("a") else {run_output(1100)!r}

bench.run_count = guest
sys.exit(count_gate.main(["count-gate", *sys.argv[2:]]))
"""
    head = "a" * 40
    monkeypatch.setattr(
        rest,
        "count_gate_command",
        lambda *args: [sys.executable, "-c", script, head, *args],
    )
    monkeypatch.setattr(rest, "trend", lambda *_: None)
    relay: Callable[[progress.CountProgress, str], bool] = progress.CountProgress.relay

    def observe(watch: progress.CountProgress, line: str) -> bool:
        show = relay(watch, line)
        if show and "waiting for count" in line:
            release.touch()
        return show

    monkeypatch.setattr(progress.CountProgress, "relay", observe)

    def verify(name: str, expected: str = "pass") -> None:
        results = tmp_path / name
        rest.run_counts([rest.ROLLOUTS], tmp_path, results)
        verdict = json.loads(results.read_text())
        assert (verdict["check"], verdict["outcome"]) == ("counts:champion", expected)

    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(verify, ["first", "retry"]))
    assert release.exists()
    assert len(calls.read_text().splitlines()) == 1
    verify("collected")
    assert len(calls.read_text().splitlines()) == 1
    head = "a" * 39 + "b"
    verify("different", "fail")
    assert len(set(calls.read_text().splitlines())) == 2


def test_candidates_collect_a_stored_base_once(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo: Path = tmp_path / "repo"
    engine: Path = repo / "engine"
    engine.mkdir(parents=True)
    git(repo, "init", "-q")

    def revise(path: str) -> str:
        (engine / path).write_text("changed")
        git(repo, "add", "engine")
        git(repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", path)
        return git(repo, "rev-parse", "HEAD")

    base: str = revise("benchmark.rs")
    monkeypatch.setattr(bench.paths, "REPO", repo)
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    monkeypatch.setattr(count_relative, "started_from", lambda: base)
    monkeypatch.setattr(count_gate, "report_drift", lambda *_: None)

    queries: list[str] = []

    def read_stored(key: str) -> str:
        queries.append(key)
        return run_output(1000)

    monkeypatch.setattr(bench, "read_stored", read_stored)
    gate = count_gate.Gate(GATE.benchmark, 980, 1.0)
    setup = count_gate.CalibratedGate(
        calibration.Profile("verifier", "rev", "fixture", {}, {}), gate
    )
    assert count_gate.compare_base(setup, "candidate-a", run_output(1005)) == 0
    assert count_gate.compare_base(setup, "candidate-b", run_output(1020)) == 1
    assert len(queries) == 1

    base = revise("corpus.json")
    assert count_gate.compare_base(setup, "candidate-c", run_output(1005)) == 0
    base = revise("benchmark-extra.rs")
    assert count_gate.compare_base(setup, "candidate-d", run_output(1005)) == 0
    recalibrated = count_gate.CalibratedGate(
        calibration.Profile("verifier", "new-rev", "fixture", {}, {}), gate
    )
    assert count_gate.compare_base(recalibrated, "candidate-e", run_output(1005)) == 0
    assert len(queries) == len(set(queries)) == 4


@pytest.mark.parametrize(("measured", "verdict"), [(1005, 0), (1020, 1)])
@pytest.mark.parametrize("cached_base", [True, False])
def test_native_count_reuses_candidate_before_preparing_the_checkout(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    native: None,
    measured: int,
    verdict: int,
    cached_base: bool,
) -> None:
    repo: Path = tmp_path / "candidate"
    base_tree: vm_host.Commit = vm_host.Commit("base")
    stored: Path = tmp_path / "bench-counts"
    stored.mkdir()
    (stored / "candidate").write_text(run_output(measured))
    if cached_base:
        (stored / "base").write_text(run_output(1000))
    monkeypatch.setenv("HOME", str(tmp_path))
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    monkeypatch.setattr(bench.paths, "REPO", repo)
    setup = count_gate.CalibratedGate(
        calibration.Profile("verifier", "rev", "fixture", {}, {}),
        count_gate.Gate(GATE.benchmark, 980, 1.0),
    )
    monkeypatch.setattr(count_gate, "load_gate", lambda _: setup)
    monkeypatch.setattr(count_gate, "count_key", lambda commit, _: commit)
    monkeypatch.setattr(count_gate, "measured_commit", lambda root: root.name)
    monkeypatch.setattr(count_gate, "report_drift", lambda *_: None)
    monkeypatch.setattr(count_relative, "started_from", lambda: "base")
    preparations: list[object] = []

    def run_count(
        *args: object, root: object, key: str, **kwargs: object
    ) -> tuple[int, str]:
        preparations.append(root)
        assert key == ("base" if root == base_tree else "candidate")
        return 0, (stored / key).read_text() if root == repo else run_output(1000)

    monkeypatch.setattr(bench, "run_count", run_count)

    assert count_gate.count_gate(gate_args()) == verdict
    assert preparations == ([] if cached_base else [base_tree])


def test_a_failed_guest_cannot_publish_partial_output(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    setup = count_gate.CalibratedGate(
        calibration.Profile("verifier", "rev", "fixture", {}, {}), GATE
    )
    monkeypatch.setattr(count_gate, "measured_commit", lambda _: "a" * 40)
    replies = iter([(2, run_output(999)), (0, run_output(1002))])
    monkeypatch.setattr(bench, "run_count", lambda *args, **kwargs: next(replies))
    assert count_gate.measure(setup, "a" * 40)[0] == 2
    assert count_gate.measure(setup, "a" * 40) == (0, run_output(1002), True)


def test_each_finished_benchmark_is_an_advance(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    if sys.platform == "win32":
        pytest.skip("the benchmark script needs a local Unix shell")
    shell = "set -euo pipefail\n"
    if sys.platform == "darwin":
        # The Linux benchmark guest has nproc. macOS needs a stand-in for this one-job run.
        shell += "nproc() { echo 1; }\n"
    fake = tmp_path / "bench"
    fake.write_text("#!/bin/sh\nexit 0\n")
    fake.chmod(0o755)
    files = ("lucca_counts",)
    built = "\n".join(
        json.dumps(
            {
                "reason": "compiler-artifact",
                "target": {"name": file},
                "executable": str(fake),
            }
        )
        for file in files
    )
    monkeypatch.setattr(
        count_gate,
        "parallel_gate_build",
        lambda *_: ["python3", "-c", f"print({built!r})"],
    )
    said = tmp_path / "progress"
    monkeypatch.setenv(progress.ENV, str(said))
    monkeypatch.setenv("GUNGRAUN_HOME", str(tmp_path / "gungraun"))
    body = count_gate.parallel_gate_body(GATE, 1)
    done = progress.run(["bash", "-c", shell + body], cwd=None, stdout=None)
    assert done.returncode == 0
    total = len(count_gate.TRACKED) + 1
    assert said.read_text().splitlines() == [
        "build: checking benchmark binaries with Cargo",
        "count: running benchmarks",
    ] + [f"count: {n} of {total} benchmarks finished" for n in range(1, total + 1)] + [
        "measurement finished"
    ]


def test_calibrated_counts_reuse_only_unchanged_workloads(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    if sys.platform == "win32":
        pytest.skip("the benchmark script needs a local Unix shell")
    corpus = tmp_path / "crates/vellum_bench/corpus"
    legacy: Path = corpus / "lucca/deck-a--deck-a.json"
    legacy.parent.mkdir(parents=True)
    legacy.write_text(run_output(1000) + "\n")
    dandan: Path = corpus / "dandan.json"
    tracked = count_gate.TRACKED["champion-dandan"]

    steps = '\n{"pairing":"dandan","steps":10}\n'
    dandan.write_text(summary(tracked, 100) + steps)
    four = count_gate.TRACKED["champion-commander"]
    commander: Path = corpus / "commander.json"
    commander.write_text(summary(four, 300) + '\n{"pairing":"commander","steps":10}\n')
    build_input = tmp_path / "bench-source"
    build_input.write_text("""\
#!/bin/bash
case "${!#}" in
  *::decide::*) file=lucca/deck-a--deck-a.json ;;
  *::commander::*) file=commander.json ;;
  *) file=dandan.json ;;
esac
echo "$file" >>"$HOME/calls"
input="crates/vellum_bench/corpus/$file"
arg="${@: -2:1}"
sed -n '/^{"pairing"/p' "$input" >>"${arg#--envs=LUCCA_STEPS=}"
sed '/^{"pairing"/d' "$input"
""")
    build_input.chmod(0o755)
    built = json.dumps(
        {
            "reason": "compiler-artifact",
            "target": {"name": "lucca_counts"},
            "executable": str(tmp_path / "bench"),
        }
    )
    (tmp_path / "sitecustomize.py").write_text("""\
import hashlib
from pathlib import Path

file_digest = hashlib.file_digest

def trace_digest(stream, algorithm):
    with (Path.home() / "preparation").open("a") as trace:
        print("hash", Path(stream.name).name, file=trace)
    return file_digest(stream, algorithm)

hashlib.file_digest = trace_digest
""")
    monkeypatch.setenv("PYTHONPATH", str(tmp_path), prepend=os.pathsep)
    monkeypatch.setenv("HOME", str(tmp_path))
    monkeypatch.setenv("GUNGRAUN_HOME", str(tmp_path / "gungraun"))
    shell: str = f"""
cargo() {{
    printf 'cargo %s\\n' "$*" >>"$HOME/preparation"
    cp "$HOME/bench-source" "$HOME/bench"
    printf '%s\\n' '{built}'
}}
nproc() {{ echo 1; }}
rustc() {{ echo "$FIXTURE_RUSTC"; }}
valgrind() {{ echo valgrind; }}
gungraun-runner() {{ echo gungraun-runner; }}
"""
    monkeypatch.setenv("FIXTURE_RUSTC", "rustc 1")
    calls: Path = tmp_path / "calls"
    preparation: Path = tmp_path / "preparation"

    def run(scope: str) -> tuple[count_relative.Counts, list[str]]:
        calls.write_text("")
        preparation.write_text("")
        body = count_gate.parallel_gate_body(GATE, 1, workload_scope=scope)
        result = progress.run(
            ["bash", "-c", shell + body], cwd=str(tmp_path), stdout=subprocess.PIPE
        )
        assert result.returncode == 0
        build, *hashes = preparation.read_text().splitlines()
        assert build.startswith("cargo bench ")
        assert build.count("--bench lucca_counts") == 1
        read = [commander.name, dandan.name, legacy.name]
        assert sorted(hashes) == (
            ["hash bench", *(f"hash {name}" for name in read)] if scope else []
        )
        return counts(result.stdout), calls.read_text().splitlines()

    every = ["lucca/" + legacy.name, dandan.name, commander.name]
    assert run("profile") == (
        count_relative.Counts(
            1000, {"champion-dandan": 100, "champion-commander": 300}, {"deck-a": 10.0}
        ),
        every,
    )
    dandan.write_text(summary(tracked, 200) + steps)
    after, reran = run("profile")
    assert reran == ["dandan.json"]
    assert run("") == (after, every)
    assert after == count_relative.Counts(
        1000, {"champion-dandan": 200, "champion-commander": 300}, {"deck-a": 10.0}
    )
    assert run("profile") == (after, [])
    for saved in (tmp_path / "bench-workload-counts").glob("*.out"):
        if count_gate.counted(saved.read_text(), tracked) == 200:
            saved.unlink()
    assert run("profile") == (after, [dandan.name])
    build_input.write_text(build_input.read_text() + "# changed executable\n")
    assert run("profile") == (after, every)
    monkeypatch.setenv("FIXTURE_RUSTC", "rustc 2")
    assert run("profile") == (after, every)
    assert run("other profile") == (after, every)
