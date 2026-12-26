"""`just client gate --counts`: reading Callgrind's per-frame counts of a board and holding them to
their limits."""

import subprocess
from pathlib import Path

import pytest

from vellum_tools import calibration
from vellum_tools.client import counts, frame_profiles, gate, source, vm
from vellum_tools.ignite import client_frame_counts

RANKED = (1, 2)


def test_cloud_shares_cygnus_frame_profiles_and_lists_a_digest(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("IGNITE_MACHINE", "cloud-test")
    native = frame_profiles.registered("native")
    instructions = frame_profiles.registered("instructions")
    assert (native.verifier, native.sharer) == ("m-7502c9a2", "cloud")
    assert (instructions.verifier, instructions.sharer) == ("m-7502c9a2", "cloud")
    assert instructions.packages == {
        "libc6": "2.39-0ubuntu8.12",
        "valgrind": "1:3.22.0-0ubuntu3",
        "gcc-13": "13.3.0-6ubuntu2~24.04.1",
    }
    assert instructions.packages is not None
    live = instructions.runtime | {
        f"dpkg:{name}": version for name, version in instructions.packages.items()
    }
    monkeypatch.setattr(counts.vm_host, "NATIVE", True)
    monkeypatch.setattr(vm, "start", lambda: 0)
    monkeypatch.setattr(counts.bench, "toolchain", lambda: "stable")
    monkeypatch.setattr(counts.bench, "vm_command", lambda *_args: [])
    monkeypatch.setattr(
        counts.subprocess,
        "run",
        lambda *_args, **_kwargs: subprocess.CompletedProcess(
            [], 0, "".join(f"runtime {k}={v}\n" for k, v in live.items())
        ),
    )
    monkeypatch.setattr(client_frame_counts, "cards_by_recording", lambda: {})
    monkeypatch.setattr(client_frame_counts, "gate_boards", lambda: [])
    assert client_frame_counts.list_checks()[0].digest == instructions.digest
    live["dpkg:libc6"] = "different"
    assert client_frame_counts.list_checks()[0].digest == ""


def test_jarvis_shares_multivac_instruction_limits_for_the_same_lima_guest(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("IGNITE_MACHINE", "m-cf83bfb6")
    assert frame_profiles.registered("native").verifier == "m-cf83bfb6"
    profile = frame_profiles.registered("instructions")
    assert (profile.verifier, profile.sharer) == ("m-2c8c786b", "m-cf83bfb6")
    assert profile.packages is not None
    assert set(profile.packages) == {"libc6", "valgrind", "gcc-15"}
    assert set(profile.packages) <= set(counts.PROBED_PACKAGES)
    live = profile.runtime | {
        f"dpkg:{name}": version for name, version in profile.packages.items()
    }
    calibration.require_runtime(profile, live)
    with pytest.raises(calibration.SetupError, match="gcc-15"):
        calibration.require_runtime(profile, live | {"dpkg:gcc-15": "different"})

    budgets = counts.budgets_for(gate.read_budgets(), profile)
    assert {"worst_frame_instructions", "total_instructions"} <= set(
        budgets["boards"]["shared-verbs-lapse"]
    )


def test_cloud_native_gate_checks_the_shared_package(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("IGNITE_MACHINE", "cloud-test")
    profile = frame_profiles.registered("native")
    monkeypatch.setattr(frame_profiles.platform, "system", lambda: "Linux")
    monkeypatch.setattr(frame_profiles.platform, "machine", lambda: "x86_64")
    monkeypatch.setattr(
        frame_profiles.subprocess,
        "check_output",
        lambda command, **_kwargs: (
            profile.runtime["rustc"]
            if command[0] == "rustc"
            else "libc6=2.39-0ubuntu8.12\n"
        ),
    )
    assert frame_profiles.native() == profile
    monkeypatch.setattr(
        frame_profiles.subprocess, "check_output", lambda *_a, **_k: "wrong"
    )
    with pytest.raises(calibration.SetupError, match="incompatible"):
        frame_profiles.native()


def output(board: str, frames: list[int]) -> str:
    """The machine script's lines for one board whose frames counted `frames`, among the build's
    own output."""
    lines = ["   Compiling vellum_inspect", f"frames {board} {len(frames)}"]
    lines += [f"count {board} {dump} {n}" for dump, n in enumerate(frames, start=1)]
    return "\n".join(lines)


def measured(frames: list[int]) -> counts.Counted:
    found = counts.parse(output("stress-255", frames))
    return found["stress-255"]


def test_dump_n_counts_frame_n_minus_one() -> None:
    found = measured([10, 50, 70, 20])
    assert found.frames == {0: 10, 1: 50, 2: 70, 3: 20}
    assert found.total == 150
    assert counts.worst(found) == (2, 70)


def test_boards_counted_at_once_keep_their_own_dumps() -> None:
    text = output("stress-255", [1, 2]) + "\n" + output("pay-default", [3])
    found = counts.parse(text)
    assert found["stress-255"].frames == {0: 1, 1: 2}
    assert found["pay-default"].frames == {0: 3}


def test_a_board_missing_a_dump_is_no_count() -> None:
    text = "frames stress-255 3\ncount stress-255 1 10\ncount stress-255 3 30"
    assert counts.parse(text) == {}


def budget(maximum: float) -> gate.Budget:
    return {"max": maximum, "why": "test budget"}


def test_the_worst_frame_fails_one_instruction_over_its_budget() -> None:
    budgets = {
        "worst_frame_instructions": budget(69),
        "total_instructions": budget(150),
    }
    failed, said = counts.judge(
        "stress-255", measured([10, 50, 70, 20]), budgets, RANKED
    )
    assert failed == [
        "stress-255 frame 2: worst_frame_instructions is 70, over its budget 69"
    ]
    assert said == ["stress-255 in total: total_instructions is 150, budget 150"]


def test_counts_below_their_budgets_pass() -> None:
    budgets = {
        "worst_frame_instructions": budget(100),
        "total_instructions": budget(200),
    }
    failed, said = counts.judge(
        "stress-255", measured([10, 50, 70, 20]), budgets, RANKED
    )
    assert failed == []
    assert len(said) == 2


def test_a_frame_the_counters_did_not_rank_fails() -> None:
    budgets = {
        "worst_frame_instructions": budget(90),
        "total_instructions": budget(220),
    }
    failed, _ = counts.judge("stress-255", measured([10, 50, 70, 90]), budgets, RANKED)
    assert len(failed) == 1
    assert "frame 3 has the most instructions (90)" in failed[0]


def board(frames: list[int]) -> counts.Counted:
    return counts.Counted(dict(enumerate(frames)))


def test_cost_growing_faster_than_the_board_fails_the_scaling_check() -> None:
    scaling: dict[str, gate.Scaling] = {
        "stress-1024": {
            "over": "stress-255",
            "limits": {
                "worst_frame_instructions": budget(3.5),
                "total_instructions": budget(2.5),
            },
        }
    }
    small = board([100, 300])
    # Four times the cards and twice the total: the fixed cost dominates, as it does today.
    linear = {"stress-255": small, "stress-1024": board([200, 600])}
    failed, said = counts.scaling_failures(linear, scaling)
    assert failed == []
    assert len(said) == 2
    # A search over every card for each moving card: the larger board costs far more.
    squared = {"stress-255": small, "stress-1024": board([300, 1050])}
    failed, _ = counts.scaling_failures(squared, scaling)
    assert len(failed) == 1
    assert "total_instructions 1,350 / 400 is 3.375 times" in failed[0]
    assert "faster than the board" in failed[0]
    # Counting only one of the pair (`--board`) checks nothing.
    assert counts.scaling_failures({"stress-255": small}, scaling) == ([], [])


def test_the_machine_script_counts_every_board_at_once_under_callgrind() -> None:
    script = counts.script(["stress-255", "pay-default"])
    # The program dumps each frame itself; Callgrind's own triggers missed returns on arm64.
    assert "--collect-atstart=no" in script
    assert "--dump-after" not in script
    assert "for board in stress-255 pay-default; do" in script
    assert vm.JOBS_SCRIPT in script


@pytest.mark.parametrize(
    ("scenario", "outcome", "expected"),
    [
        ("reclaim", "pass", ""),
        ("space", "pass", ""),
        ("native", "pass", ""),
        ("full", "incomplete", "build client-frame-counts|/dev/guest|5000000 KiB"),
        ("unknown", "incomplete", "build client-frame-counts|cannot read free space"),
        ("sync", "incomplete", "source sync|No space left on device"),
        ("build", "incomplete", "build client-frame-counts|error: failed to link"),
        (
            "board",
            "incomplete",
            "Callgrind for pay-default|error: fixture board failed",
        ),
        ("empty", "incomplete", "Callgrind for pay-default|no frame output"),
        ("partial", "incomplete", "did not count every native frame of pay-default"),
        ("pass", "pass", ""),
        ("budget", "fail", "pay-default in total|over its budget"),
    ],
)
def test_frame_count_verdict_from_the_guest_script(
    scenario: str,
    outcome: str,
    expected: str,
    tmp_path: Path,
    bash_executable: str,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Run the real guest script with fixture tools, through the Ignite check entry point."""
    boards = [
        gate.Board(
            name, [gate.Frame(index, 0, "rest", {}) for index in range(2)], 0, None
        )
        for name in ("stress-255", "pay-default")
    ]
    limits = {
        name: {
            "worst_frame_instructions": budget(100),
            "total_instructions": budget(15 if scenario == "budget" else 100),
        }
        for name in ("stress-255", "pay-default")
    }
    profile = calibration.Profile(
        "test",
        "a" * 40,
        "client-frame-instructions/v1",
        {"backend": "native"},
        {"base": "budgets.json", "boards": limits, "scaling": {}},
    )
    budgets: gate.Budgets = {
        "boards": limits,
        "enhanced": {},
        "scaling": {},
        "trend": {"adjacent_percent": 5, "weekly_percent": 10},
    }
    monkeypatch.setattr(client_frame_counts, "play", lambda: (boards, []))
    monkeypatch.setattr(client_frame_counts, "pack_path", lambda: tmp_path / "pack")
    monkeypatch.setattr(frame_profiles, "registered", lambda _kind: profile)
    monkeypatch.setattr(gate, "read_budgets", lambda: budgets)
    monkeypatch.setattr(counts.vm_host, "NATIVE", scenario == "native")
    monkeypatch.setattr(counts.shutil, "which", lambda name: name)
    monkeypatch.setattr(vm, "start", lambda: 0)
    monkeypatch.setattr(vm, "provision_script", lambda _channel: "set -euo pipefail\n")
    monkeypatch.setattr(vm, "JOBS_SCRIPT", "export CARGO_BUILD_JOBS=2\n")
    monkeypatch.setattr(vm, "LAVAPIPE_SCRIPT", "")
    monkeypatch.setattr(counts.bench, "toolchain", lambda: "stable")
    monkeypatch.setattr(counts.bench, "locked", lambda script, **_kwargs: script)
    monkeypatch.setattr(
        counts, "runtime_script", lambda _channel: "echo runtime backend=native\n"
    )
    monkeypatch.setattr(source, "send_pack", lambda _pack: True)
    monkeypatch.setattr(source, "source_digest", lambda: "digest")
    monkeypatch.setattr(
        source,
        "take_in_script",
        lambda _digest: (
            'if [ "$fixture" = sync ]; then echo "rsync: No space left on device" >&2; false; fi\n'
            'mkdir -p "$HOME/client-source/client"\n'
        ),
    )
    fixture_tools: str = """
export HOME="$PWD"
df() {
  [ "$2" = "$HOME/targets/client-gate" ] || return 1
  if [ "$fixture" = unknown ]; then
    echo "no data"
  elif [ "$fixture" = full ] || [ "$fixture" = native ] ||
       { [ "$fixture" = reclaim ] && [ -f "$2/release/deps/stale" ]; }; then
    echo "/dev/guest 96000000 91000000 5000000 95% /"
  else
    echo "/dev/guest 96000000 56000000 40000000 59% /"
  fi
}
cargo() {
  mkdir -p "$CARGO_TARGET_DIR/release"
  touch "$CARGO_TARGET_DIR/release/client-frame-counts"
  if [ "$fixture" = build ]; then
    printf 'error: failed to link %02000d\\n' 0 >&2
    return 7
  fi
}
valgrind() {
  local dump=${5#--callgrind-out-file=} board=$7 frames=2
  if [ "$board" = pay-default ]; then
    case "$fixture" in
      board) echo '2'; echo 'error: fixture board failed' >&2; return 8 ;;
      empty) return 0 ;;
      partial) frames=1 ;;
    esac
    printf 'totals: 12\\n' > "$dump.1"
  else
    printf 'totals: 2\\n' > "$dump.1"
  fi
  if [ "$frames" = 2 ]; then printf 'totals: 6\\n' > "$dump.2"; fi
  echo "$frames"
}
"""

    def run_guest(script: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [bash_executable, "-c", f"fixture={scenario}\n" + fixture_tools + script],
            cwd=tmp_path,
            capture_output=True,
            check=False,
            text=True,
            timeout=15,
        )

    target = tmp_path / "targets/client-gate"
    stale = target / "release/deps/stale"
    stamp = target / ".vellum-startup-stamp"
    keep = [
        tmp_path / "targets/count-gate/release/deps/other",
        tmp_path / "client-source/client/input",
        tmp_path / "calibration/profile",
    ]
    for path in [stale, stamp, *keep]:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.touch()
    monkeypatch.setenv("IGNITE_CORES", "2")
    monkeypatch.setattr(source, "run_with_sources", run_guest)
    (result,) = client_frame_counts.run([client_frame_counts.CHECK])
    assert result.outcome == outcome, result.message
    assert all(fragment in result.message for fragment in expected.split("|")), result
    assert all(path.exists() for path in keep)
    evicted = scenario in ("reclaim", "full")
    assert stale.exists() == stamp.exists() == (not evicted)
    built = scenario not in ("full", "unknown", "sync")
    assert (target / "release/client-frame-counts").exists() == built
    if outcome == "incomplete":
        assert len(result.message) < 300
        assert capsys.readouterr().err.splitlines()[-1] == result.message


def test_a_frame_count_covers_both_stress_boards_or_nothing(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """The scaling check compares the two stress boards, so a run plays every gated board."""
    names = list(gate.read_budgets()["boards"])
    assert {"stress-255", "stress-1024"} <= set(names)
    played = [gate.Board(name, [], 0, None) for name in names]
    tiers = [gate.Tiered(name, []) for name in names]
    monkeypatch.setattr(client_frame_counts, "gate_boards", lambda: names)
    monkeypatch.setattr(
        client_frame_counts,
        "run_out",
        lambda command: subprocess.CompletedProcess[str](command, 0, "", ""),
    )
    monkeypatch.setattr(gate, "parse", lambda _output: played)
    monkeypatch.setattr(gate, "parse_enhanced", lambda _output: tiers)
    assert client_frame_counts.play() == (played, tiers)
    for stress in ("stress-255", "stress-1024"):
        rest = [board for board in played if board.name != stress]
        monkeypatch.setattr(gate, "parse", lambda _output, rest=rest: rest)
        with pytest.raises(ValueError, match="every board"):
            client_frame_counts.play()


def test_count_measurement_requires_matching_tools_and_every_native_frame(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    profile = calibration.Profile(
        "cygnus", "a" * 40, "client-frame-instructions/v1", {"backend": "wsl"}, {}
    )
    native = gate.Board(
        "stress-255",
        [gate.Frame(index, 16 * index, "rest", {}) for index in range(2)],
        0,
        None,
    )
    guest = output("stress-255", [3, 5])
    monkeypatch.setattr(
        counts, "measure", lambda *_a, **_kw: "runtime backend=lima\n" + guest
    )
    with pytest.raises(calibration.SetupError, match="incompatible.*backend"):
        counts.collect([native], profile)
    monkeypatch.setattr(
        counts,
        "measure",
        lambda *_a, **_kw: "runtime backend=wsl\n" + output("stress-255", [3]),
    )
    with pytest.raises(calibration.SetupError, match="every native frame"):
        counts.collect([native], profile)
    monkeypatch.setattr(
        counts, "measure", lambda *_a, **_kw: "runtime backend=wsl\n" + guest
    )
    assert counts.collect([native], profile)["stress-255"].total == 8


def test_an_instruction_override_cannot_borrow_another_verifiers_limits() -> None:
    budgets: gate.Budgets = {
        "boards": {
            "stress-255": {
                "worst_frame_instructions": budget(100),
                "total_instructions": budget(200),
            }
        },
        "enhanced": {},
        "scaling": {},
        "trend": {"adjacent_percent": 5, "weekly_percent": 10},
    }
    profile = calibration.Profile(
        "cygnus",
        "a" * 40,
        "client-frame-instructions/v1",
        {"backend": "wsl"},
        {"base": "budgets.json", "boards": {}},
    )
    with pytest.raises(
        calibration.SetupError, match="no instruction limits for stress-255"
    ):
        counts.budgets_for(budgets, profile)


def test_a_linux_host_counts_in_a_local_shell_as_a_native_backend(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(counts.vm_host, "NATIVE", True)
    script = counts.runtime_script("1.98.1")
    assert "runtime backend=native" in script
    assert "dpkg-query" in script and "libc6 valgrind gcc-13" in script
    command = counts.bench.vm_command(script, vm.NAME, "/")
    assert command[:2] == ["bash", "-c"]
    # The host's package updates are its own: provisioning leaves them alone.
    assert "unattended-upgrades" not in vm.provision_script("1.98.1")
    monkeypatch.setattr(counts.vm_host, "NATIVE", False)
    assert "unattended-upgrades" in vm.provision_script("1.98.1")


def test_a_linux_host_needs_neither_a_launcher_nor_a_machine(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(counts.vm_host, "NATIVE", True)
    monkeypatch.setattr(counts.shutil, "which", lambda _name: None)
    monkeypatch.setattr(counts.vm_host, "status", lambda _name: None)

    # Model the lock being available without running flock on the test machine.
    def run_shell(script: str, machine: str, workdir: str) -> int:
        assert counts.bench.vm_command(script, machine, workdir)[:2] == ["bash", "-c"]
        return 0

    monkeypatch.setattr(counts.bench, "vm_shell", run_shell)
    monkeypatch.setattr(counts.source, "send_pack", lambda _pack=None: True)
    monkeypatch.setattr(counts.source, "source_digest", lambda: "digest")
    ran = subprocess.CompletedProcess([], 0, "ok")
    monkeypatch.setattr(counts.source, "run_with_sources", lambda _script: ran)
    assert counts.measure(["stress-255"], wait=False) == "ok"


def test_a_linux_host_copies_the_pack_into_its_home(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    monkeypatch.setattr(source.vm_host, "NATIVE", True)
    monkeypatch.setattr(Path, "home", lambda: tmp_path / "home")
    pack = tmp_path / "pack-abc"
    pack.write_bytes(b"pack")
    assert source.send_pack(pack)
    copied = tmp_path / "home" / source.VM_CACHE / "b3d" / "pack-abc"
    assert copied.read_bytes() == b"pack"
    assert [p.name for p in copied.parent.iterdir()] == ["pack-abc"]
