import argparse
import base64
import json
import os
import shlex
import shutil
import signal
import subprocess
import sys
import tarfile
import time
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any

import pytest

from vellum_tools import bench, calibration, count_gate, progress, vm_host, vm_lock
from vellum_tools.ignite import rest

TOP = """Processes: 812 total
CPU usage: 15.0% user, 16.28% sys, 68.71% idle
Processes: 812 total
CPU usage: 2.1% user, 3.4% sys, 94.5% idle
"""

PMSET = """System-wide power settings:
Currently in use:
 standby              1
 powernap             1
 powermode            2
"""


@pytest.fixture(autouse=True)
def counts_in_a_vm(monkeypatch: pytest.MonkeyPatch) -> None:
    """These tests describe the Lima and WSL paths, also when pytest runs on Linux, where
    counts would otherwise run on the host (`test_count_gate_native.py`)."""
    monkeypatch.setattr(bench.vm_host, "NATIVE", False)
    monkeypatch.delenv(progress.ENV, raising=False)


def plugged_in() -> bench.Machine:
    return bench.Machine(busy_percent=4.0, on_battery=False, low_power=False)


def test_busy_comes_from_the_last_sample() -> None:
    assert abs(bench.parse_busy(TOP) - 5.5) < 1e-9
    assert bench.parse_busy("") == 100.0


def test_power_settings() -> None:
    assert not bench.parse_low_power(PMSET)  # 2 is High Power
    assert bench.parse_low_power(PMSET.replace("powermode            2", "powermode 1"))
    assert bench.parse_low_power(" lowpowermode         1\n")
    assert bench.parse_battery("Now drawing from 'Battery Power'\n")
    assert not bench.parse_battery("Now drawing from 'AC Power'\n")


def test_throttling() -> None:
    assert not bench.parse_throttled(
        "Note: No thermal warning level has been recorded\n"
    )
    assert bench.parse_throttled("Thermal Warning Level = 2\nCPU_Speed_Limit = 80\n")
    assert not bench.parse_throttled("CPU_Speed_Limit = 100\n")


def test_load_alone_is_no_reason_to_refuse() -> None:
    assert bench.problems(plugged_in()) == []
    busy = bench.Machine(
        busy_percent=95.0,
        on_battery=False,
        low_power=False,
        builds=["rustc"],
        busiest=["84.8 ruby"],
    )
    assert bench.problems(busy) == []
    said = bench.load(busy)
    assert "95%" in said and "84.8 ruby" in said and "rustc" in said


def test_each_slowed_cpu_is_reported() -> None:
    slowed = bench.Machine(
        busy_percent=30.0,
        on_battery=True,
        low_power=True,
        throttled=["CPU_Speed_Limit = 80"],
    )
    assert len(bench.problems(slowed)) == 3


def test_cargo_flags_go_before_the_harness_arguments() -> None:
    assert bench.cargo_bench(["--bench", "x", "--", "--quick"], "--no-run") == [
        "cargo",
        "bench",
        "--locked",
        "-p",
        "vellum_bench",
        "--no-run",
        "--bench",
        "x",
        "--",
        "--quick",
    ]


def test_benchmarks_build_their_package_alone_unless_told_otherwise() -> None:
    # From the whole workspace, test-only features such as `coverage` would be built in.
    assert bench.cargo_bench(["--bench", "x"])[3:5] == ["-p", "vellum_bench"]
    assert "vellum_bench" not in bench.cargo_bench(["-p", "other", "--bench", "x"])
    assert "vellum_bench" not in bench.cargo_bench(["--package=other"])
    # A harness argument named -p isn't cargo's.
    assert bench.cargo_bench(["--", "-p", "x"])[3:5] == ["-p", "vellum_bench"]


def test_timing_builds_the_search_profile_unless_told_otherwise() -> None:
    assert bench.timing_build(["--bench", "x", "--", "--quick"]) == (
        ["--profile", "search"],
        {"RUSTFLAGS": bench.SEARCH_CPU},
    )
    assert bench.timing_build(["--profile", "bench"]) == ([], {})
    assert bench.timing_build(["--profile=release", "--bench", "x"]) == ([], {})
    # A harness argument named --profile isn't cargo's.
    assert bench.timing_build(["--", "--profile", "x"])[0] == ["--profile", "search"]


def test_runner_version_comes_from_the_lockfile() -> None:
    lock = '[[package]]\nname = "gungraun"\nversion = "0.20.0"\n'
    assert bench.locked_version(lock, "gungraun") == "0.20.0"
    assert bench.locked_version(lock, "gungraun-runner") is None


def test_counting_holds_the_vm_lock_and_dirs_of_its_own() -> None:
    script = bench.count_script(
        "provision\n", ["cargo", "bench"], "by-1", "/repo/.worktrees/by-1", ["by-1"]
    )
    lock, count = script.index("flock -w 300 9"), script.index("cargo bench")
    assert lock < script.index("provision") < script.index("cargo clean") < count
    assert (
        "CARGO_TARGET_DIR=$HOME/targets/by-1 CARGO_BUILD_BUILD_DIR=$HOME/targets/by-1"
        " GUNGRAUN_HOME=$HOME/gungraun/by-1 " in script
    )


def run_count(
    home: Path,
    bash: str,
    name: str,
    checkout: str,
    live: list[str],
    *,
    host_free_kib: int | None = None,
    stub_extra: str = "",
) -> list[str]:
    """Runs the VM script on this machine with stub `flock` and `cargo` that log their
    arguments, returning the cargo calls."""
    (home / "cargo.log").write_text("")
    script = bench.count_script(
        "", ["cargo", "bench"], name, checkout, live, host_free_kib=host_free_kib
    )
    stub = """\
export HOME="$PWD"
flock() { return 0; }
cargo() { echo "$*" >>"$HOME/cargo.log"; }
""" + stub_extra
    subprocess.run([bash, "-c", stub + script], cwd=home, check=True)
    return (home / "cargo.log").read_text().splitlines()


def test_target_dirs_rebuild_for_a_new_checkout_and_go_with_their_worktree(
    tmp_path: Path, bash_executable: str
) -> None:
    gate = bench.GATE_NAME
    (tmp_path / "targets" / gate / "release").mkdir(parents=True)
    (tmp_path / "targets" / "gone").mkdir()
    (tmp_path / "gungraun" / "gone").mkdir(parents=True)

    calls = run_count(tmp_path, bash_executable, gate, "/repo/a", ["a"])
    assert calls[0].startswith("clean ") and "--profile bench" in calls[0]
    assert run_count(tmp_path, bash_executable, gate, "/repo/a", ["a"]) == ["bench"]
    assert run_count(tmp_path, bash_executable, gate, "/repo/b", ["a", "b"])[
        0
    ].startswith("clean ")
    assert not (tmp_path / "targets" / "gone").exists()
    assert not (tmp_path / "gungraun" / "gone").exists()

    # A worktree's first run copies the gate's warm dir, then rebuilds its own code.
    calls = run_count(
        tmp_path,
        bash_executable,
        "a",
        "/repo/a",
        ["a"],
        stub_extra=(
            'df() { printf "Filesystem 1024-blocks Used Available Capacity Mounted\n'
            'fs 1 1 20000000 1%% /\n"; }\n'
        ),
    )
    assert calls[0].startswith("clean ")
    assert (tmp_path / "targets" / "a" / "release").is_dir()
    assert run_count(tmp_path, bash_executable, "a", "/repo/a", ["a"]) == ["bench"]
    assert sorted(p.name for p in (tmp_path / "targets").iterdir()) == ["a", gate]


