"""The startup instruction count (`client/startup.py`): reading the main thread's Callgrind file,
charging the software GPU driver's work apart, and holding the rest to its limit."""

import shlex
import shutil
import subprocess
from collections.abc import Callable, Sequence
from pathlib import Path

import pytest

from vellum_tools import calibration
from vellum_tools.client import gate, source, startup, trend
from vellum_tools.ignite import client_startup_counts

DRIVER = "/usr/lib/aarch64-linux-gnu/libvulkan_lvp.so"
LIBC = "/usr/lib/aarch64-linux-gnu/libc.so.6"
APP = "/home/guest/targets/client-gate/release/vellum"

# A main thread's file as Callgrind writes it with `--dump-line=no --compress-strings=no`: the
# app spends 700 instructions of its own and calls the driver, which spends 2,000 of its own and
# calls `memcpy` for 300. The app's own `memcpy` is 100 more. Only the driver's own 2,000 are
# counted apart.
CALLGRIND = f"""version: 1
creator: callgrind-3.26.0
positions: line
events: Ir
summary: 3100
totals: 3100

ob={APP}
fn=main
600
cob={DRIVER}
cfn=vkCreateDevice
calls=1 0
2300
cob={LIBC}
cfn=memcpy
calls=1 0
100
100

ob={DRIVER}
fn=vkCreateDevice
2000
cob={LIBC}
cfn=memcpy
calls=2 0
300

ob={LIBC}
fn=memcpy
400
"""


def limits(maximum: int) -> dict[str, gate.Budget]:
    return {"instructions": {"max": maximum, "why": "test"}}


def test_the_drivers_own_instructions_are_counted_apart() -> None:
    counted = startup.measured(CALLGRIND)
    assert counted == startup.Startup(total=3100, driver=2000)
    assert counted is not None and counted.instructions == 1100


def test_a_count_under_its_limit_passes() -> None:
    counted = startup.Startup(total=3100, driver=2000)
    failures, said = startup.judge(counted, limits(1100))
    assert failures == []
    assert said == [
        "startup to the first frame: instructions is 1,100 (and 2,000 in the software GPU"
        " driver), budget 1,100"
    ]


def test_a_count_over_its_limit_fails_naming_both_numbers() -> None:
    counted = startup.Startup(total=3_000_000_000, driver=1_000_000_000)
    failures, said = startup.judge(counted, limits(1_999_999_999))
    assert said == []
    assert len(failures) == 1
    assert "instructions is 2,000,000,000" in failures[0]
    assert "over its budget 1,999,999,999" in failures[0]


def test_a_missing_limit_fails() -> None:
    failures, _ = startup.judge(startup.Startup(total=10, driver=0), {})
    assert failures == [
        "startup to the first frame: instructions is 10 (and 0 in the software GPU driver)"
        " with no budget"
    ]


def test_the_script_output_holds_the_main_threads_file() -> None:
    output = f"runtime arch=aarch64\nstartup-file /tmp/startup.out-01\n{CALLGRIND}"
    assert startup.parse(output) == startup.Startup(total=3100, driver=2000)
    assert startup.parse("runtime arch=aarch64\n") is None


def test_the_checked_in_limit_has_a_reason_and_a_verifier_may_replace_it() -> None:
    budgets = gate.read_budgets()
    shared = budgets["startup"]["instructions"]
    assert shared["max"] > 0 and shared["why"]
    profile = calibration.Profile(
        verifier="m-test",
        revision="test",
        fixture="client-frame-instructions/v1",
        runtime={},
        limits={"base": "budgets.json", "startup": limits(5)},
    )
    assert startup.limits(budgets, profile) == limits(5)


def test_the_trend_keeps_the_startup_count_beside_the_boards() -> None:
    native: trend.Boards = {"stress-255": {"elements": 3}}
    instructions: trend.Boards = {
        "stress-255": {"total_instructions": 9},
        trend.STARTUP: startup.counters(startup.Startup(total=30, driver=10)),
    }
    assert trend.with_instructions(native, instructions) == {
        "stress-255": {"elements": 3, "total_instructions": 9},
        trend.STARTUP: {"startup_instructions": 20},
    }


