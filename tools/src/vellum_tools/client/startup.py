"""The startup instruction count: the instructions the app's main thread executes from process
start to its first shown frame, counted under Callgrind in `vellum3d-bench`, and held to the
`startup` limit in `data/client/budgets.json`.

The run is the windowless app (`vellum --window none`) on the start screen, built with the
`tools` feature for `--exit-at-first-frame`, which ends the run once the first frame is shown.
Each input that could change the count is fixed:

- `HOME` and `VELLUM_CACHE` are empty folders, so there are no settings, no calibration, no
  journal and no recordings pack.
- `--tier baseline`, so that the tier probe's GPU-timed frames do not run.
- `--images nowhere` and an empty `VELLUM_CLIENT_SCANS`, so nothing is downloaded or read.
- Only the main thread is counted (`--separate-threads=yes`). The session, asset and Mesa
  threads run in an order that scheduling decides.

- A native run first fills Mesa's shader cache, which the counted run reads, as any launch after
  the first finds it filled.

The renderer draws on Mesa's software driver, lavapipe, even on a machine with a GPU
(`vm.LAVAPIPE_SCRIPT`). Lavapipe's work on the main thread (about 48 billion instructions for the
first frame) is not what a real GPU's driver does. So the instructions of the objects `DRIVER_OBJECTS` names are counted apart, reported, and
left out of the measurement. What the driver spends in the C library, such as `memcpy`, stays
in: the limit covers Vellum's own work and the Rust and C libraries it calls.
"""

from __future__ import annotations

import os
import re
import shlex
import subprocess
import sys
import time
from collections.abc import Sequence
from dataclasses import dataclass
from typing import cast

from .. import bench, calibration
from . import counts, gate, source, vm

PROGRAM = "vellum"
CHECK_KEY = "instructions"
BUILD_STAMP: str = counts.BUILD_STAMP
SOURCES_MISMATCH = "startup-sources-mismatch"
SOURCES_BASE = "startup-sources-base"
SOURCES_SYNCED = "startup-sources-synced"
PHASE_NAMES: tuple[str, ...] = (
    "lock",
    "provision",
    "sources",
    "compile",
    "warm",
    "count",
)
# The shared objects of the Vulkan loader, its layers, Mesa's drivers and the libraries only
# Mesa calls here: LLVM, which compiles its shaders, expat, which reads its configuration, and
# zlib and zstd, which compress its shader cache. Their names end in a version or `.so`.
DRIVER_OBJECTS: re.Pattern[str] = re.compile(
    r"/lib(?:vulkan|VkLayer|LLVM|gallium|expat|zstd|z|z3|drm)[_.-][^/]*$"
)


@dataclass(frozen=True)
class Startup:
    """The main thread's instructions up to the first frame: all of them, and those spent in the
    software GPU driver (`DRIVER_OBJECTS`)."""

    total: int
    driver: int

    @property
    def instructions(self) -> int:
        """What the limit holds: the instructions outside the driver."""
        return self.total - self.driver


@dataclass(frozen=True)
class TransferSummary:
    """How [`measure`] synchronized guest sources and how many files and bytes it transmitted."""

    mode: str
    files: int
    deletions: int
    bytes_sent: int


def self_costs(text: str) -> dict[str, int]:
    """The self cost in instructions of each object in a Callgrind output file, written with
    `--compress-strings=no` and no line or instruction positions (`--dump-line=no`), so each
    cost line holds one number.

    In such a file `ob=` names the object of the functions that follow. The cost line after
    `calls=` is the inclusive cost of a call, which the callee's own lines already hold, so it is
    skipped. Every other cost line is the current function's own."""
    costs: dict[str, int] = {}
    obj = ""
    after_call = False
    for line in text.splitlines():
        if line.startswith("ob="):
            obj = line[3:].strip()
        elif line.startswith("calls="):
            after_call = True
        elif line and (line[0].isdigit() or line[0] in "+-*"):
            if after_call:
                after_call = False
            else:
                costs[obj] = costs.get(obj, 0) + int(line.split()[-1])
    return costs