def test_count_keeps_at_most_one_other_tree_target_by_stamp_mtime(
    tmp_path: Path, bash_executable: str
) -> None:
    gate = bench.GATE_NAME
    (tmp_path / "targets" / gate / "release").mkdir(parents=True)
    stamp_name = bench.count_owner_stamp(["cargo", "bench"])
    mtimes = {"old": 1000, "mid": 2000, "new": 3000}
    for name, mtime in mtimes.items():
        target = tmp_path / "targets" / name
        target.mkdir(parents=True)
        stamp = target / stamp_name
        stamp.write_text(f"/repo/{name}\n")
        os.utime(stamp, (mtime, mtime))
        (tmp_path / "gungraun" / name).mkdir(parents=True)

    calls = run_count(
        tmp_path,
        bash_executable,
        "cur",
        "/repo/cur",
        ["old", "mid", "new", "cur"],
        stub_extra='du() { printf "1024\\t%s\\n" "$2"; }\ndf() { printf "Filesystem 1024-blocks Used Available Capacity Mounted\\nfs 1 1 20000000 1%% /\\n"; }\n',
    )
    assert "bench" in calls
    assert sorted(p.name for p in (tmp_path / "targets").iterdir()) == [
        gate,
        "cur",
        "new",
    ]
    assert (tmp_path / "targets" / "new").is_dir()
    assert not (tmp_path / "targets" / "old").exists()
    assert not (tmp_path / "targets" / "mid").exists()
    assert not (tmp_path / "gungraun" / "old").exists()
    assert not (tmp_path / "gungraun" / "mid").exists()

    # Running a count on an existing tree touches its owner stamp.
    os.utime(tmp_path / "targets" / "new" / stamp_name, (1500, 1500))
    assert (tmp_path / "targets" / "new" / stamp_name).stat().st_mtime == 1500
    assert run_count(tmp_path, bash_executable, "new", "/repo/new", ["new", "cur"]) == [
        "bench"
    ]
    assert (tmp_path / "targets" / "new" / stamp_name).stat().st_mtime > 1500


def test_count_skips_copy_on_low_guest_space_and_keeps_gate(
    tmp_path: Path, bash_executable: str
) -> None:
    gate = bench.GATE_NAME
    (tmp_path / "targets" / gate / "release").mkdir(parents=True)
    (tmp_path / "targets" / "other").mkdir(parents=True)
    (tmp_path / "gungraun" / "other").mkdir(parents=True)
    stub = (
        'du() { printf "13000000\\t%s\\n" "$2"; }\n'
        'df() { printf "Filesystem 1024-blocks Used Available Capacity Mounted\\nfs 1 1 15000000 90%% /\\n"; }\n'
    )
    calls = run_count(
        tmp_path, bash_executable, "cur", "/repo/cur", ["other", "cur"], stub_extra=stub
    )
    assert "bench" in calls
    assert (tmp_path / "targets" / gate / "release").is_dir()
    assert not (tmp_path / "targets" / "other").exists()
    assert not (tmp_path / "gungraun" / "other").exists()
    assert not (tmp_path / "targets" / "cur" / "release").exists()


def test_count_skips_copy_on_low_host_space_and_trims_guest(
    tmp_path: Path, bash_executable: str
) -> None:
    gate = bench.GATE_NAME
    (tmp_path / "targets" / gate / "release").mkdir(parents=True)
    (tmp_path / "targets" / "other").mkdir(parents=True)
    (tmp_path / "gungraun" / "other").mkdir(parents=True)
    (tmp_path / "sudo.log").write_text("")
    stub = (
        'du() { printf "13000000\\t%s\\n" "$2"; }\n'
        'df() { printf "Filesystem 1024-blocks Used Available Capacity Mounted\\nfs 1 1 50000000 20%% /\\n"; }\n'
        'sudo() { echo "$*" >>"$HOME/sudo.log"; }\n'
    )
    calls = run_count(
        tmp_path,
        bash_executable,
        "cur",
        "/repo/cur",
        ["other", "cur"],
        host_free_kib=15_000_000,
        stub_extra=stub,
    )
    assert "bench" in calls
    assert (tmp_path / "targets" / gate / "release").is_dir()
    assert not (tmp_path / "targets" / "other").exists()
    assert not (tmp_path / "targets" / "cur" / "release").exists()
    assert (tmp_path / "sudo.log").read_text().splitlines() == ["fstrim /"]


def test_count_copies_after_removing_other_tree_frees_guest_space(
    tmp_path: Path, bash_executable: str
) -> None:
    gate = bench.GATE_NAME
    (tmp_path / "targets" / gate / "release").mkdir(parents=True)
    (tmp_path / "targets" / "other").mkdir(parents=True)
    stub = (
        'du() { printf "13000000\\t%s\\n" "$2"; }\n'
        'df() { printf "Filesystem 1024-blocks Used Available Capacity Mounted\\n";'
        ' if [ -d "$HOME/targets/other" ]; then'
        ' printf "fs 1 1 15000000 90%% /\\n";'
        ' else printf "fs 1 1 30000000 50%% /\\n"; fi; }\n'
    )
    calls = run_count(
        tmp_path, bash_executable, "cur", "/repo/cur", ["other", "cur"], stub_extra=stub
    )
    assert "bench" in calls
    assert not (tmp_path / "targets" / "other").exists()
    assert (tmp_path / "targets" / "cur" / "release").is_dir()