def test_the_script_reports_progress_while_building_and_counting() -> None:
    script = startup.script()
    build_line = next(
        line
        for line in script.splitlines()
        if " build " in line and "vellum_client" in line
    )
    assert " -q " not in build_line
    assert "startup: building vellum" in script
    assert "startup: warming shader cache" in script
    assert "startup: counting under Callgrind" in script


def test_parse_phases_and_last_phase() -> None:
    output = (
        "startup-mark lock 100.0\n"
        "startup-mark provision 100.5\n"
        "startup-mark sources 100.7\n"
        "startup-mark compile 103.2\n"
        "startup-mark warm 104.2\n"
        "startup-mark count 114.2\n"
        "startup-mark done 334.2\n"
        f"startup-file /tmp/startup.out-01\n{CALLGRIND}"
    )
    phases = startup.parse_phases(output)
    assert phases == pytest.approx(
        {
            "lock": 0.5,
            "provision": 0.2,
            "sources": 2.5,
            "compile": 1.0,
            "warm": 10.0,
            "count": 220.0,
        }
    )
    assert startup.last_phase(output) == "done"
    formatted = startup.format_phases(phases, vm_start=0.1, total=234.5)
    assert "vm_start=0.10s" in formatted
    assert "sources=2.50s" in formatted
    assert "compile=1.00s" in formatted
    assert "count=220.00s" in formatted

    failed_compile = (
        "startup-mark lock 10.0\n"
        "startup-mark provision 10.1\n"
        "startup-mark sources 10.2\n"
        "startup-mark compile 12.0\n"
    )
    assert startup.last_phase(failed_compile) == "compile"
    assert startup.parse_phases(failed_compile) == pytest.approx(
        {"lock": 0.1, "provision": 0.1, "sources": 1.8}
    )