def driver_cost(text: str) -> int:
    """The instructions spent in the functions of `DRIVER_OBJECTS` themselves. What the driver
    spends in other objects, such as the C library's `memcpy`, stays in the measurement: a call
    into another object can call back into the driver, so inclusive costs would overlap.
    """
    return sum(
        cost for obj, cost in self_costs(text).items() if DRIVER_OBJECTS.search(obj)
    )


def totals(text: str) -> int | None:
    """The file's `totals:` line: every instruction it counted."""
    for line in text.splitlines():
        if line.startswith("totals:"):
            return int(line.split()[1])
    return None


def measured(text: str) -> Startup | None:
    """The main thread's counts from its Callgrind output file, or `None` when the file has no
    totals."""
    total = totals(text)
    if total is None:
        return None
    return Startup(total, driver_cost(text))


def limits(
    budgets: gate.Budgets, profile: calibration.Profile
) -> dict[str, gate.Budget]:
    """The startup limits: `budgets.json`'s, with any the registered verifier's instruction
    profile sets in its own `startup` entry in their place."""
    override = profile.limits.get("startup", {})
    if not isinstance(override, dict):
        raise calibration.SetupError(f"{profile.verifier} has invalid startup limits")
    return budgets.get("startup", {}) | cast(dict[str, gate.Budget], override)


def judge(
    startup: Startup, budgets: dict[str, gate.Budget]
) -> tuple[list[str], list[str]]:
    """The failures and report lines for the startup count against its limits."""
    line = (
        f"startup to the first frame: {CHECK_KEY} is {startup.instructions:,}"
        f" (and {startup.driver:,} in the software GPU driver)"
    )
    budget = budgets.get(CHECK_KEY)
    if budget is None:
        return [f"{line} with no budget"], []
    if startup.instructions > budget["max"]:
        return [f"{line}, over its budget {budget['max']:,}"], []
    return [], [f"{line}, budget {budget['max']:,}"]


