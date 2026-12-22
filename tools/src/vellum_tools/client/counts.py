"""`just client gate --counts` counts every frame under Callgrind in `vellum3d-bench`, and with
no board named, the app's startup too (`startup.py`).
For each board it checks the worst frame (its `handle` calls and its `frame` call) and the
total instructions against `data/client/budgets.json`.

The scaling check compares `stress-1024` with `stress-255`. Both boards play the same table,
with four times as many cards on the larger board. Its counts can grow by at most the ratio
measured when the work was linear, plus headroom.

The frame with the most instructions must be among the frames `rank` picks from the native work
counters, so the native gate keeps seeing the work that costs instructions.

The Linux guest gets a copy of the worktree (`source.py`) and the native recordings pack. A
Linux host has no guest: it counts on itself ([`vm_host.NATIVE`]), in a local shell, from the
same copy of the sources in its home directory, and still holds the `bench-vm` resource.
"""

from __future__ import annotations

import json
import os
import shlex
import shutil
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

from .. import bench, calibration, system, vm_host
from . import frame_profiles, gate, source, vm

# In the machine: the build directory the gate keeps warm between runs.
TARGET = "$HOME/targets/client-gate"
BUILD_STAMP = f"{TARGET}/.vellum-startup-stamp"
DISK_ERROR = "guest build disk error"
# The guest ran out of space with 5 GiB free after rustc exited. Reserve room for
# temporary linker output and Callgrind dumps as well as the next Cargo build.
BUILD_SPACE_KIB = 16 * 1024 * 1024
PROGRAM = "client-frame-counts"
STAGE = "frame-count-stage "
# The distribution packages the probe reports as `dpkg:<package>`, which a sharer of another
# verifier's profile must match exactly (`calibration.require_runtime`). Client frame counts
# link dynamically against glibc. The cloud pins GCC 13 and the Lima guest pins GCC 15.
PROBED_PACKAGES: tuple[str, ...] = ("libc6", "valgrind", "gcc-13", "gcc-15")


def release_build(channel: str) -> list[str]:
    """Keep rustc's incremental work for the three large client crates at the end of
    the startup build. A small UI edit made Cargo recompile all three from scratch.
    Both counts use the same overrides so Cargo can share compatible units in TARGET.
    Limit the extra disk use to these packages. The workspace still sets ThinLTO and
    one codegen unit for release builds."""
    build = ["cargo", f"+{channel}", "build", "--locked", "--release"]
    for package in ("app_client", "vellum_inspect", "vellum_client"):
        build.extend(
            ["--config", f"profile.release.package.{package}.incremental=true"]
        )
    return build


def build_space_script() -> str:
    """Check inside the locked guest. Both count binaries share the release directory,
    so either build can invalidate the startup stamp. Never prune a native host."""
    if vm_host.NATIVE:
        return ""
    return f"""(
target="{TARGET}"
disk_error() {{
  echo "{DISK_ERROR}: $* at $target"
  exit 1
}}
if [[ "$HOME" != /* || "$HOME" == / || -L "$HOME/targets" || -L "$target" || -L "$target/release" ]]; then
  disk_error "unsafe build directory"
fi
mkdir -p "$target" || disk_error "cannot create build directory"
check_space() {{
  usage=$(df -Pk "$target" | tail -n 1) || disk_error "df failed"
  read -r disk size used free rest <<< "$usage"
  [[ "$free" =~ ^[0-9]+$ ]] || disk_error "cannot read free space from df"
}}
check_space
if ((free < {BUILD_SPACE_KIB})); then
  echo "Low space on $disk ($free KiB free), clearing $target/release" >&2
  rm -f -- "{BUILD_STAMP}" || disk_error "cannot invalidate startup stamp"
  rm -rf -- "$target/release" || disk_error "cannot clear release directory"
  check_space
  if ((free < {BUILD_SPACE_KIB})); then
    disk_error "$disk has $free KiB free after cleanup, need {BUILD_SPACE_KIB} KiB"
  fi
fi
)
"""