def test_measure_reuses_sources_on_match_and_falls_back_only_on_mismatch(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Identical inputs succeed on the no-transfer fast path; a source mismatch falls back to
    streaming sources; any other failure returns `None` without retrying."""
    ok_stdout = (
        "startup-mark lock 6.0\n"
        "startup-mark provision 8.0\n"
        "startup-mark sources 9.0\n"
        "startup-mark compile 11.0\n"
        "startup-mark warm 15.0\n"
        "startup-mark count 16.0\n"
        "startup-mark done 19.0\n"
        f"startup-file /tmp/startup.out-01\n{CALLGRIND}"
    )
    monkeypatch.setattr(startup.vm, "start", lambda: 0)
    monkeypatch.setattr(startup.source, "source_digest", lambda: "digest-abc")

    # 1. Fast path hit: run_with_sources is never called.
    with_sources_calls: list[str] = []
    monkeypatch.setattr(
        startup.source,
        "run_without_sources",
        lambda _s: subprocess.CompletedProcess(["vm"], 0, ok_stdout),
    )
    monkeypatch.setattr(
        startup.source,
        "run_with_sources",
        lambda s: with_sources_calls.append(s)
        or subprocess.CompletedProcess(["vm"], 0, ok_stdout),
    )
    done = startup.measure()
    assert done is not None and done[1] == startup.Startup(total=3100, driver=2000)
    assert with_sources_calls == []

    # A mismatch takes the lock twice. Account for both waits in the same phase log.
    messages: list[str] = []
    monkeypatch.setattr(startup.bench, "log", messages.append)
    monkeypatch.setattr(
        startup.source,
        "run_without_sources",
        lambda _s: subprocess.CompletedProcess(
            ["vm"],
            1,
            "startup-mark lock 1.0\nstartup-mark provision 4.0\n"
            f"startup-mark sources 5.0\n{startup.SOURCES_MISMATCH}\n",
        ),
    )
    done = startup.measure()
    assert done is not None and done[1] == startup.Startup(total=3100, driver=2000)
    assert len(with_sources_calls) == 1
    assert "lock=5.00s provision=2.00s sources=2.00s compile=4.00s" in messages[-1]

    # 3. Setup/compile failure without SOURCES_MISMATCH: does not retry with sources.
    with_sources_calls.clear()
    monkeypatch.setattr(
        startup.source,
        "run_without_sources",
        lambda _s: subprocess.CompletedProcess(
            ["vm"], 101, "startup-mark compile 1.0\n"
        ),
    )
    assert startup.measure() is None
    assert with_sources_calls == []


def test_client_startup_counts_distinguishes_setup_failure_from_count_failure(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A setup failure reports `incomplete` (exit 0), while an over-budget count reports `fail`
    (exit 1) and an in-budget count reports `pass` (exit 0)."""
    profile = calibration.Profile(
        verifier="m-test",
        revision="test",
        fixture="client-frame-instructions/v1",
        runtime={},
        limits={"base": "budgets.json", "startup": limits(1500)},
    )
    monkeypatch.setattr(
        client_startup_counts.frame_profiles, "registered", lambda _k: profile
    )
    monkeypatch.setattr(client_startup_counts.gate, "read_budgets", lambda: {})

    # Setup failure -> incomplete, exit 0.
    def fail_setup(_p: calibration.Profile) -> startup.Startup:
        raise calibration.SetupError("Callgrind could not count the startup")

    monkeypatch.setattr(client_startup_counts.startup, "collect", fail_setup)
    res = client_startup_counts.run([client_startup_counts.CHECK])
    assert len(res) == 1 and res[0].outcome == "incomplete"
    assert "Callgrind" in res[0].message
    assert client_startup_counts.main(["run", client_startup_counts.CHECK]) == 0

    # Over-budget count -> fail, exit 1.
    monkeypatch.setattr(
        client_startup_counts.startup,
        "collect",
        lambda _p: startup.Startup(total=4000, driver=2000),
    )
    res = client_startup_counts.run([client_startup_counts.CHECK])
    assert len(res) == 1 and res[0].outcome == "fail"
    assert "over its budget" in res[0].message
    assert client_startup_counts.main(["run", client_startup_counts.CHECK]) == 1

    # In-budget count -> pass, exit 0.
    monkeypatch.setattr(
        client_startup_counts.startup,
        "collect",
        lambda _p: startup.Startup(total=3100, driver=2000),
    )
    res = client_startup_counts.run([client_startup_counts.CHECK])
    assert len(res) == 1 and res[0].outcome == "pass"
    assert client_startup_counts.main(["run", client_startup_counts.CHECK]) == 0


def test_script_reuses_sources_and_binary_on_identical_inputs_and_rebuilds_on_change(
    tmp_path: Path, bash_executable: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Fixture executing `startup.script` with stubbed guest tools: identical inputs skip both
    source transfer and Cargo compilation while still running warm-up and Callgrind; changed or
    deleted inputs trigger a source sync and rebuild."""
    home: Path = tmp_path / "home"
    home.mkdir()
    callgrind_fixture = home / "callgrind.fixture"
    callgrind_fixture.write_text(CALLGRIND)
    builds_log = home / "builds.log"
    counts_log = home / "counts.log"
    warm_log = home / "warm.log"

    # Stub guest provisioning/runtime/lavapipe/lock so the real script logic runs locally.
    monkeypatch.setattr(startup.bench, "locked", lambda body, **_kw: body)
    monkeypatch.setattr(
        startup.vm, "provision_script", lambda _ch: "set -euo pipefail\n"
    )
    monkeypatch.setattr(
        startup.counts, "runtime_script", lambda _ch: "echo 'runtime arch=test'\n"
    )
    monkeypatch.setattr(startup.vm, "JOBS_SCRIPT", "export CARGO_BUILD_JOBS=2\n")
    monkeypatch.setattr(startup.vm, "LAVAPIPE_SCRIPT", "")

    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    fake_valgrind = bin_dir / "valgrind"
    fake_valgrind.write_text(f"""#!/bin/sh
out_file=""
for arg in "$@"; do
  case "$arg" in
    --callgrind-out-file=*) out_file="${{arg#--callgrind-out-file=}}" ;;
  esac
done
echo "count $*" >> {counts_log}
cp {callgrind_fixture} "${{out_file}}-01"
echo "first frame shown"
""")
    fake_valgrind.chmod(0o755)

    rsync_shim = (
        'rsync() { rm -rf "$5" && mkdir -p "$5" && cp -R "$4/." "$5"; }\n'
        if shutil.which("rsync") is None
        else ""
    )
    monkeypatch.setattr(startup.counts.vm_host, "NATIVE", False)
    stubs: str = f"""export HOME="$PWD"
df() {{
  if [ -f "$HOME/full" ] || [ -f "$2/release/stale" ]; then
    echo "/dev/guest 96000000 91000000 5000000 95% /"
  else
    echo "/dev/guest 96000000 56000000 40000000 59% /"
  fi
}}
export PATH="{bin_dir}:$PATH"
{rsync_shim}rustc() {{ echo "rustc 1.94.0-test"; }}
cargo() {{
  echo "build $*" >> {builds_log}
  if [ -e "$HOME/interrupt" ]; then return 101; fi
  mkdir -p "$CARGO_TARGET_DIR/release"
  cat > "$CARGO_TARGET_DIR/release/vellum" <<'EOF'
#!/bin/sh
echo "$HOME" >> {warm_log}
echo "first frame shown"
EOF
  chmod +x "$CARGO_TARGET_DIR/release/vellum"
}}
"""

    def pack(files: dict[str, str], tag: str) -> bytes:
        stage = tmp_path / f"stage-{tag}"
        stage.mkdir(parents=True, exist_ok=True)
        for rel, body in files.items():
            target = stage / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(body)
        return subprocess.run(
            ["tar", "-c", "-f", "-", "-C", str(stage), "client"],
            check=True,
            capture_output=True,
        ).stdout

    archive1 = pack({"client/keep.rs": "v1\n", "client/removed.rs": "old\n"}, "1")

    # 1. Cold fast-path probe reports SOURCES_MISMATCH.
    cold = subprocess.run(
        [
            bash_executable,
            "-c",
            stubs + startup.script(source_digest="d1", send_sources=False),
        ],
        cwd=home,
        capture_output=True,
        text=True,
        timeout=60,
    )
    assert cold.returncode != 0
    assert startup.SOURCES_MISMATCH in cold.stdout.splitlines()

    # 2. Full run with d1 syncs sources, compiles once, warms, and counts.
    run1 = subprocess.run(
        [
            bash_executable,
            "-c",
            stubs
            + source.stream_script(
                startup.script(source_digest="d1", send_sources=True)
            ),
        ],
        input=archive1,
        cwd=home,
        capture_output=True,
        timeout=60,
    )
    assert run1.returncode == 0, run1.stderr.decode()
    assert startup.parse(run1.stdout.decode()) == startup.Startup(
        total=3100, driver=2000
    )
    assert len(builds_log.read_text().splitlines()) == 1
    assert len(counts_log.read_text().splitlines()) == 1
    assert (home / "client-source" / "client" / "removed.rs").exists()

    # 3. Identical inputs (d1): fast path succeeds with NO source transfer and NO compile,
    #    while still running the exact same Callgrind command and returning the same count.
    run2 = subprocess.run(
        [
            bash_executable,
            "-c",
            stubs + startup.script(source_digest="d1", send_sources=False),
        ],
        cwd=home,
        capture_output=True,
        text=True,
        timeout=60,
    )
    assert run2.returncode == 0, run2.stderr
    assert "reusing synced sources" in run2.stderr
    assert "reusing vellum" in run2.stderr
    assert startup.parse(run2.stdout) == startup.Startup(total=3100, driver=2000)
    assert len(builds_log.read_text().splitlines()) == 1
    count_lines = counts_log.read_text().splitlines()
    assert len(count_lines) == 2
    # Same counted command (apart from the per-run mktemp output path).
    assert (
        count_lines[0].split(" --callgrind-out-file=")[0]
        == count_lines[1].split(" --callgrind-out-file=")[0]
    )

    # 4. Changed + deleted inputs (d2): fast path detects mismatch; full run updates changed
    #    file, deletes removed file, and rebuilds.
    mismatch = subprocess.run(
        [
            bash_executable,
            "-c",
            stubs + startup.script(source_digest="d2", send_sources=False),
        ],
        cwd=home,
        capture_output=True,
        text=True,
        timeout=60,
    )
    assert mismatch.returncode != 0
    assert startup.SOURCES_MISMATCH in mismatch.stdout.splitlines()

    archive2 = pack({"client/keep.rs": "v2\n"}, "2")
    # If Cargo is interrupted after the update, only the source stamp is valid.
    interrupt = home / "interrupt"
    interrupt.touch()
    interrupted = subprocess.run(
        [
            bash_executable,
            "-c",
            stubs
            + source.stream_script(
                startup.script(source_digest="d2", send_sources=True)
            ),
        ],
        input=archive2,
        cwd=home,
        capture_output=True,
        timeout=60,
    )
    assert interrupted.returncode == 101
    assert not (home / "targets/client-gate/.vellum-startup-stamp").exists()
    assert len(counts_log.read_text().splitlines()) == 2
    interrupt.unlink()
    run3 = subprocess.run(
        [
            bash_executable,
            "-c",
            stubs + startup.script(source_digest="d2", send_sources=False),
        ],
        cwd=home,
        capture_output=True,
        text=True,
        timeout=60,
    )
    assert run3.returncode == 0, run3.stderr
    assert (home / "client-source" / "client" / "keep.rs").read_text() == "v2\n"
    assert not (home / "client-source" / "client" / "removed.rs").exists()
    assert len(builds_log.read_text().splitlines()) == 3
    assert len(counts_log.read_text().splitlines()) == 3
    assert len(set(warm_log.read_text().splitlines())) == 3

    profile = calibration.Profile(
        "test", "revision", "client-frame-instructions/v1", {"arch": "test"}, {}
    )
    monkeypatch.setattr(
        client_startup_counts.frame_profiles, "registered", lambda _: profile
    )
    monkeypatch.setattr(
        client_startup_counts.gate, "read_budgets", lambda: {"startup": limits(1100)}
    )
    monkeypatch.setattr(startup.vm, "start", lambda: 0)
    monkeypatch.setattr(source, "source_digest", lambda: "digest")
    for output in (run1.stdout.decode(), run3.stdout):
        assert startup.parse(output) == startup.Startup(total=3100, driver=2000)
        monkeypatch.setattr(
            source,
            "run_without_sources",
            lambda _, stdout=output: subprocess.CompletedProcess(["vm"], 0, stdout),
        )
        result = client_startup_counts.run([client_startup_counts.CHECK])
        assert result[0].outcome == "pass"

    # A toolchain change requires a build even with matching sources. Only clearing
    # the stale artifacts will make the first build fit. The next cannot fit at all.
    target = home / "targets/client-gate"
    stale = target / "release/stale"
    stale.touch()
    monkeypatch.setattr(source, "source_digest", lambda: "d2")

    def run_guest(script: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [bash_executable, "-c", stubs + script],
            cwd=home,
            capture_output=True,
            text=True,
            timeout=60,
        )

    monkeypatch.setattr(source, "run_without_sources", run_guest)
    stubs = stubs.replace("1.94.0-test", "1.95.0-test")
    assert startup.measure() is not None
    assert not stale.exists()
    assert startup.measure() is not None
    assert len(builds_log.read_text().splitlines()) == 4
    (home / "full").touch()
    stubs = stubs.replace("1.95.0-test", "1.96.0-test")
    (failure,) = client_startup_counts.run([client_startup_counts.CHECK])
    assert failure.outcome == "incomplete"
    assert "compile" in failure.message and "/dev/guest" in failure.message
    assert "5000000 KiB" in failure.message
    assert not (target / ".vellum-startup-stamp").exists()
    assert (home / "client-source/client/keep.rs").read_text() == "v2\n"
    assert len(builds_log.read_text().splitlines()) == 4


def test_count_builds_keep_incremental_state_across_a_dependency_edit(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Build small libraries with the count commands' Cargo settings. A compile-time
    assertion checks that the second build actually sees the edited dependency."""
    command = startup.counts.release_build(startup.bench.toolchain())
    for script in (startup.script(), startup.counts.script(["stress-255"])):
        assert shlex.join(command) in script
    packages = ("app_client", "vellum_inspect", "vellum_client")
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nresolver = "3"\nmembers = ["crates/*"]\n'
        '[profile.release]\nlto = "thin"\ncodegen-units = 1\n'
    )
    for index, name in enumerate(packages):
        crate = tmp_path / "crates" / name
        (crate / "src").mkdir(parents=True)
        manifest = f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n'
        if index:
            dep = packages[index - 1]
            manifest += f'[dependencies]\n{dep} = {{ path = "../{dep}" }}\n'
        (crate / "Cargo.toml").write_text(manifest)
        (crate / "src/lib.rs").touch()
    (tmp_path / "crates/vellum_inspect/src/lib.rs").write_text(
        "pub const VALUE: u32 = app_client::VALUE;\n"
    )
    target = tmp_path / "target"
    monkeypatch.setenv("CARGO_TARGET_DIR", str(target))
    monkeypatch.setenv("CARGO_BUILD_BUILD_DIR", str(target))
    monkeypatch.delenv("CARGO_INCREMENTAL", raising=False)
    subprocess.run(
        [*command[:2], "generate-lockfile", "--offline"], cwd=tmp_path, check=True
    )
    caches: set[str] = set()
    for value in (1, 2):
        (tmp_path / "crates/app_client/src/lib.rs").write_text(
            f"pub const VALUE: u32 = {value};\n"
        )
        (tmp_path / "crates/vellum_client/src/lib.rs").write_text(
            f"const _: () = assert!(vellum_inspect::VALUE == {value});\n"
        )
        subprocess.run(
            [*command, "--offline", "-p", "vellum_client"], cwd=tmp_path, check=True
        )
        found = {p.name for p in (target / "release/incremental").iterdir()}
        assert {name.rsplit("-", 1)[0] for name in found} == set(packages)
        if caches:
            assert caches == found
        caches = found