def script(
    *,
    wait: bool = True,
    source_digest: str | None = None,
    send_sources: bool = True,
    base_digest: str | None = None,
    deletions: Sequence[str] = (),
    has_stream: bool = True,
) -> str:
    """Provisions the machine, takes in the sources (full tar sync, incremental delta against
    `base_digest`, or verifying [`source.SOURCE_STAMP`] matches `source_digest` when
    `send_sources` is false), builds the app with `tools` (reusing the existing binary when
    [`BUILD_STAMP`] matches `source_digest`, the guest's `rustc`, and the build command), warms
    Mesa's shader cache, runs the app once under Callgrind to its first frame, and prints the
    runtime lines and `startup-file <path>` followed by the main thread's output file.
    """
    channel = bench.toolchain()
    build = counts.release_build(channel) + [
        "-p",
        "vellum_client",
        "--bin",
        PROGRAM,
        "--features",
        "tools",
    ]
    callgrind = [
        "valgrind",
        "--tool=callgrind",
        "--separate-threads=yes",
        "--dump-line=no",
        "--compress-strings=no",
    ]
    app = [
        "--window",
        "none",
        "--tier",
        "baseline",
        "--images",
        "nowhere",
        "--exit-at-first-frame",
        # Only a run that never shows a frame reaches this.
        "--for",
        "3600s",
    ]
    grant = max(1, int(os.environ.get("IGNITE_CORES") or vm.CPUS))
    preamble = """_startup_mark() {
  local ts="${EPOCHREALTIME:-}"
  if [ -z "$ts" ]; then ts="$(date +%s)"; fi
  printf 'startup-mark %s %s\\n' "$1" "$ts"
}
_startup_mark lock
"""
    if base_digest is not None:
        assert source_digest is not None
        on_mismatch = f'echo "{SOURCES_MISMATCH}"\n_startup_mark done\nfalse'
        sync_block = (
            source.take_in_delta_script(
                base_digest,
                source_digest,
                deletions,
                has_stream=has_stream,
                on_mismatch=on_mismatch,
            )
            + f"printf '{SOURCES_SYNCED} %s\\n' {shlex.quote(source_digest)}\n"
        )
    elif send_sources:
        synced = (
            f"printf '{SOURCES_SYNCED} %s\\n' {shlex.quote(source_digest)}\n"
            if source_digest is not None
            else ""
        )
        sync_block = source.take_in_script(source_digest) + synced
    else:
        assert source_digest is not None
        sync_block = (
            f"if ! ( {source.sources_match_condition(source_digest)} ); then\n"
            f"  if [ -d {source.SOURCE} ] && [ -f {source.SOURCE_STAMP} ]; then\n"
            f"    printf '{SOURCES_BASE} %s\\n' \"$(cat {source.SOURCE_STAMP})\"\n"
            "  fi\n"
            f'  echo "{SOURCES_MISMATCH}"\n'
            "  _startup_mark done\n"
            "  false\n"
            "fi\n"
            'echo "startup: reusing synced sources" >&2\n'
        )
    build_cmd = shlex.join(build)
    compile_script = (
        counts.build_space_script() + f'rm -f "{BUILD_STAMP}"\n'
        f'echo "startup: building {PROGRAM}" >&2\n'
        f"CARGO_TARGET_DIR={counts.TARGET} CARGO_BUILD_BUILD_DIR={counts.TARGET} {build_cmd}\n"
    )
    if source_digest is not None:
        build_block = (
            f"_startup_build_key=\"$(printf '%s|%s|%s' {shlex.quote(source_digest)}"
            f' "$(rustc +{shlex.quote(channel)} --version)" {shlex.quote(build_cmd)})"\n'
            f"if [ -x {counts.TARGET}/release/{PROGRAM} ] && [ -f {BUILD_STAMP} ] \\\n"
            f'    && [ "$(cat {BUILD_STAMP})" = "$_startup_build_key" ]; then\n'
            f'  echo "startup: reusing {PROGRAM}" >&2\n'
            "else\n"
            f"{compile_script}"
            f"  mkdir -p {counts.TARGET}\n"
            f"  printf '%s\\n' \"$_startup_build_key\" > {BUILD_STAMP}\n"
            "fi\n"
        )
    else:
        build_block = compile_script
    work = f"""{counts.runtime_script(channel)}_startup_mark sources
{sync_block}cd {source.SOURCE}/client
{vm.JOBS_SCRIPT}if ((CARGO_BUILD_JOBS > {grant})); then export CARGO_BUILD_JOBS={grant}; fi
{vm.LAVAPIPE_SCRIPT}_startup_mark compile
{build_block}# This script holds the machine's lock, so a directory a former run left is stale.
rm -rf "$HOME"/client-startup.*
out=$(mktemp -d "$HOME/client-startup.XXXXXX")
trap 'rm -rf "$out"' EXIT
mkdir -p "$out/home" "$out/cache" "$out/scans" "$out/warm/home" "$out/warm/cache" "$out/mesa"
# Each run starts with no settings, journal, recordings or scans of its own. Both share Mesa's
# shader cache, which the first run, played natively, fills, as any launch after the first finds
# it filled.
fresh() {{
  env -u XDG_CACHE_HOME -u XDG_CONFIG_HOME -u XDG_DATA_HOME -u XDG_STATE_HOME -u VELLUM_IMAGES \\
    HOME="$1/home" VELLUM_CACHE="$1/cache" VELLUM_CLIENT_SCANS="$out/scans" \\
    MESA_SHADER_CACHE_DIR="$out/mesa" "${{@:2}}"
}}
_startup_mark warm
echo "startup: warming shader cache" >&2
fresh "$out/warm" {counts.TARGET}/release/{PROGRAM} {shlex.join(app)} >/dev/null 2>&1 || true
status=0
_startup_mark count
echo "startup: counting under Callgrind" >&2
fresh "$out" {shlex.join(callgrind)} --callgrind-out-file="$out/startup.out" \\
  {counts.TARGET}/release/{PROGRAM} {shlex.join(app)} >"$out/stdout" 2>"$out/log" || status=$?
_startup_mark done
if [ "$status" != 0 ] || ! grep -q 'first frame shown' "$out/stdout" \\
    || [ ! -s "$out/startup.out-01" ]; then
  cat "$out/stdout" "$out/log" >&2
  echo "the app exited with $status before its first frame was counted" >&2
  false
else
  echo "startup-file $out/startup.out-01"
  cat "$out/startup.out-01"
fi
"""
    body = f"_startup_mark provision\n{vm.provision_script(channel)}{work}"
    return preamble + bench.locked(body, wait=wait)