def runtime_script(channel: str) -> str:
    """Print the tool versions from the same guest invocation that counts the frames."""
    backend = "native" if vm_host.NATIVE else "wsl" if system.WINDOWS else "lima"
    packages = " ".join(PROBED_PACKAGES)
    return f""". /etc/os-release
printf 'runtime backend={backend}\\n'
printf 'runtime guest=%s %s\\n' "$ID" "$VERSION_ID"
printf 'runtime arch=%s\\n' "$(uname -m)"
printf 'runtime valgrind=%s\\n' "$(valgrind --version)"
printf 'runtime libc=%s\\n' "$(getconf GNU_LIBC_VERSION)"
printf 'runtime cc=%s\\n' "$(cc -dumpfullversion)"
printf 'runtime rustc=%s\\n' "$(rustc +{shlex.quote(channel)} --version)"
dpkg-query -W -f='runtime {calibration.PACKAGE_PREFIX}${{Package}}=${{Version}}\\n' {packages} 2>/dev/null || true
"""


def runtime(stdout: str) -> dict[str, str]:
    found: dict[str, str] = {}
    for line in stdout.splitlines():
        if line.startswith("runtime "):
            key, separator, value = line.removeprefix("runtime ").partition("=")
            if separator:
                found[key] = value
    return found


def live_profile() -> calibration.Profile:
    """Validate the listing digest with the live tools before Ignite can reuse a verdict."""
    profile = frame_profiles.registered("instructions")
    if not vm_host.NATIVE:
        launcher = "wsl" if system.WINDOWS else "limactl"
        if shutil.which(launcher) is None or vm_host.status(vm.NAME) is None:
            raise calibration.SetupError(f"set up {vm.NAME} with `just client vm`")
    if vm.start() != 0:
        raise calibration.SetupError(f"could not start {vm.NAME}")
    channel = bench.toolchain()
    script = f'set -e\n. "$HOME/.cargo/env"\n{runtime_script(channel)}'
    probe = subprocess.run(
        bench.vm_command(script, vm.NAME, "/"),
        cwd=vm_host.shell_host_cwd(),
        capture_output=True,
        text=True,
        check=False,
    )
    if probe.returncode:
        raise calibration.SetupError(
            f"could not identify tools in {vm.NAME}; run `just client vm`"
        )
    calibration.require_runtime(profile, runtime(probe.stdout))
    return profile


@dataclass(frozen=True)
class Counted:
    """A board's instruction counts: each frame's, by frame index, and their sum."""

    frames: dict[int, int]

    @property
    def total(self) -> int:
        return sum(self.frames.values())


def parse(stdout: str) -> dict[str, Counted]:
    """Each board's counts from the machine script's lines: `frames <board> <n>` for the frames
    the program played and `count <board> <dump> <instructions>` for each dump. A board whose
    dumps do not number exactly one for each frame it played is left out."""
    played: dict[str, int] = {}
    dumps: dict[str, dict[int, int]] = {}
    for line in stdout.splitlines():
        fields = line.split()
        if len(fields) == 3 and fields[0] == "frames":
            played[fields[1]] = int(fields[2])
        elif len(fields) == 4 and fields[0] == "count":
            dumps.setdefault(fields[1], {})[int(fields[2])] = int(fields[3])
    found: dict[str, Counted] = {}
    for board, frames in played.items():
        counted = dumps.get(board, {})
        if frames <= 0 or sorted(counted) != list(range(1, frames + 1)):
            bench.log(
                f"{board}: played {frames} frames but Callgrind wrote {len(counted)} dumps"
            )
            continue
        found[board] = Counted({dump - 1: n for dump, n in counted.items()})
    return found


def worst(counts: Counted) -> tuple[int, int]:
    """The frame with the most instructions and its count, the earliest of equals."""
    frame = max(counts.frames, key=lambda f: (counts.frames[f], -f))
    return frame, counts.frames[frame]