def test_measure_uses_delta_for_small_changes_and_recovers_safely(
    tmp_path: Path, bash_executable: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    """End-to-end `startup.measure()` fixture: cold full sync, warm reuse, one-file delta,
    deletions-only delta, invalidation by another guest command, and lock-race fallback to full
    sync. Reports transfer bytes and stage costs via `bench.log` without any timing gate.
    """
    repo = tmp_path / "repo"
    for rel, content in {
        "Cargo.toml": "[workspace]\n",
        "Cargo.lock": "# lock\n",
        "engine/lib.rs": "pub fn f() -> u32 { 1 }\n",
        "engine/drop.rs": "pub fn drop_me() {}\n",
        "client/main.rs": "fn main() {}\n",
        "data/client/corpus.txt": "record-line\n" * 400,
        "docs/sample-decks/deck.txt": "4 Island\n" * 200,
    }.items():
        path = repo / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)
    subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
    subprocess.run(
        ["git", "config", "user.email", "test@example.com"], cwd=repo, check=True
    )
    subprocess.run(["git", "config", "user.name", "Test"], cwd=repo, check=True)
    subprocess.run(["git", "add", "."], cwd=repo, check=True)
    subprocess.run(["git", "commit", "-q", "-m", "init"], cwd=repo, check=True)

    home: Path = tmp_path / "home"
    home.mkdir()
    cache: Path = tmp_path / "cache"
    callgrind_fixture = home / "callgrind.fixture"
    callgrind_fixture.write_text(CALLGRIND)
    builds_log = home / "builds.log"
    counts_log = home / "counts.log"

    bin_dir = tmp_path / "bin"
    bin_dir.mkdir()
    fake_valgrind = bin_dir / "valgrind"
    fake_valgrind.write_text(f"""#!/bin/sh
out_file=""
for arg in "$@"; do
  case "$arg" in
    --callgrind-out-file=*) out_file="${{arg#--callgrind-out-file=}}" ;;
  esac
done
echo "count $*" >> {counts_log}
cp {callgrind_fixture} "${{out_file}}-01"
echo "first frame shown"
""")
    fake_valgrind.chmod(0o755)

    rsync_shim = (
        "rsync() {\n"
        '  if [ "$3" = "--delete" ]; then\n'
        '    rm -rf "$5" && mkdir -p "$5" && cp -R "$4/." "$5"\n'
        "  else\n"
        '    mkdir -p "$4" && cp -R "$3/." "$4"\n'
        "  fi\n"
        "}\n"
        if shutil.which("rsync") is None
        else ""
    )
    monkeypatch.setattr(startup.counts.vm_host, "NATIVE", True)
    stubs = f"""export HOME={shlex.quote(str(home))}
export PATH="{bin_dir}:$PATH"
{rsync_shim}rustc() {{ echo "rustc 1.94.0-test"; }}
cargo() {{
  echo "build $*" >> {builds_log}
  mkdir -p "$CARGO_TARGET_DIR/release"
  cat > "$CARGO_TARGET_DIR/release/vellum" <<'EOF'
#!/bin/sh
echo "first frame shown"
EOF
  chmod +x "$CARGO_TARGET_DIR/release/vellum"
}}
"""

    monkeypatch.setattr(source.repo_paths, "REPO", repo)
    monkeypatch.setattr(source, "manifest_cache_dir", lambda: cache)
    monkeypatch.setattr(source.system, "WINDOWS", False)
    monkeypatch.setattr(source.vm_host, "LIMA_HOST_CWD", str(home))
    monkeypatch.setattr(source.vm_host, "shell_host_cwd", lambda: str(home))
    monkeypatch.setattr(
        source.bench,
        "vm_command",
        lambda script_body, _vm, _wd: [bash_executable, "-c", stubs + script_body],
    )
    monkeypatch.setattr(startup.vm, "start", lambda: 0)
    monkeypatch.setattr(startup.bench, "toolchain", lambda: "1.94.0")
    monkeypatch.setattr(startup.bench, "locked", lambda body, **_kw: body)
    monkeypatch.setattr(
        startup.vm, "provision_script", lambda _ch: "set -euo pipefail\n"
    )
    monkeypatch.setattr(
        startup.counts, "runtime_script", lambda _ch: "echo 'runtime arch=test'\n"
    )
    monkeypatch.setattr(startup.vm, "JOBS_SCRIPT", "export CARGO_BUILD_JOBS=2\n")
    monkeypatch.setattr(startup.vm, "LAVAPIPE_SCRIPT", "")

    logs: list[str] = []
    monkeypatch.setattr(startup.bench, "log", logs.append)

    def _transfer_field(log_line: str, key: str) -> str:
        for token in log_line.split():
            if token.startswith(f"{key}="):
                return token.split("=", 1)[1]
        raise AssertionError(f"missing {key}= in {log_line!r}")

    # 1. Cold run: full sync transmits all 7 files, compiles once, warms, counts.
    r0 = startup.measure()
    assert r0 is not None and r0[1] == startup.Startup(total=3100, driver=2000)
    cold_log = logs[-1]
    assert _transfer_field(cold_log, "sync") == "full"
    cold_files = int(_transfer_field(cold_log, "files"))
    cold_bytes = int(_transfer_field(cold_log, "bytes"))
    assert cold_files == 7 and cold_bytes > 0
    assert "sources=" in cold_log and "compile=" in cold_log and "count=" in cold_log
    assert len(builds_log.read_text().splitlines()) == 1

    # 2. Warm run (unchanged): reuses sources and binary, 0 files / 0 bytes transferred.
    r0_warm = startup.measure()
    assert r0_warm is not None and r0_warm[1] == startup.Startup(
        total=3100, driver=2000
    )
    warm_log = logs[-1]
    assert _transfer_field(warm_log, "sync") == "reuse"
    assert int(_transfer_field(warm_log, "files")) == 0
    assert int(_transfer_field(warm_log, "bytes")) == 0
    assert len(builds_log.read_text().splitlines()) == 1

    # 3. One-file local edit: delta sends only 1 file and far fewer bytes than full sync.
    (repo / "data" / "client" / "corpus.txt").write_text(
        "record-line\n" * 400 + "one-edit\n"
    )
    r1 = startup.measure()
    assert r1 is not None and r1[1] == startup.Startup(total=3100, driver=2000)
    delta_log = logs[-1]
    assert _transfer_field(delta_log, "sync") == "delta"
    assert int(_transfer_field(delta_log, "files")) == 1
    assert int(_transfer_field(delta_log, "del")) == 0
    delta_bytes = int(_transfer_field(delta_log, "bytes"))
    assert 0 < delta_bytes < cold_bytes
    assert (
        (home / "client-source" / "data" / "client" / "corpus.txt")
        .read_text()
        .endswith("one-edit\n")
    )
    assert len(builds_log.read_text().splitlines()) == 2

    # 4. Deletions-only change: delta sends 0 files and 0 bytes, deletes the file on guest.
    (repo / "engine" / "drop.rs").unlink()
    r2 = startup.measure()
    assert r2 is not None and r2[1] == startup.Startup(total=3100, driver=2000)
    del_log = logs[-1]
    assert _transfer_field(del_log, "sync") == "delta"
    assert int(_transfer_field(del_log, "files")) == 0
    assert int(_transfer_field(del_log, "del")) == 1
    assert int(_transfer_field(del_log, "bytes")) == 0
    assert not (home / "client-source" / "engine" / "drop.rs").exists()

    # 5. Another guest command invalidates the shared stamp -> safe fallback to full sync.
    (home / "client-source.digest").unlink()
    (repo / "engine" / "lib.rs").write_text("pub fn f() -> u32 { 2 }\n")
    r3 = startup.measure()
    assert r3 is not None and r3[1] == startup.Startup(total=3100, driver=2000)
    assert _transfer_field(logs[-1], "sync") == "full"
    assert (
        home / "client-source" / "engine" / "lib.rs"
    ).read_text() == "pub fn f() -> u32 { 2 }\n"

    # 6. Lock race between probe and delta: stamp changes before delta runs -> delta->full.
    (repo / "engine" / "lib.rs").write_text("pub fn f() -> u32 { 3 }\n")
    real_run_with_files: Callable[[str, Sequence[str]], source.StreamRun] = (
        source.run_with_files_measured
    )

    def race_before_delta(
        script_body: str, files: Sequence[str], **kwargs: object
    ) -> source.StreamRun:
        (home / "client-source.digest").write_text("raced-by-other-command\n")
        return real_run_with_files(script_body, files)

    monkeypatch.setattr(source, "run_with_files_measured", race_before_delta)
    r4 = startup.measure()
    assert r4 is not None and r4[1] == startup.Startup(total=3100, driver=2000)
    assert _transfer_field(logs[-1], "sync") == "delta->full"
    assert (
        home / "client-source" / "engine" / "lib.rs"
    ).read_text() == "pub fn f() -> u32 { 3 }\n"
    assert len(counts_log.read_text().splitlines()) == 6