def last_phase(stdout: str) -> str | None:
    """The last phase marker emitted before `startup-file`, or `None` if none was emitted."""
    last: str | None = None
    for line in stdout.splitlines():
        if line.startswith("startup-file "):
            break
        if line.startswith("startup-mark "):
            parts = line.split()
            if len(parts) == 3:
                last = parts[1]
    return last


def parse_phases(stdout: str) -> dict[str, float]:
    """Elapsed seconds per phase from `startup-mark <name> <epoch>` lines in `stdout`."""
    marks: list[tuple[str, float]] = []
    for line in stdout.splitlines():
        if line.startswith("startup-file "):
            break
        if line.startswith("startup-mark "):
            parts = line.split()
            if len(parts) == 3:
                try:
                    marks.append((parts[1], float(parts[2].replace(",", "."))))
                except ValueError:
                    continue
    phases: dict[str, float] = {}
    for (name, start), (_, end) in zip(marks, marks[1:]):
        if name in PHASE_NAMES:
            phases[name] = max(0.0, end - start)
    return phases


def parse_base_digest(stdout: str) -> str | None:
    """The guest's last stamped source digest reported before `startup-file`, or `None`."""
    prefix = f"{SOURCES_BASE} "
    for line in stdout.splitlines():
        if line.startswith("startup-file "):
            break
        if line.startswith(prefix):
            value = line.removeprefix(prefix).strip()
            if value:
                return value
    return None


def sources_synced(stdout: str, digest: str) -> bool:
    """True when the guest confirmed [`source.SOURCE_STAMP`] was written for `digest`."""
    expected = f"{SOURCES_SYNCED} {digest}"
    for line in stdout.splitlines():
        if line.startswith("startup-file "):
            break
        if line.strip() == expected:
            return True
    return False


def format_phases(
    phases: dict[str, float],
    *,
    vm_start: float | None = None,
    total: float | None = None,
    transfer: TransferSummary | None = None,
) -> str:
    """Format phase timings (and optional source transfer stats) into a single log line."""
    parts = [f"{name}={phases[name]:.2f}s" for name in PHASE_NAMES if name in phases]
    if vm_start is not None:
        parts.insert(0, f"vm_start={vm_start:.2f}s")
    if total is not None:
        parts.append(f"total={total:.2f}s")
    if transfer is not None:
        parts.append(
            f"sync={transfer.mode} files={transfer.files}"
            f" del={transfer.deletions} bytes={transfer.bytes_sent}"
        )
    return "startup phases: " + " ".join(parts)


def _accumulate_phases(target: dict[str, float], addition: dict[str, float]) -> None:
    for name, seconds in addition.items():
        target[name] = target.get(name, 0.0) + seconds


def parse(stdout: str) -> Startup | None:
    """The count from the machine script's output: what follows its `startup-file` line."""
    _, marker, rest = stdout.partition("startup-file ")
    if not marker:
        return None
    return measured(rest.partition("\n")[2])