def judge(
    name: str,
    counts: Counted,
    budgets: dict[str, gate.Budget],
    ranked: tuple[int, ...],
) -> tuple[list[str], list[str]]:
    """The failures and report lines for one board, with the frames ranked by native counters."""
    failed: list[str] = []
    said: list[str] = []
    frame, most = worst(counts)
    for key, value, where in (
        ("worst_frame_instructions", most, f"frame {frame}"),
        ("total_instructions", counts.total, "in total"),
    ):
        budget = budgets.get(key)
        line = f"{name} {where}: {key} is {value:,}"
        if budget is None:
            failed.append(f"{line} with no budget")
        elif value > budget["max"]:
            failed.append(f"{line}, over its budget {budget['max']:,}")
        else:
            said.append(f"{line}, budget {budget['max']:,}")
    if ranked and frame not in ranked:
        failed.append(
            f"{name}: frame {frame} has the most instructions ({most:,}) but the work"
            f" counters did not rank it among {sorted(ranked)}; make the counters see the"
            " work it does"
        )
    return failed, said


def scaling_failures(
    found: dict[str, Counted], scaling: dict[str, gate.Scaling]
) -> tuple[list[str], list[str]]:
    """The failures and the report lines of the scaling check: for each board under `scaling`,
    the ratio of its instruction counts to those of the board it names as `over` must fit
    the budget for each count. A pair with a board that was not counted is skipped.
    """
    failed: list[str] = []
    said: list[str] = []
    for name, bounds in sorted(scaling.items()):
        over = bounds["over"]
        large, small = found.get(name), found.get(over)
        if large is None or small is None:
            continue
        for key, value, base in (
            ("worst_frame_instructions", worst(large)[1], worst(small)[1]),
            ("total_instructions", large.total, small.total),
        ):
            budget = bounds["limits"].get(key)
            if budget is None:
                continue
            ratio = value / base
            line = (
                f"{name} over {over}: {key} {value:,} / {base:,} is {ratio:.3f} times,"
                f" against the budget {budget['max']}"
            )
            if ratio > budget["max"]:
                failed.append(
                    f"{line}; the cost grows faster than the board, so look for work done"
                    " for every pair of cards"
                )
            else:
                said.append(line)
    return failed, said


def script(
    boards: list[str], *, wait: bool = True, source_digest: str | None = None
) -> str:
    """Provisions the machine, takes in the sources (`source.take_in_script`), builds
    `client-frame-counts`, and runs it for every board in `boards` under Callgrind, within
    Ignite's CPU grant. It prints the lines `parse` reads."""
    channel = bench.toolchain()
    build = release_build(channel) + [
        "-q",
        "-p",
        "vellum_inspect",
        "--bin",
        PROGRAM,
    ]
    # The program turns collection on and off around each frame and dumps after it itself,
    # through client requests (`client-frame-counts`), so collection starts off.
    callgrind = [
        "valgrind",
        "--tool=callgrind",
        "--collect-atstart=no",
        "--dump-line=no",
        "--compress-strings=no",
    ]
    names = shlex.join(boards)
    grant = max(1, int(os.environ.get("IGNITE_CORES") or vm.CPUS))
    work = f"""{runtime_script(channel)}echo '{STAGE}source sync'
{source.take_in_script(source_digest)}cd {source.SOURCE}/client
echo '{STAGE}build setup'
{vm.JOBS_SCRIPT}if ((CARGO_BUILD_JOBS > {grant})); then export CARGO_BUILD_JOBS={grant}; fi
{vm.LAVAPIPE_SCRIPT}echo '{STAGE}build {PROGRAM}'
{build_space_script()}CARGO_TARGET_DIR={TARGET} CARGO_BUILD_BUILD_DIR={TARGET} {shlex.join(build)}
echo '{STAGE}prepare Callgrind dumps'
# The dumps are one file per frame, over a gigabyte for a run. They go on the machine's disk,
# not `/tmp`, which is a 6 GiB tmpfs: a run that was killed before it removed its directory
# left it there, and after a few of them Callgrind could not even create its `vgdb` pipe, so
# every later run failed with no message of its own. This script holds the machine's lock,
# so any directory a former run left is stale.
rm -rf "$HOME"/client-counts.*
out=$(mktemp -d "$HOME/client-counts.XXXXXX")
trap 'rm -rf "$out"' EXIT
pids=()
running=()
# A completed process stays waitable by ID. Keep every status, even for boards that
# finished before the next one starts.
failed=0
wait_for_board() {{
  local board=$1 status=0
  wait "$2" || status=$?
  if ((status == 0)) && [ -s "$out/$board.frames" ]; then return 0; fi
  if ((failed == 0)); then
    printf '{STAGE}Callgrind for %s\\n' "$board"
    if ((status != 0)); then
      printf 'Callgrind exited %s\\n' "$status"
    else
      printf 'no frame output\\n'
    fi
    tail -c 600 "$out/$board.log" || true
  fi
  failed=1
}}
for board in {names}; do
  VELLUM_CACHE="$HOME/{source.VM_CACHE}" {shlex.join(callgrind)} \\
    --callgrind-out-file="$out/$board.out" {TARGET}/release/{PROGRAM} "$board" \\
    >"$out/$board.frames" 2>"$out/$board.log" &
  pids+=($!)
  running+=("$board")
  if ((${{#pids[@]}} >= {grant})); then
    wait_for_board "${{running[0]}}" "${{pids[0]}}"
    pids=("${{pids[@]:1}}")
    running=("${{running[@]:1}}")
  fi
done
for index in "${{!pids[@]}}"; do wait_for_board "${{running[index]}}" "${{pids[index]}}"; done
test "$failed" = 0
for board in {names}; do
  printf '{STAGE}read Callgrind dumps for %s\\n' "$board"
  echo "frames $board $(cat "$out/$board.frames")"
  for dump in "$out/$board.out".*; do
    instructions=$(sed -n 's/^totals: *//p' "$dump")
    echo "count $board ${{dump##*.}} $instructions"
  done
done
"""
    # The source runner streams stderr to the caller. Merge guest diagnostics into its
    # captured stdout so the stage and its error travel together in the incomplete verdict.
    body = f"exec 2>&1\necho '{STAGE}provision guest'\n{vm.provision_script(channel)}{work}"
    return bench.locked(body, wait=wait)