def test_lima_free_kib_uses_disk_usage_of_lima_home(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    missing = tmp_path / "no-such-lima" / "nested"
    monkeypatch.setenv("LIMA_HOME", str(missing))
    seen: list[Path] = []

    class Usage:
        free = 4096 * 1024

    def fake_usage(path: Path) -> Usage:
        seen.append(path)
        return Usage()

    monkeypatch.setattr(bench.vm_host.shutil, "disk_usage", fake_usage)
    assert bench.vm_host.lima_free_kib() == 4096
    assert seen == [tmp_path]


def test_native_owner_hint_matches_the_stamp_written_by_cargo(
    tmp_path: Path, bash_executable: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv("HOME", str(tmp_path))
    name = bench.GATE_NAME
    root = tmp_path / "checkout"
    cargo = ["cargo", "bench"]
    assert not bench.native_count_owns_target(cargo, name, root)
    run_count(tmp_path, bash_executable, name, str(root), [])
    assert bench.native_count_owns_target(cargo, name, root)
    assert not bench.native_count_owns_target(cargo, name, root / "other")
    assert not bench.native_count_owns_target(cargo + ["--profile", "dev"], name, root)
    assert not bench.native_count_owns_target(cargo + ["--target", "other"], name, root)


def test_a_new_owner_cleans_the_profile_it_builds() -> None:
    def clean(cargo: list[str]) -> str:
        script = bench.count_script("", cargo, "by-1", "/repo", [])
        return next(line for line in script.splitlines() if "cargo clean" in line)

    assert "--profile bench " in clean(["cargo", "bench", "--", "--profile", "x"])
    assert "--profile search " in clean(["cargo", "bench", "--profile", "search"])
    assert "--profile dev " in clean(["cargo", "bench", "--profile=dev"])


def test_count_benchmarks_pass_the_musl_target_and_clean_it() -> None:
    assert bench.count_target("x86_64") == "x86_64-unknown-linux-musl"
    assert bench.count_target("AMD64") == "x86_64-unknown-linux-musl"
    assert bench.count_target("aarch64") == "aarch64-unknown-linux-musl"
    assert bench.count_target("arm64") == "aarch64-unknown-linux-musl"
    cmd = bench.cargo_count_bench(["--bench", "lucca_counts"])
    assert bench.named_target(cmd) == bench.count_target()
    custom = bench.cargo_count_bench(
        ["--target", "aarch64-unknown-linux-musl", "--bench", "lucca_counts"]
    )
    assert custom.count("--target") == 1
    # The build must not compile the card files that no deck plays.
    decks = 'target.aarch64-unknown-linux-musl.rustflags=["--cfg=deck_cards"]'
    assert custom[custom.index("--config") + 1] == decks
    script = bench.count_script("", custom, "by-1", "/repo", [])
    clean = next(line for line in script.splitlines() if "cargo clean" in line)
    assert "--target aarch64-unknown-linux-musl" in clean
    assert ".vellum-checkout.aarch64-unknown-linux-musl.bench" in script


GATE = count_gate.Gate("lucca_counts::decide::*", 1_000_000, 1.0)


def test_the_local_gate_uses_only_its_calibration(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    gate = tmp_path / count_gate.GATE_FILE
    gate.parent.mkdir(parents=True)
    profile = """
fixture = "test-decks/v1"
benchmark = "rollouts_counts::group::rollouts::corpus"
tolerance_percent = 1.0
[profile.windows]
revision = "ffffffffffffffffffffffffffffffffffffffff"
fixture = "test-decks/v1"
runtime = { backend = "wsl", rustc = "1" }
limits = { instructions = 100 }
[profile.mac]
revision = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
fixture = "test-decks/v1"
runtime = { backend = "lima", rustc = "1" }
limits = { instructions = 110 }
"""
    gate.write_text(profile)
    digests: set[str] = set()
    for verifier, backend, bar in [("windows", "wsl", 100), ("mac", "lima", 110)]:
        monkeypatch.setenv("IGNITE_MACHINE", verifier)
        monkeypatch.setattr(
            count_gate,
            "observe_runtime",
            lambda root: {"backend": backend, "rustc": "1"},
        )
        setup = count_gate.load_gate(tmp_path)
        assert setup.rollout.instructions == bar
        assert count_gate.judge(setup.rollout, 110)[0] == (verifier == "mac")
        digests.add(setup.profile.digest)
    assert len(digests) == 2

    monkeypatch.setenv("IGNITE_MACHINE", "another-mac")
    with pytest.raises(
        calibration.SetupError, match="no calibration for verifier another-mac"
    ):
        count_gate.load_gate(tmp_path)
    monkeypatch.setenv("IGNITE_MACHINE", "windows")
    with pytest.raises(
        calibration.SetupError, match="incompatible calibration.*backend"
    ):
        count_gate.load_gate(tmp_path)
    monkeypatch.setenv("IGNITE_MACHINE", "mac")
    monkeypatch.setattr(
        count_gate, "observe_runtime", lambda root: {"backend": "lima", "rustc": "2"}
    )
    with pytest.raises(calibration.SetupError, match="incompatible calibration.*rustc"):
        count_gate.load_gate(tmp_path)
    monkeypatch.setenv("IGNITE_MACHINE", "windows")
    monkeypatch.setattr(
        count_gate, "observe_runtime", lambda root: {"backend": "wsl", "rustc": "1"}
    )


def test_the_calibrated_gate_builds_once_then_measures_in_order(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    def count(
        cargo: list[str], name: str, *, body: str, key: str | None
    ) -> tuple[int, str]:
        assert name == bench.GATE_NAME and key is None
        assert cargo[cargo.index("-p") + 1] == "vellum_bench"
        assert (
            body.count("cargo bench") == 1
            and f"count_jobs={bench.count_jobs()}" in body
        )
        assert (
            body.index("build:")
            < body.index(shlex.join(cargo))
            < body.index("count:")
            < body.index(shlex.quote(GATE.benchmark))
            < body.index("lucca_counts::dandan::shared_deck::forgetful_fish")
        )
        return 0, "measured"

    monkeypatch.setattr(bench, "run_count", count)
    assert count_gate.measure(calibrated(), None) == (0, "measured", False)
    assert "dandan" not in (bench.paths.REPO / count_gate.GATE_FILE).read_text().lower()


def summary(module_path: str, ir: int) -> str:
    metrics = {"Ir": {"values": {"new": ir}}}
    profile = {"tool": "Callgrind", "data": {"total": {"metrics": metrics}}}
    return json.dumps(
        {"module_path": module_path, "id": "corpus", "profiles": [profile]}
    )


def test_the_count_comes_from_the_gated_benchmark_summary() -> None:
    out = "\n".join(
        [
            "provisioning noise",
            summary("lucca_counts::profile::rollouts", 5),
            "{not json",
            summary("lucca_counts::decide::pairing", 1_004_000),
        ]
    )
    # The id of `summary` is `corpus`; the gate sums the `decide` group alone.
    assert count_gate.champion_total(out) == 1_004_000
    assert count_gate.champion_total("nothing here\n") is None


def test_a_rise_past_the_tolerance_fails_and_a_drop_asks_for_a_lower_bar() -> None:
    assert count_gate.judge(GATE, 1_010_000)[0]  # exactly at the tolerance
    ok, message = count_gate.judge(GATE, 1_010_001)
    assert not ok and "count-gate.toml" in message
    ok, message = count_gate.judge(GATE, 980_000)
    assert ok and "lower" in message
    ok, message = count_gate.judge(GATE, 995_000)
    assert ok and "lower" not in message


def test_count_jobs_uses_grant_on_windows_and_caps_lima(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(bench.system, "WINDOWS", True)
    monkeypatch.setenv("IGNITE_CORES", "6")
    assert bench.count_jobs() == 6
    monkeypatch.delenv("IGNITE_CORES", raising=False)
    assert bench.count_jobs() == 4
    monkeypatch.setattr(bench.system, "WINDOWS", False)
    monkeypatch.setenv("IGNITE_CORES", "6")
    assert bench.count_jobs() == 2
    monkeypatch.setenv("IGNITE_CORES", "1")
    assert bench.count_jobs() == 1


def test_parallel_gate_body_builds_one_program_and_counts_in_parallel() -> None:
    body = count_gate.parallel_gate_body(GATE, jobs=6)
    assert "--bench lucca_counts --no-run" in body
    assert (
        'run champion-dandan "$champion_dandan_bin" --bench --output-format=json'
        in body
    )
    assert "lucca_steps" not in body
    assert "--cache-sim=no" in body and '"--parallel=$count_jobs"' in body
    assert "lucca_counts::dandan::shared_deck::forgetful_fish" in body
    assert "count_jobs=6" in body
    assert "lucca_counts::decide::*" in body


def test_parallel_gate_reports_cargo_compiler_errors(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    message = json.dumps(
        {"reason": "compiler-message", "message": {"rendered": "error: broken build\n"}}
    )
    monkeypatch.setattr(
        count_gate,
        "parallel_gate_build",
        lambda *_: ["python3", "-c", f"print({message!r}); exit(1)"],
    )
    result = subprocess.run(
        [
            "bash",
            "-euo",
            "pipefail",
            "-c",
            count_gate.parallel_gate_body(GATE, 1),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "error: broken build" in result.stderr


def test_streamed_runs_share_owner_across_worktrees(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    owners: list[str] = []
    for name in ("landing-1", "landing-2"):
        tree = tmp_path / name
        (tree / "engine").mkdir(parents=True)
        (tree / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "stable"\n')
        (tree / "Cargo.lock").write_text(
            '[[package]]\nname = "gungraun"\nversion = "0.20.0"\n'
        )
        monkeypatch.setattr(bench.paths, "REPO", tree)
        monkeypatch.setattr(bench.paths, "ENGINE", tree / "engine")
        monkeypatch.setattr(
            bench.paths, "worktree_names", lambda: ["landing-1", "landing-2"]
        )
        monkeypatch.setattr(bench.system, "WINDOWS", True)

        def capture(
            cmd: list[str], *_a: object, **_kw: object
        ) -> subprocess.CompletedProcess[str]:
            script = base64.b64decode(cmd[-1].split("echo ")[1].split()[0]).decode()
            line = next(
                t for t in script.splitlines() if bench.VM_OWNER in t and "printf" in t
            )
            owners.append(line)
            return subprocess.CompletedProcess[str](cmd, 0, "", "")

        monkeypatch.setattr(bench.vm_host, "run_with_sources", capture)
        assert bench.run_count(["cargo", "bench"], bench.GATE_NAME)[0] == 0
    assert len(owners) == 2 and owners[0] == owners[1]
    assert "streamed" in owners[0] and "landing-1" not in owners[0]


def test_a_run_someone_waits_for_goes_before_a_background_run() -> None:
    """`test_low_priority_runs_go_last_and_in_their_own_order` plays this with real locks where
    there is a `flock` (macOS has none); this pins the protocol everywhere: a waited-for run holds the turn lock shared before it waits for the VM, and a
    background run takes the VM only while it can hold the turn lock alone, then lets it go.
    """
    waited = vm_lock.locked("work", background=False)
    assert (
        waited.index("flock -s 8") < waited.index("flock -n 9") < waited.index("work")
    )
    assert "flock -w 300 9" in waited
    assert vm_lock.VM_TURN in waited and vm_lock.VM_LOCK in waited
    swept = vm_lock.locked("work", background=True)
    loop = swept[swept.index("while :") : swept.rindex("done")]
    assert (
        loop.index("flock -n -x 8")
        < loop.index("flock -n 9")
        < loop.index("flock -u 8")
    )
    assert "flock -s" not in swept and swept.endswith("work")


needs_flock: pytest.MarkDecorator = pytest.mark.skipif(
    shutil.which("flock") is None, reason="macOS and Git for Windows have no flock"
)


class Runs:
    """Runs of [`vm_lock.locked`] on this machine, whose first run holds the lock until
    `release`. Each writes its name to a log when its turn comes."""

    def __init__(self, home: Path) -> None:
        self.home = home
        self.live: dict[str, subprocess.Popen[bytes]] = {}
        self.start("holder", hold=True)
        self.until(lambda: self.order() == ["holder"])

    def start(self, name: str, *, background: bool = False, hold: bool = False) -> None:
        work = f'echo {name} >>"$HOME/order"\n'
        if hold:
            work += 'until [ -e "$HOME/go" ]; do sleep 5; done\n'
        script = vm_lock.locked(work, background=background, holder=name)
        quick = "sleep() { command sleep 0.02; }\n"
        with (self.home / f"{name}.err").open("wb") as said:
            self.live[name] = subprocess.Popen(
                ["bash", "-c", quick + script],
                env={**os.environ, "HOME": str(self.home)},
                stderr=said,
                start_new_session=True,
            )

    def steps(self, name: str) -> list[str]:
        """The progress the run `name` has reported."""
        said = (self.home / f"{name}.err").read_text().splitlines()
        return [step for line in said if (step := progress.step(line))]

    def cancel(self, name: str) -> None:
        """Stops a run and everything it started."""
        os.killpg(self.live[name].pid, signal.SIGKILL)

    def wait_in_line(self, name: str, queue: str = "waited-for") -> None:
        """Starts a run and returns once it has its place in `queue`."""
        folder = self.home / "bench-queue" / queue
        before = self.places(folder)
        self.start(name, background=queue == "low-priority")
        self.until(lambda: len(self.places(folder)) > len(before))

    def places(self, folder: Path) -> list[str]:
        if not folder.is_dir():
            return []
        return [p.name for p in folder.iterdir() if p.name.isdigit()]

    def order(self) -> list[str]:
        log = self.home / "order"
        return log.read_text().split() if log.exists() else []

    def until(self, done: Callable[[], bool]) -> None:
        # The limit only catches a hang.
        for _ in range(6000):
            if done():
                return
            time.sleep(0.01)
        raise AssertionError(f"still waiting; served so far: {self.order()}")

    def release(self) -> list[str]:
        (self.home / "go").touch()
        for run in self.live.values():
            run.wait(timeout=60)
        return self.order()


@needs_flock
def test_waiting_runs_are_served_in_the_order_they_arrived(tmp_path: Path) -> None:
    runs = Runs(tmp_path)
    names = [f"run-{n}" for n in range(12)]
    for name in names:
        runs.wait_in_line(name)
    assert runs.release() == ["holder", *names]
    # Nobody's place is left behind.
    assert runs.places(tmp_path / "bench-queue" / "waited-for") == []


@needs_flock
def test_a_waiting_run_that_is_stopped_holds_nobody_up(tmp_path: Path) -> None:
    runs = Runs(tmp_path)
    for name in ("first", "stopped", "last"):
        runs.wait_in_line(name)
    runs.live["stopped"].kill()
    # Its children hold its open files until they exit, as they do in the VM.
    assert runs.release() == ["holder", "first", "last"]


@needs_flock
def test_low_priority_runs_go_last_and_in_their_own_order(tmp_path: Path) -> None:
    runs = Runs(tmp_path)
    for name in ("low-1", "low-2"):
        runs.wait_in_line(name, "low-priority")
    for name in ("run-1", "run-2"):
        runs.wait_in_line(name)
    assert runs.release() == ["holder", "run-1", "run-2", "low-1", "low-2"]


RUNTIME = {"rustc": "rustc 1", "valgrind": "valgrind-3", "gungraun": "0.20.0"}


@needs_flock
def test_a_queued_run_reports_each_advance_and_then_its_turn(tmp_path: Path) -> None:
    runs = Runs(tmp_path)
    for name in ("first", "second", "last"):
        runs.wait_in_line(name)
    holder = runs.live["holder"].pid
    ahead = (
        "VM queue: {} earlier run(s) still ahead, " + f"held by holder (pid {holder})"
    )
    runs.until(lambda: runs.steps("last") == [ahead.format(2)])
    # A cancelled run leaves the queue, which is an advance for the runs behind it.
    runs.cancel("first")
    runs.until(lambda: runs.steps("last") == [ahead.format(2), ahead.format(1)])
    assert runs.release() == ["holder", "second", "last"]
    steps = runs.steps("last")
    assert steps[-1] == "VM turn: this run holds the VM"
    assert len(steps) == len(set(steps))


def test_only_an_advance_is_progress() -> None:
    """A wedged run repeats that it is still waiting, which must not count as progress."""
    for background in (False, True):
        script = vm_lock.locked("work", background=background)
        repeated = [line for line in script.splitlines() if "still waiting" in line]
        assert all(progress.MARK not in line for line in repeated)
    assert progress.step("bench: still waiting for the VM lock\n") is None
    assert progress.step("bench: still waiting behind an earlier run\n") is None
    assert progress.step("   Compiling vellum_rules v0.1.0\n") == (
        "cargo: Compiling vellum_rules v0.1.0"
    )


def test_the_check_watchdog_sees_a_long_queue_then_a_build(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # The host resets the idle deadline whenever the adapter writes to its log.
    now = 0
    monkeypatch.setattr(progress.time, "monotonic", lambda: now)
    watch = progress.CountProgress()
    waiting = "bench: still waiting for the VM lock"
    assert watch.relay(progress.MARK + "VM queue: next in line")
    for now in range(300, 3601, 300):
        assert watch.relay(waiting)
    assert watch.relay(progress.MARK + "VM turn: this run holds the VM")
    assert watch.relay(progress.MARK + "build: checking benchmark binaries with Cargo")
    now += 600
    assert watch.relay("   Compiling vellum_rules")
    now += 600
    assert watch.relay("   Compiling vellum_bench")
    assert watch.relay(progress.MARK + "count: running benchmarks")
    now += 60
    assert watch.timing() == "bench: queue 3600.0 s, build 1200.0 s, count 60.0 s"

    # A stuck guest sends probes forever. None extends the check's idle deadline.
    last_write = now
    for now in range(now + 30, now + 2500, 30):
        for line in (
            "bench: count request still active",
            progress.MARK + "count: running benchmarks",
            waiting,
        ):
            if watch.relay(line):
                last_write = now
        if now - last_write >= 40 * 60:
            break
    assert now == 3600 + 1200 + 60 + 40 * 60


def test_a_queue_that_never_moves_stops_extending_the_check(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    now = 0
    monkeypatch.setattr(progress.time, "monotonic", lambda: now)
    watch = progress.CountProgress()
    assert watch.relay(progress.MARK + "VM queue: waiting")
    now = progress.QUEUE_REPORT_SECONDS
    assert not watch.relay("bench: still waiting behind an earlier run")


def test_a_commands_advances_reach_the_progress_file(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capfd: pytest.CaptureFixture[str]
) -> None:
    said = tmp_path / "progress"
    monkeypatch.setenv(progress.ENV, str(said))
    fake = (
        "import sys\n"
        "print('counted')\n"
        f"for line in ({progress.MARK + 'queued'!r}, 'bench: still waiting',"
        " '    Finished `bench` profile'):\n"
        "    print(line, file=sys.stderr)\n"
        "sys.exit(3)\n"
    )
    done = progress.run([sys.executable, "-c", fake], cwd=None, stdout=subprocess.PIPE)
    assert (done.returncode, done.stdout) == (3, "counted\n")
    assert said.read_text().splitlines() == [
        "queued",
        "cargo: Finished `bench` profile",
    ]
    assert "bench: still waiting" in capfd.readouterr().err


def calibrated(
    bar: int = 1_000_000, runtime: dict[str, str] = RUNTIME
) -> count_gate.CalibratedGate:
    profile = calibration.Profile("mac", "a" * 40, "fixture", {}, {"instructions": bar})
    gate = count_gate.Gate(GATE.benchmark, bar, 1.0)
    return count_gate.CalibratedGate(profile, gate, runtime)


def test_a_changed_commit_tool_or_calibration_names_another_count() -> None:
    key = count_gate.count_key("c" * 40, calibrated())
    assert key == count_gate.count_key("c" * 40, calibrated())
    another = calibrated()
    another.rollout.benchmark = "another::group::*"
    others = [
        count_gate.count_key("c" * 40, another),
        count_gate.count_key("c" * 12 + "d" * 28, calibrated()),
        count_gate.count_key("c" * 40, calibrated(bar=1_000_001)),
        *(
            count_gate.count_key("c" * 40, calibrated(runtime={**RUNTIME, tool: "2"}))
            for tool in RUNTIME
        ),
    ]
    assert len({key, *others}) == len(others) + 1


def count_once(home: Path, bash: str, key: str, cargo: str) -> tuple[int, str, int]:
    """Runs the VM script for the count `key` with a stub `cargo`: its status and output, and
    how often cargo has run in `home`."""
    script = bench.count_script("", ["cargo", "bench"], "a", "/repo/a", ["a"], key=key)
    stub = f"""\
export HOME="$PWD"
flock() {{ return 0; }}
cargo() {{ [ "$1" = clean ] && return; echo run >>"$HOME/runs"; {cargo}; }}
"""
    done = subprocess.run(
        [bash, "-c", stub + script],
        cwd=home,
        stdout=subprocess.PIPE,
        text=True,
        check=False,
    )
    return done.returncode, done.stdout, len((home / "runs").read_text().split())


def test_a_stored_count_is_reused_and_any_other_key_counts_again(
    tmp_path: Path, bash_executable: str
) -> None:
    def count(key: str, cargo: str) -> tuple[int, str, int]:
        return count_once(tmp_path, bash_executable, key, cargo)

    assert count("one", "echo first") == (0, "first\n", 1)
    assert count("one", "echo second") == (0, "first\n", 1)
    assert count("two", "echo second") == (0, "second\n", 2)
    # A run that fails after printing something stores nothing.
    status, _, runs = count("three", "echo partial; return 3")
    assert status != 0 and runs == 3
    assert count("three", "echo whole") == (0, "whole\n", 4)


def test_a_failed_source_sync_never_runs_or_caches_the_old_build(
    tmp_path: Path, bash_executable: str
) -> None:
    script = vm_lock.reusing("set -e\nfalse\necho stale", "sync")
    done = subprocess.run(
        [bash_executable, "-c", "flock() { return 0; }\n" + script],
        env={**os.environ, "HOME": str(tmp_path)},
        capture_output=True,
    )
    assert done.returncode != 0 and not done.stdout
    assert not (tmp_path / "bench-counts/sync").exists()


@needs_flock
def test_a_run_uses_the_count_that_the_run_ahead_of_it_stored(tmp_path: Path) -> None:
    script = vm_lock.reusing('echo counting >>"$HOME/runs"; sleep 0.2; echo 5\n', "one")
    env = {**os.environ, "HOME": str(tmp_path)}
    runs = [
        subprocess.Popen(
            ["bash", "-c", script], env=env, stdout=subprocess.PIPE, text=True
        )
        for _ in range(3)
    ]
    assert [run.communicate(timeout=60)[0] for run in runs] == ["5\n"] * 3
    assert (tmp_path / "runs").read_text().split() == ["counting"]


def commit_file(repo: Path, text: str) -> str:
    git = ["git", "-C", str(repo), "-c", "user.name=t", "-c", "user.email=t@t"]
    (repo / "file").write_text(text)
    subprocess.run([*git, "add", "file"], check=True)
    commit = [*git, "-c", "commit.gpgsign=false", "commit", "-qm", text]
    subprocess.run(commit, check=True)
    head = subprocess.run(
        [*git, "rev-parse", "HEAD"], check=True, stdout=subprocess.PIPE, text=True
    )
    return head.stdout.strip()


def test_only_a_checkout_without_edits_measures_a_commit(tmp_path: Path) -> None:
    assert count_gate.measured_commit(tmp_path / "missing") is None
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    head = commit_file(tmp_path, "one")
    assert count_gate.measured_commit(tmp_path) == head
    (tmp_path / "file").write_text("edited")
    assert count_gate.measured_commit(tmp_path) is None
    (tmp_path / "file").write_text("one")
    # The VM receives new files too.
    (tmp_path / "new").touch()
    assert count_gate.measured_commit(tmp_path) is None


def counted_commit(root: Path | vm_host.Commit) -> str | None:
    """The commit a count reads: a base comes as a commit, this checkout as its folder."""
    if isinstance(root, vm_host.Commit):
        return root.sha
    return count_gate.measured_commit(root)


def test_a_failing_gate_says_what_the_base_commit_already_had(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    base = commit_file(tmp_path, "base")
    subprocess.run(
        ["git", "-C", str(tmp_path), "update-ref", "refs/remotes/origin/staging", base],
        check=True,
    )
    head = commit_file(tmp_path, "work")
    monkeypatch.setattr(bench.paths, "REPO", tmp_path)
    monkeypatch.setattr(count_gate, "load_gate", lambda _: calibrated())
    decide: str = GATE.benchmark.rsplit("::", 1)[0]
    stored = {count_gate.count_key(base, calibrated()): summary(decide, 1_020_000)}
    monkeypatch.setattr(bench, "read_stored", stored.get)
    keys: list[str | None] = []

    def count(*_args: object, key: str | None, **_kw: object) -> tuple[int, str]:
        keys.append(key)
        return 0, summary(decide, 1_030_000)

    monkeypatch.setattr(bench, "run_count", count)
    args = argparse.Namespace(measure=None, environment=False)
    assert count_gate.count_gate(args) == 0
    assert keys == [count_gate.count_key(head, calibrated())]
    said = capsys.readouterr().err
    assert f"staging base {base[:12]} counted 1,020,000, +20,000 instructions" in said
    assert "1,020,000 instructions before, 1,030,000 after, +0.980%" in said

    # Tip verification must keep reporting the absolute failure, including in trend data.
    args.measure = str(tmp_path / "measure.json")
    assert count_gate.count_gate(args) == 1
    assert json.loads(Path(args.measure).read_text())["ok"] is False
    assert keys == [count_gate.count_key(head, calibrated())]


def test_workers_share_one_base_and_only_pay_for_their_change(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    base = commit_file(tmp_path, "base")
    subprocess.run(
        ["git", "-C", str(tmp_path), "update-ref", "refs/remotes/origin/staging", base],
        check=True,
    )
    monkeypatch.setattr(bench.paths, "REPO", tmp_path)
    monkeypatch.setattr(count_gate, "load_gate", lambda _: calibrated())
    monkeypatch.setattr(bench, "read_stored", lambda _: None)
    calls: list[str | None] = []
    values: Iterator[int] = iter([1_030_200, 1_020_000, 1_030_201])

    def count(
        *_args: object, root: Path | vm_host.Commit, **_kw: object
    ) -> tuple[int, str]:
        calls.append(counted_commit(root))
        return 0, summary(GATE.benchmark.rsplit("::", 1)[0], next(values))

    monkeypatch.setattr(bench, "run_count", count)
    args = argparse.Namespace(measure=None, environment=False)
    first = commit_file(tmp_path, "at the tolerance")
    assert count_gate.count_gate(args) == 0
    assert calls == [first, base]
    assert "passed within the 1.0% allowance" in capsys.readouterr().err
    second = commit_file(tmp_path, "one more instruction")
    assert count_gate.count_gate(args) == 1
    assert calls == [first, base, second]
    assert "1,020,000 instructions before, 1,030,201 after" in capsys.readouterr().err


@pytest.mark.parametrize(
    ("change", "base_count", "is_open", "counts_base", "files"),
    [
        (1_004_000, 1_003_000, False, False, False),
        (1_008_000, 1_007_000, False, True, True),
        (1_008_000, 1_001_000, False, True, False),
        (1_008_000, 1_007_000, True, False, False),
        (1_018_000, 1_017_000, False, True, True),
    ],
)
def test_a_workers_count_reports_drift_that_its_base_already_had(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    change: int,
    base_count: int,
    is_open: bool,
    counts_base: bool,
    files: bool,
) -> None:
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    base = commit_file(tmp_path, "base")
    subprocess.run(
        ["git", "-C", str(tmp_path), "update-ref", "refs/remotes/origin/staging", base],
        check=True,
    )
    head = commit_file(tmp_path, "change")
    monkeypatch.setattr(bench.paths, "REPO", tmp_path)
    monkeypatch.setattr(count_gate, "load_gate", lambda _: calibrated())
    monkeypatch.setattr(bench, "read_stored", lambda _: None)
    counted: list[str | None] = []

    def count(
        *_args: object, root: Path | vm_host.Commit, **_kw: object
    ) -> tuple[int, str]:
        counted.append(counted_commit(root))
        n = change if len(counted) == 1 else base_count
        return 0, summary(GATE.benchmark.rsplit("::", 1)[0], n)

    monkeypatch.setattr(bench, "run_count", count)
    calls: list[tuple[str, ...]] = []

    def ticket(_self: rest.IgniteTickets, *args: str) -> tuple[int, str]:
        calls.append(args)
        found = [{"id": "TOPEN", "labels": ["count-creep"]}] if is_open else []
        return 0, json.dumps({"tickets": found}) if args[0] == "list" else "TNEW"

    monkeypatch.setattr(rest.IgniteTickets, "call", ticket)
    args = argparse.Namespace(measure=None, environment=False)
    # Drift on staging never changes what the worker's own run says.
    assert count_gate.count_gate(args) == 0
    assert counted == ([head, base] if counts_base else [head])
    assert any(call[0] == "create" for call in calls) == files
    assert not any(call[0] == "comment" for call in calls)


def test_a_checkout_edited_during_its_count_stores_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    commit_file(tmp_path, "one")
    monkeypatch.setattr(bench.paths, "REPO", tmp_path)
    monkeypatch.setattr(count_gate, "load_gate", lambda _: calibrated())
    forgotten: list[str] = []
    monkeypatch.setattr(bench, "forget_stored", forgotten.append)

    def count(*_args: object, key: str, **_kw: object) -> tuple[int, str]:
        (tmp_path / "file").write_text("edited")
        assert forgotten == []
        return 0, summary(GATE.benchmark.rsplit("::", 1)[0], 1_000_000)

    monkeypatch.setattr(bench, "run_count", count)
    args = argparse.Namespace(measure=None, environment=False)
    assert count_gate.count_gate(args) == 0
    assert len(forgotten) == 1


def test_the_gate_drops_last_runs_callgrind_outputs_but_a_worktree_keeps_them(
    tmp_path: Path, bash_executable: str
) -> None:
    # An unclean VM stop once left the gate's last outputs starting with zero bytes, and
    # Gungraun failed to parse them on every later run.
    gate = tmp_path / "gungraun" / bench.GATE_NAME / "old.out.old"
    mine = tmp_path / "gungraun" / "a" / "old.out.old"
    for out in (gate, mine):
        out.parent.mkdir(parents=True)
        out.write_bytes(b"\0" * 8)
    run_count(tmp_path, bash_executable, bench.GATE_NAME, "/repo", ["a"])
    run_count(tmp_path, bash_executable, "a", "/repo/a", ["a"])
    assert not gate.exists()
    assert mine.exists()


LIMA_YAML = """images:
- location: "https://cloud-images.ubuntu.com/releases/ubuntu-arm64.img"
  arch: "aarch64"
mounts:
- location: /Users/me/vellum
  mountPoint: /Users/me/vellum
  writable: false
# - location: "{{.GlobalTempDir}}/lima"
"""


def test_the_vm_sees_only_checkouts_under_its_mounts(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    (tmp_path / ".lima" / "vm").mkdir(parents=True)
    (tmp_path / ".lima" / "vm" / "lima.yaml").write_text(LIMA_YAML)
    monkeypatch.delenv("LIMA_HOME", raising=False)
    monkeypatch.setattr(bench.Path, "home", lambda: tmp_path)
    monkeypatch.setattr(bench.system, "WINDOWS", False)
    # Image URLs and commented-out mounts are not mounts.
    assert bench.vm_host.vm_mounts("vm") == [Path("/Users/me/vellum")]
    assert bench.vm_host.vm_sees(Path("/Users/me/vellum/.worktrees/a/rust"), "vm")
    # A second clone, such as the one the tracker cutover pushed from, is not visible.
    assert not bench.vm_host.vm_sees(
        Path("/Users/me/.config/rollout/vellum/rust"), "vm"
    )
    # When the mount cannot be confirmed, the count sends the checkout.
    assert not bench.vm_host.vm_sees(Path("/anywhere"), "missing")


@pytest.mark.parametrize("windows", [False, True])
@pytest.mark.parametrize("trees", ["trees", "main/.worktrees"])
def test_the_gate_counts_the_current_files_from_the_guest_filesystem(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, windows: bool, trees: str
) -> None:
    """Also for a tree the VM mounts, whose build in the gate's shared target dir would
    start with `cargo clean` after a count of any other tree."""
    main, lease = tmp_path / "main", tmp_path / trees / "lease"
    (main / "engine").mkdir(parents=True)
    (main / ".gitignore").write_text("/engine/target/\n")
    (main / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "stable"\n')
    (main / "Cargo.lock").write_text(
        '[[package]]\nname = "gungraun"\nversion = "0.20.0"\n'
    )
    (main / "Cargo.toml").write_text('[workspace]\nmembers = ["client/crates/*"]\n')
    (main / "client/crates/app/src").mkdir(parents=True)
    (main / "client/crates/app/Cargo.toml").touch()
    (main / "client/crates/app/src/lib.rs").touch()
    (main / "engine" / "deleted.rs").touch()
    git = [
        "git",
        "-C",
        str(main),
        "-c",
        "user.name=test",
        "-c",
        "user.email=test@example.com",
    ]
    subprocess.run([*git, "init", "-q"], check=True)
    subprocess.run([*git, "add", "."], check=True)
    subprocess.run(
        [*git, "-c", "commit.gpgsign=false", "commit", "-qm", "source"], check=True
    )
    subprocess.run([*git, "worktree", "add", "-q", "--detach", str(lease)], check=True)
    (lease / "engine" / "deleted.rs").unlink()
    (lease / "engine" / "added file.rs").write_text("lease sources")
    (lease / "engine" / "target").mkdir()
    (lease / "engine" / "target" / "artifact").touch()
    (lease / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "beta"\n')

    lima_home: Path = tmp_path / "lima"
    (lima_home / bench.VM).mkdir(parents=True)
    (lima_home / bench.VM / "lima.yaml").write_text(
        LIMA_YAML.replace("/Users/me/vellum", str(main))
    )
    monkeypatch.setenv("LIMA_HOME", str(lima_home))
    monkeypatch.setattr(bench.paths, "REPO", lease)
    monkeypatch.setattr(bench.paths, "ENGINE", lease / "engine")
    monkeypatch.setattr(bench.system, "WINDOWS", windows)
    monkeypatch.setenv("IGNITE_CORES", "4")
    profile = calibration.Profile("test-machine", "a" * 40, "fixture", {}, {})
    monkeypatch.setattr(
        count_gate, "load_gate", lambda _: count_gate.CalibratedGate(profile, GATE)
    )
    original_run: Callable[..., subprocess.CompletedProcess[Any]] = subprocess.run

    def count(cmd: list[str], **kwargs: Any) -> subprocess.CompletedProcess[Any]:
        if cmd[0] not in {"ssh", "wsl"}:
            return original_run(cmd, **kwargs)
        if windows:
            assert kwargs["cwd"] is None
            assert cmd[:7] == ["wsl", "-d", bench.VM, "--cd", "/", "--exec", "bash"]
            script = base64.b64decode(cmd[-1].split("echo ")[1].split()[0]).decode()
        else:
            assert kwargs["cwd"] == "/"
            assert cmd[:-1] == [
                "ssh",
                "-S",
                "none",
                "-F",
                str(lima_home / bench.VM / "ssh.config"),
                f"lima-{bench.VM}",
            ]
            *_, where, script = shlex.split(cmd[-1])
            assert where == "/"
        jobs = 4 if windows else 2
        assert (
            script.index("flock -s 8")
            < script.index("tar -xf -")
            < script.index('cd "$source/engine"')
            < script.index(f"export CARGO_BUILD_JOBS={jobs}")
            < script.index("cargo bench")
        )
        with tarfile.open(fileobj=kwargs["stdin"], mode="r:") as archive:
            assert set(archive.getnames()) == {
                "rust-toolchain.toml",
                "Cargo.lock",
                "Cargo.toml",
                "client/crates/app/Cargo.toml",
                "client/crates/app/src/lib.rs",
                "engine/added file.rs",
            }
            edited = archive.extractfile("rust-toolchain.toml")
            assert edited is not None and b"beta" in edited.read()
        return subprocess.CompletedProcess(
            cmd, 0, summary(GATE.benchmark.rsplit("::", 1)[0], GATE.instructions)
        )

    monkeypatch.setattr(subprocess, "run", count)
    measure = tmp_path / "measure.json"
    assert (
        count_gate.count_gate(
            argparse.Namespace(measure=str(measure), environment=False)
        )
        == 0
    )
    assert json.loads(measure.read_text())["measured"] == GATE.instructions


@pytest.mark.parametrize("status", [None, "Stopped"])
def test_lima_starts_outside_the_worktree(
    status: str | None, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(bench.system, "WINDOWS", False)
    monkeypatch.setattr(bench, "output", lambda *_cmd: "/usr/bin/limactl")
    monkeypatch.setattr(bench.paths, "main_checkout", lambda: bench.paths.REPO)
    monkeypatch.setattr(bench.vm_host, "join", lambda _vm: None)
    monkeypatch.setattr(bench.vm_host, "status", lambda _vm: status)
    monkeypatch.setattr(bench.vm_host, "prioritize", lambda _vm: None)
    monkeypatch.setattr(bench.vm_host, "size", lambda _vm: (4, 6))
    starts: list[list[str]] = []

    def start(
        cmd: list[str], *, check: bool, cwd: str | None = None
    ) -> subprocess.CompletedProcess[str]:
        assert cwd == "/" or cmd[1] == "edit"
        starts.append(cmd)
        return subprocess.CompletedProcess(cmd, 0)

    monkeypatch.setattr(subprocess, "run", start)
    assert bench.vm_ensure() == 0
    # A stopped machine made with 6 GiB grows to hold two compilers first.
    grown = [["limactl", "edit"]] if status == "Stopped" else []
    assert [cmd[:2] for cmd in starts] == [*grown, ["limactl", "start"]]
    if status == "Stopped":
        assert "--memory=8" in starts[0]


def test_a_vm_that_stopped_mid_count_cannot_run(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    status = {"now": "Stopped"}
    monkeypatch.setattr(bench.vm_host, "status", lambda vm: status["now"])
    assert bench.vm_host.vm_failed(1, "vm") == count_gate.CANNOT_RUN
    status["now"] = "Running"
    # ssh's own failure says nothing about the count.
    assert bench.vm_host.vm_failed(255, "vm") == count_gate.CANNOT_RUN
    # A running VM whose script failed reports the script's code: a real failure.
    assert bench.vm_host.vm_failed(1, "vm") == 1


def bench_args(*args: str) -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    bench.register(parser.add_subparsers())
    parsed, extra = parser.parse_known_args(["bench", *args])
    parsed.extra = extra
    return parsed


def test_bench_counts_alias_passes_cargo_flags_to_the_count_runner() -> None:
    args = bench_args("--counts", "--bench", "example_counts")
    assert args.func is bench.bench_count
    assert args.extra == ["--bench", "example_counts"]


def test_wall_clock_baselines_follow_the_machine_across_checkouts(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    monkeypatch.delenv("CRITERION_HOME", raising=False)
    monkeypatch.setattr(bench, "probe", plugged_in)
    monkeypatch.setattr(bench.platform, "system", lambda: "Windows")
    monkeypatch.setattr(bench.platform, "machine", lambda: "AMD64")
    monkeypatch.setattr(bench.platform, "node", lambda: "Cygnus")
    root = tmp_path / "cache" / "bench" / "windows-amd64-cygnus"
    criterion_homes: list[tuple[Path, str]] = []

    def cargo(
        cmd: list[str], *, cwd: Path, env: dict[str, str], check: bool
    ) -> subprocess.CompletedProcess[str]:
        criterion_homes.append((cwd, env["CRITERION_HOME"]))
        if "VELLUM_ABBA_REPORT" in env:
            duration = 50 if cwd.name == "before" else 40
            Path(env["VELLUM_ABBA_REPORT"]).write_text(
                f"60\t{duration}\t0.8\t0.79\t0.81\ttest subject\n",
                encoding="utf-8",
            )
        return subprocess.CompletedProcess(cmd, 0)

    monkeypatch.setattr(subprocess, "run", cargo)
    monkeypatch.setattr(bench.paths, "ENGINE", tmp_path / "before")
    assert bench.bench(bench_args("--save-abba-baseline", "before")) == 0
    assert (root / "abba" / "baseline-before.tsv").is_file()
    monkeypatch.setattr(bench.paths, "ENGINE", tmp_path / "after")
    assert bench.bench(bench_args("--abba-baseline", "before")) == 0
    report = capsys.readouterr().err
    assert "in baseline 'before': A 60 ns, B 50 ns" in report
    assert "now: A 60 ns, B 40 ns" in report
    assert {cwd.name for cwd, _ in criterion_homes} == {"before", "after"}
    assert {home for _, home in criterion_homes} == {str(root / "criterion")}
    monkeypatch.setattr(bench.platform, "node", lambda: "Other")
    assert bench.bench(bench_args("--abba-baseline", "before")) == 2


def test_vm_ensure_serializes_concurrent_starts(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    import threading
    import time

    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    monkeypatch.setattr(bench.system, "WINDOWS", False)
    monkeypatch.setattr(bench, "output", lambda *_cmd: "/usr/bin/limactl")
    monkeypatch.setattr(bench.paths, "main_checkout", lambda: bench.paths.REPO)
    monkeypatch.setattr(bench.vm_host, "join", lambda _vm: None)
    monkeypatch.setattr(bench.vm_host, "prioritize", lambda _vm: None)
    monkeypatch.setattr(bench.vm_host, "size", lambda _vm: (8, 12))
    status_box: list[str] = ["Stopped"]
    starts: list[int] = [0]
    monkeypatch.setattr(bench.vm_host, "status", lambda _vm: status_box[0])
    entered: threading.Event = threading.Event()

    def start(
        cmd: list[str], *, cwd: str, check: bool, **_kwargs: Any
    ) -> subprocess.CompletedProcess[str]:
        assert cwd == "/"
        if cmd[:2] == ["limactl", "shell"]:
            return subprocess.CompletedProcess(cmd, 0)
        assert cmd[:2] == ["limactl", "start"]
        starts[0] += 1
        entered.set()
        time.sleep(0.05)
        status_box[0] = "Running"
        return subprocess.CompletedProcess(cmd, 0)

    monkeypatch.setattr(subprocess, "run", start)
    codes: list[int] = []

    def worker(wait_for_first: bool) -> None:
        if wait_for_first:
            assert entered.wait(timeout=5)
        codes.append(bench.vm_ensure("vellum3d-bench", 8, 12))

    first = threading.Thread(target=worker, args=(False,))
    second = threading.Thread(target=worker, args=(True,))
    first.start()
    second.start()
    first.join(timeout=5)
    second.join(timeout=5)
    assert codes == [0, 0]
    assert starts[0] == 1


def test_vm_ensure_restarts_a_running_guest_that_refuses_ssh(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A fake `limactl` reports Running but fails `shell` with ssh's 255 until restarted."""
    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    calls = tmp_path / "calls"
    broken = tmp_path / "broken"
    broken.write_text("")
    fake = bin_dir / "limactl"
    fake.write_text(
        "#!/bin/sh\n"
        f'echo "$*" >> {calls}\n'
        'case "$1" in\n'
        '  list) echo "vm Running" ;;\n'
        f"  shell) [ -e {broken} ] && exit 255; exit 0 ;;\n"
        f"  start) rm -f {broken} ;;\n"
        "esac\n"
    )
    fake.chmod(0o755)
    home = tmp_path / "lima"
    (home / "vm").mkdir(parents=True)
    log_file = home / "vm" / "ha.stderr.log"
    log_file.write_text("x" * 1000)
    monkeypatch.setenv("PATH", f"{bin_dir}{os.pathsep}{os.environ['PATH']}")
    monkeypatch.setenv("LIMA_HOME", str(home))
    monkeypatch.setenv("VELLUM_CACHE", str(tmp_path / "cache"))
    monkeypatch.setattr(bench.vm_host, "NATIVE", False)
    monkeypatch.setattr(bench.system, "WINDOWS", False)
    monkeypatch.setattr(bench.paths, "main_checkout", lambda: bench.paths.REPO)
    monkeypatch.setattr(bench.vm_host, "join", lambda _vm: None)
    monkeypatch.setattr(bench.vm_host, "prioritize", lambda _vm: None)
    assert bench.vm_ensure("vm") == 0
    verbs = [line.split()[0] for line in calls.read_text().splitlines()]
    assert verbs == ["list", "shell", "stop", "start"]
    assert "stop -f vm" in calls.read_text()
    assert log_file.read_text() == ""
    # Now reachable: a second call leaves the guest alone.
    calls.write_text("")
    assert bench.vm_ensure("vm") == 0
    assert [line.split()[0] for line in calls.read_text().splitlines()] == [
        "list",
        "shell",
    ]