def measure(*, wait: bool = True) -> tuple[str, Startup] | None:
    """Return the script output and count. Raise SetupError for a guest disk failure
    so Ignite reports the failing phase and filesystem. Other failures return `None`."""
    t0 = time.monotonic()
    if vm.start() != 0:
        return None
    vm_start_s = time.monotonic() - t0
    digest = source.source_digest()
    run: subprocess.CompletedProcess[str] | None = source.run_without_sources(
        script(wait=wait, source_digest=digest, send_sources=False)
    )
    prior_phases: dict[str, float] = {}
    transfer = TransferSummary("reuse", 0, 0, 0)
    target_manifest: source.SourceManifest | None = None

    if run.returncode != 0 and SOURCES_MISMATCH in run.stdout.splitlines():
        # A changed revision takes the lock more than once. Account for every wait.
        _accumulate_phases(prior_phases, parse_phases(run.stdout))
        base_digest = parse_base_digest(run.stdout)
        delta_attempted = False
        delta_resolved = False

        if base_digest is not None:
            base_manifest = source.load_manifest(base_digest)
            if base_manifest is not None:
                candidate = source.source_manifest()
                if candidate.digest == digest:
                    target_manifest = candidate
                    delta = source.diff_manifests(base_manifest, target_manifest)
                    if source.can_use_delta(delta, len(target_manifest.files)):
                        delta_attempted = True
                        delta_script = script(
                            wait=wait,
                            source_digest=digest,
                            send_sources=True,
                            base_digest=base_digest,
                            deletions=delta.deleted,
                            has_stream=bool(delta.changed),
                        )
                        if delta.changed:
                            stream_run = source.run_with_files_measured(
                                delta_script, delta.changed
                            )
                            run = stream_run.result
                            transfer = TransferSummary(
                                "delta",
                                stream_run.files_sent,
                                len(delta.deleted),
                                stream_run.bytes_sent,
                            )
                        else:
                            run = source.run_without_sources(delta_script)
                            transfer = TransferSummary(
                                "delta", 0, len(delta.deleted), 0
                            )
                        if (
                            run is not None
                            and run.returncode != 0
                            and SOURCES_MISMATCH in run.stdout.splitlines()
                        ):
                            _accumulate_phases(prior_phases, parse_phases(run.stdout))
                        else:
                            delta_resolved = True

        if not delta_resolved:
            source.reset_last_transfer_stats()
            run = source.run_with_sources(
                script(wait=wait, source_digest=digest, send_sources=True)
            )
            full_files, full_bytes = source.last_transfer_stats()
            if delta_attempted:
                transfer = TransferSummary(
                    "delta->full",
                    transfer.files + full_files,
                    transfer.deletions,
                    transfer.bytes_sent + full_bytes,
                )
            else:
                transfer = TransferSummary("full", full_files, 0, full_bytes)

    total_s = time.monotonic() - t0
    if run is None:
        return None
    if sources_synced(run.stdout, digest):
        if target_manifest is None:
            candidate = source.source_manifest()
            if candidate.digest == digest:
                target_manifest = candidate
        if target_manifest is not None:
            source.save_manifest(target_manifest)
    phases = parse_phases(run.stdout)
    _accumulate_phases(phases, prior_phases)
    if phases:
        bench.log(
            format_phases(phases, vm_start=vm_start_s, total=total_s, transfer=transfer)
        )
    if run.returncode != 0:
        sys.stderr.write(run.stdout)
        failed_in = last_phase(run.stdout)
        for line in run.stdout.splitlines():
            if line.startswith(counts.DISK_ERROR):
                raise calibration.SetupError(
                    f"Startup failed during {failed_in}: {line}"
                )
        where = f" during {failed_in}" if failed_in in PHASE_NAMES else ""
        bench.log(
            f"the startup count script failed{where} with exit code {run.returncode}"
        )
        return None
    startup = parse(run.stdout)
    if startup is None:
        bench.log("the startup count script printed no Callgrind totals")
        return None
    return run.stdout, startup


def collect(profile: calibration.Profile, *, wait: bool = True) -> Startup:
    """The count, from a guest whose tools match `profile`."""
    done = measure(wait=wait)
    if done is None:
        raise calibration.SetupError("Callgrind could not count the startup")
    output, startup = done
    calibration.require_runtime(profile, counts.runtime(output))
    return startup


def counters(startup: Startup) -> dict[str, float]:
    """The trend's counters for the startup, which it records as a board named `startup`."""
    return {"startup_instructions": startup.instructions}