def guest_failure(run: subprocess.CompletedProcess[str]) -> calibration.SetupError:
    """Summarize the last guest stage without attaching its full build or frame output."""
    stage = "start the guest script"
    details: list[str] = []
    for line in run.stdout.splitlines():
        if line.startswith(STAGE):
            stage = line.removeprefix(STAGE)
            details.clear()
        elif line.strip() and not line.startswith(("runtime ", "frames ", "count ")):
            details.append(line.strip())
    # Keep the first compiler or filesystem error ahead of follow-on diagnostics.
    diagnostic = next((line for line in details if "No space left" in line), "")
    if not diagnostic:
        diagnostic = next(
            (line for line in details if "error" in line.lower()),
            details[-1] if details else "",
        )
    summary = f"Frame counts failed at {stage} (exit {run.returncode})"
    return calibration.SetupError(
        f"{summary}: {diagnostic[:180]}" if diagnostic else summary
    )


def measure(boards: list[str], *, wait: bool = True, pack: Path | None = None) -> str:
    """The machine script's output for `boards`. Raise if it could not count them all."""
    launcher = "wsl" if system.WINDOWS else "limactl"
    if not vm_host.NATIVE and shutil.which(launcher) is None:
        raise calibration.SetupError(f"{launcher} is missing; run `just client vm`")
    if not wait and not vm_host.NATIVE and vm_host.status(vm.NAME) is None:
        raise calibration.SetupError(
            f"{vm.NAME} is not configured; run `just client vm`"
        )
    if vm.start() != 0:
        raise calibration.SetupError(f"could not start {vm.NAME}")
    # Avoid sending the pack when the VM is busy. The count script tries the same
    # locks again before changing the VM's sources in case another job took a turn.
    if not wait and bench.vm_shell(bench.locked("true", wait=False), vm.NAME, "/") != 0:
        raise calibration.SetupError(f"{vm.NAME} is busy; skipping optional counts")
    if not source.send_pack(pack):
        raise calibration.SetupError(
            "could not build or send the guest recordings pack"
        )
    digest = source.source_digest()
    run = source.run_with_sources(script(boards, wait=wait, source_digest=digest))
    if run is None:
        raise calibration.SetupError("could not stream the sources to the count guest")
    if run.returncode != 0:
        raise guest_failure(run)
    return run.stdout


def counters(counts: Counted) -> dict[str, float]:
    return {
        "worst_frame_instructions": worst(counts)[1],
        "total_instructions": counts.total,
    }


def verdict(
    boards: list[gate.Board], found: dict[str, Counted], budgets: gate.Budgets
) -> tuple[list[str], list[str]]:
    failed, said = scaling_failures(found, budgets["scaling"])
    for board in boards:
        failures, lines = judge(
            board.name,
            found[board.name],
            budgets["boards"].get(board.name, {}),
            board.ranked,
        )
        failed.extend(failures)
        said.extend(lines)
    return failed, said


def budgets_for(budgets: gate.Budgets, profile: calibration.Profile) -> gate.Budgets:
    """The verifier must supply the whole set of instruction limits."""
    boards = profile.limits.get("boards")
    scaling = profile.limits.get("scaling")
    metrics = {"worst_frame_instructions", "total_instructions"}
    if not isinstance(boards, dict):
        raise calibration.SetupError(
            f"{profile.verifier} has no per-board instruction limits"
        )
    for board, limits in budgets["boards"].items():
        overrides = boards.get(board, {})
        if metrics & limits.keys() and (
            not isinstance(overrides, dict) or not metrics <= overrides.keys()
        ):
            raise calibration.SetupError(
                f"{profile.verifier} has no instruction limits for {board}"
            )
    if not isinstance(scaling, dict) or scaling.keys() != budgets["scaling"].keys():
        raise calibration.SetupError(
            f"{profile.verifier} has incomplete frame scaling limits"
        )
    for name, reference in budgets["scaling"].items():
        override = scaling[name]
        if (
            not isinstance(override, dict)
            or override.get("over") != reference["over"]
            or not metrics <= override.get("limits", {}).keys()
        ):
            raise calibration.SetupError(
                f"{profile.verifier} has no scaling limits for {name} over {reference['over']}"
            )
    return gate.profile_budgets(budgets, profile)


def collect(
    boards: list[gate.Board],
    profile: calibration.Profile,
    *,
    wait: bool = True,
    pack: Path | None = None,
) -> dict[str, Counted]:
    output = measure([board.name for board in boards], wait=wait, pack=pack)
    calibration.require_runtime(profile, runtime(output))
    found = parse(output)
    for board in boards:
        counted = found.get(board.name)
        if counted is None or len(counted.frames) != len(board.frames):
            raise calibration.SetupError(
                f"Callgrind did not count every native frame of {board.name}"
            )
    return found


def run(
    boards: list[gate.Board],
    budgets: gate.Budgets,
    *,
    json_output: bool,
    wait: bool = True,
    pack: Path | None = None,
    with_startup: bool = False,
) -> int:
    """Count and judge `boards`, and with `with_startup` the startup too (`startup.py`), which
    the JSON reports as a board named `startup` for the trend. A run that does not wait for the
    machine skips a startup count it could not make."""
    from . import startup  # It imports this module.

    started: startup.Startup | None = None
    try:
        profile = frame_profiles.registered("instructions")
        startup_limits = startup.limits(budgets, profile)
        calibrated = budgets_for(budgets, profile)
        found = collect(boards, profile, wait=wait, pack=pack)
        if with_startup:
            try:
                started = startup.collect(profile, wait=wait)
            except calibration.SetupError:
                if wait:
                    raise
                bench.log("the machine could not count the startup; skipping it")
    except calibration.SetupError as error:
        bench.log(str(error))
        return 2
    failures, said = verdict(boards, found, calibrated)
    if started is not None:
        more, lines = startup.judge(started, startup_limits)
        failures.extend(more)
        said.extend(lines)
    if json_output:
        measurements = {name: counters(board) for name, board in found.items()}
        if started is not None:
            measurements["startup"] = startup.counters(started)
        print(
            json.dumps(
                {
                    "boards": measurements,
                    "verifier": profile.verifier,
                    "calibration": profile.digest,
                }
            )
        )
    else:
        for line in said:
            print(line)
    for line in failures:
        print(f"FAIL {line}", file=sys.stderr)
    return 1 if failures else 0
