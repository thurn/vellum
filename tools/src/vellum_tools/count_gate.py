"""Judge the champion benchmark's instruction count on the registered verifier.

`--relative [<base>]` and the stand-in for it on a Linux host with no calibration are
`count_relative.py`.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import platform
import shlex
import shutil
import subprocess
import sys
import time
import tomllib
from contextlib import ExitStack
from dataclasses import dataclass, field, replace
from pathlib import Path

from . import (
    bench,
    calibration,
    champion_counts,
    count_publish,
    paths,
    system,
    vm_host,
)
from .deps import CANNOT_RUN
from .progress import MARK
from .vm_lock import COUNT_DAYS, progress, read_local_count

# The instruction-count gate. Its bar, and when to move it, are in
# GATE_FILE's comments.

GATE_FILE = Path("engine/crates/vellum_bench/count-gate.toml")


@dataclass
class Gate:
    benchmark: str  # FILE::GROUP::FUNCTION::ID, as Gungraun filters and reports it
    instructions: int
    tolerance_percent: float


@dataclass(frozen=True)
class CalibratedGate:
    profile: calibration.Profile
    rollout: Gate
    # The tools observed on the machine that counts, as `observe_runtime` reports them.
    runtime: dict[str, str] = field(default_factory=dict)


def load_gate(root: Path) -> CalibratedGate:
    """Load the configured limits after observing the local measurement environment."""
    try:
        text = (root / GATE_FILE).read_text(encoding="utf-8")
        data = tomllib.loads(text)
        runtime: dict[str, str] = {}

        def observe() -> dict[str, str]:
            runtime.update(observe_runtime(root))
            return runtime

        profile = calibration.select(
            data.get("profile", {}), str(data["fixture"]), observe
        )
        if not profile.limits:
            # A profile whose verifier has not recorded its bar yet is incomplete.
            raise calibration.SetupError(
                f"verifier {profile.verifier} has no bar for fixture {profile.fixture} yet"
            )
        instructions = profile.limits.get("instructions")
        if type(instructions) is not int or instructions <= 0:
            raise ValueError("expected positive instructions")
        tolerance = float(data["tolerance_percent"])
        if not math.isfinite(tolerance) or tolerance < 0:
            raise ValueError("expected a nonnegative rollout tolerance")
        rollout = Gate(str(data["benchmark"]), instructions, tolerance)
        return CalibratedGate(profile, rollout, runtime)
    except calibration.SetupError:
        raise
    except (AttributeError, OSError, ValueError, KeyError, TypeError) as error:
        raise calibration.SetupError(f"invalid {GATE_FILE.name}: {error}") from error


# The tracked, ungated benchmarks: Dandân's decisions and Commander's (docs/benchmarking.md). Counted in the
# gate's run and written to the trend beside the gated count, with no bar.
TRACKED: dict[str, str] = champion_counts.TRACKED


def champion_total(out: str) -> int | None:
    """The gated count: the sum of the `decide` group's benchmarks, or None if none ran."""
    counts = champion_counts.decide_counts(out)
    return sum(counts.values()) if counts else None


def champion_lines(out: str, total: int, tracked: dict[str, int]) -> list[str]:
    """The total beside the tracked counts, then the per-deck table, as lines to print."""
    lines = [f"champion total: {total:,} instructions"]
    lines += [
        f"{series.removeprefix('champion-')}: {n:,} instructions, tracked and not gated"
        for series, n in tracked.items()
    ]
    steps = champion_counts.steps_by_pairing(out)
    rows = champion_counts.deck_rows(champion_counts.decide_counts(out), steps)
    if not rows:
        lines.append(
            f"{champion_counts.COUNTS_BENCH} reported no steps: no per-deck table"
        )
    else:
        lines += champion_counts.table(rows)
    return lines


def counted(stdout: str, benchmark: str) -> int | None:
    """The benchmark's instructions (Callgrind's `Ir`) from Gungraun's JSON lines."""
    for line in stdout.splitlines():
        if not line.startswith("{"):
            continue
        try:
            summary = json.loads(line)
        except json.JSONDecodeError:
            continue
        if f"{summary.get('module_path')}::{summary.get('id')}" != benchmark:
            continue
        for profile in summary.get("profiles", []):
            if profile.get("tool") == "Callgrind":
                return int(profile["data"]["total"]["metrics"]["Ir"]["values"]["new"])
    return None


def judge(gate: Gate, measured: int) -> tuple[bool, str]:
    """Fails a rise past the tolerance; a drop past it passes, asking for a lower bar."""
    change = 100.0 * (measured - gate.instructions) / gate.instructions
    said = f"{measured:,} instructions, {change:+.2f}% against the bar of {gate.instructions:,}"
    if change > gate.tolerance_percent:
        return False, (
            f"{said}: over the {gate.tolerance_percent}% tolerance. Make the new cost free "
            f"for these decks, or raise the bar only as {GATE_FILE.name} allows"
        )
    if change < -gate.tolerance_percent:
        return (
            True,
            f"{said}: lower `instructions` in {GATE_FILE.name} to keep the gain",
        )
    return True, said


def measured_commit(root: Path) -> str | None:
    """The commit a count in the checkout `root` measures, or `None` when files differ from it
    or git cannot tell."""

    def git(*args: str) -> str | None:
        found = subprocess.run(
            ["git", "-C", str(root), *args],
            capture_output=True,
            text=True,
            check=False,
        )
        return found.stdout.strip() if found.returncode == 0 else None

    if git("status", "--porcelain") != "":
        return None
    return git("rev-parse", "--verify", "HEAD") or None


def count_key(commit: str, setup: CalibratedGate) -> str:
    """Name a stored count by the complete source trees sent to the verifier.

    Staging can advance without changing any streamed input. A worker based on that revision
    can reuse the previous count when the counting command, tools and calibration match.
    """
    # Git attributes outside the streamed directories can affect the worktree file bytes.
    attributes = (".gitattributes", "client/.gitattributes", "docs/.gitattributes")
    trees = subprocess.run(
        ["git", "ls-tree", "-z", commit, "--", *bench.COUNT_SOURCES, *attributes],
        cwd=paths.REPO,
        capture_output=True,
        check=False,
    )
    source = (
        hashlib.sha256(trees.stdout).hexdigest()
        if trees.returncode == 0 and trees.stdout
        else commit
    )
    parts = (
        source,
        setup.runtime,
        setup.profile.digest,
        parallel_gate_body(setup.rollout, jobs=1),
        TRACKED,
        champion_counts.STEPS_BENCH,
    )
    digest = hashlib.sha256(json.dumps(parts, sort_keys=True).encode()).hexdigest()
    return f"{source[:12]}-{digest[:32]}"


def base_share(setup: CalibratedGate, commit: str | None, measured: int) -> str | None:
    """How much of a failing count the commit this work started from already had, from that
    commit's stored count, so that nobody measures it again. `None` when git cannot tell which
    commit that is or it is the one just counted."""
    from . import count_relative

    base = count_relative.started_from()
    if base is None or base == commit:
        return None
    found = bench.read_stored(count_key(base, setup))
    before = champion_total(found) if found else None
    if before is None:
        return (
            f"no count of the base commit {base[:12]} is stored on this machine, so how much of"
            " the excess it already had is unknown"
        )
    bar: int = setup.rollout.instructions

    def share(n: int) -> str:
        return f"{n:+,} instructions ({100.0 * n / bar:+.2f}% of the bar)"

    return (
        f"the base commit {base[:12]} already counted {before:,}, {share(before - bar)} against"
        f" the bar; this checkout adds {share(measured - before)}. The base's count is stored,"
        " so there is no need to measure it"
    )


def vm_ready() -> None:
    """Start the existing guest, or report why this verifier cannot measure."""
    error = calibration.SetupError
    if vm_host.NATIVE:
        # A Linux host counts on itself; `bench.provision_script` installs what is missing.
        return
    machine = platform.machine().lower()
    if system.WINDOWS and machine not in ("amd64", "x86_64"):
        raise error("the Windows count gate needs an x86-64 WSL distribution")
    if not system.WINDOWS and machine not in ("arm64", "aarch64"):
        raise error("the Lima count gate needs an ARM64 host")
    backend = "wsl" if system.WINDOWS else "limactl"
    if shutil.which(backend) is None:
        raise error(
            f"{backend} is missing; install it, then run `just bench-count` once"
        )
    if vm_host.status(bench.VM) is None:
        raise error(f"no {bench.VM} VM; run `just bench-count` once to create it")
    if bench.vm_ensure() != 0:
        raise error(f"could not start the {bench.VM} VM")


# The distribution packages the probe reports as `dpkg:<package>`, which a profile's sharer must
# match exactly (calibration.py). Static musl count binaries link no host C library or C compiler,
# so only Valgrind's distribution package is pinned.
PROBED_PACKAGES = ("valgrind",)


def observe_runtime(root: Path) -> dict[str, str]:
    """Read the tool versions inside the guest that actually runs the counts. A Linux host,
    except a Codex Cloud worker provisioned by `setup_codex.sh`, first installs what
    `bench.provision_script` provides, with its output kept off the probe's."""
    vm_ready()
    channel = tomllib.loads((root / "rust-toolchain.toml").read_text())["toolchain"][
        "channel"
    ]
    runner = bench.locked_version((root / "Cargo.lock").read_text(), "gungraun")
    provision = ""
    if (
        vm_host.NATIVE
        and runner is not None
        and not os.environ.get("VELLUM_CODEX_HOME")
    ):
        provision = f"{{\n{bench.provision_script(channel, runner)}\n}} >&2\n"
    packages = " ".join(PROBED_PACKAGES)
    rustc = f"rustc +{shlex.quote(channel)}"
    script = f"""set -e
{provision}. /etc/os-release
if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
printf 'guest=%s %s\\n' "$ID" "$VERSION_ID"
printf 'arch=%s\\n' "$(uname -m)"
printf 'valgrind=%s\\n' "$(valgrind --version)"
printf 'rustc=%s\\n' "$({rustc} --version)"
printf 'gungraun=%s\\n' "$(gungraun-runner --version)"
dpkg-query -W -f='${{db:Status-Status}} {calibration.PACKAGE_PREFIX}${{Package}}=${{Version}}\\n' {packages} 2>/dev/null \\
  | sed -n 's/^installed //p' || true
if ! dpkg-query -W -f='${{db:Status-Status}}\\n' valgrind 2>/dev/null | grep -qx installed \\
   && [ -n "${{VELLUM_CODEX_HOME:-}}" ] \\
   && [ -f "$VELLUM_CODEX_HOME/valgrind/version" ]; then
  printf '{calibration.PACKAGE_PREFIX}valgrind=%s\\n' "$(cat "$VELLUM_CODEX_HOME/valgrind/version")"
fi
"""
    probe = subprocess.run(
        bench.vm_command(script, workdir="/"),
        cwd=vm_host.shell_host_cwd(),
        capture_output=True,
        text=True,
        check=False,
    )
    keys = ("guest", "arch", "valgrind", "rustc", "gungraun")
    observed: dict[str, str] = {}
    for line in probe.stdout.splitlines():
        key, separator, value = line.partition("=")
        if separator:
            observed[key] = value
    if probe.returncode or not all(observed.get(key) for key in keys):
        raise calibration.SetupError(
            f"could not identify tools in {bench.VM}; run `just bench-count` once"
        )
    if runner is None or runner not in observed["gungraun"].split():
        raise calibration.SetupError(
            f"{bench.VM} needs Gungraun {runner}; run `just bench-count` once"
        )
    backend = "native" if vm_host.NATIVE else "wsl" if system.WINDOWS else "lima"
    return {
        "backend": backend,
        **{key: observed[key] for key in keys},
        **{
            key: value
            for key, value in observed.items()
            if key.startswith(calibration.PACKAGE_PREFIX) and value
        },
    }


# The gate reads totals and no line numbers, so its build leaves line tables out of this
# workspace's crates, which takes 7% of their compile time and changes no instruction. Third-party
# crates keep theirs, so that a worktree's `just bench-count`, whose target starts as a copy of the
# gate's and which needs line numbers for `callgrind_annotate`, can reuse them.
NO_LINE_TABLES = (
    "--config",
    "profile.bench.debug=false",
    "--config",
    'profile.bench.package."*".debug="line-tables-only"',
)


def parallel_gate_build(rollout: Gate) -> list[str]:
    """The single `cargo bench --no-run` command that builds every binary this gate run needs."""
    benches: list[str] = []
    files = [rollout.benchmark.split("::")[0]]
    files += [name.split("::")[0] for name in TRACKED.values()]
    for file in dict.fromkeys(files):
        benches += ["--bench", file]
    return bench.cargo_count_bench(
        [*NO_LINE_TABLES, *benches, "--no-run", "--message-format=json"]
    )


def prebuild_command(root: Path) -> list[str]:
    """The build that a landing's run of every `counts` check does: the champion and tracked
    benchmarks, read from the gate file at `root` with no calibration.
    `vl cloud-pack` runs it so that a cloud container's count gate finds every unit built. A
    run of fewer checks builds a subset of the same units."""
    data = tomllib.loads((root / GATE_FILE).read_text(encoding="utf-8"))
    rollout = Gate(str(data["benchmark"]), 0, 0.0)
    return parallel_gate_build(rollout)


# The gate reads only `Ir`, so Callgrind need not simulate the caches, which Gungraun turns on
# by default and which takes a quarter of the measurement's CPU time.
CALLGRIND_ARGS = "--callgrind-args=--cache-sim=no"


def cached_workload() -> list[str]:
    """Run one calibrated workload or reuse its count and steps under the VM lock."""
    return [
        '  local fingerprint="${fingerprints[$counted]:-}" saved=""',
        '  if [ -n "$fingerprint" ] && [ "$fingerprint" != "-" ]; then',
        '    saved="$cache/$fingerprint.out"',
        "  fi",
        '  if [ -n "$saved" ] && [ -s "$saved" ] && cat "$saved" >"$out/$tag.stdout"; then',
        '    echo "bench: reusing the stored $tag workload count" >&2',
        "  else",
        '    if ! GUNGRAUN_HOME="$out/$tag" "$@" >"$out/$tag.stdout" 2>"$out/$tag.stderr"; then',
        "      failed=1",
        "      saved=",
        "    fi",
        '    if [ -s "$out/$tag.steps" ]; then',
        '      if [ -n "$saved" ] && [ -s "$out/$tag.stdout" ]; then',
        '        cat "$out/$tag.stdout" "$out/$tag.steps" >"$saved.new" '
        '&& mv -f "$saved.new" "$saved" || true',
        "      fi",
        '      cat "$out/$tag.steps" >>"$out/$tag.stdout"',
        "    fi",
        "  fi",
    ]


def parallel_gate_body(rollout: Gate, jobs: int, *, workload_scope: str = "") -> str:
    """Builds the needed benchmark binaries once, then runs each requested benchmark in turn,
    with its own `GUNGRAUN_HOME`. Gungraun runs up to `jobs` of a group's benchmarks at the
    same time. Each is a process of its own, so its count does not depend on the others. Each
    appends the steps its decisions spent to one more output file. A base commit whose benchmarks
    predate that gives no steps, so its count comes without the per-deck table.
    """
    run = [
        '  GUNGRAUN_HOME="$out/$tag" "$@" >"$out/$tag.stdout" 2>"$out/$tag.stderr" || failed=1'
    ]
    steps = "champion_steps.stdout"
    prepare_cache = []
    workloads = [
        (tag, name, "rollout" if tag == "rollouts" else tag.replace("-", "_"))
        for tag, name in [("rollouts", rollout.benchmark), *TRACKED.items()]
    ]
    if workload_scope and rollout.benchmark == champion_counts.GATED:
        run = cached_workload()
        steps = "{tag}.steps"
        keys = shlex.join(["python3", "-c", champion_counts.WORKLOAD_KEYS])
        inputs = " ".join(
            f'{tag} "${variable}_bin" {shlex.quote(name)}'
            for tag, name, variable in workloads
        )
        prepare_cache = [
            'cache="$HOME/bench-workload-counts"',
            "fingerprints=()",
            "if tools=$(rustc --version && valgrind --version && gungraun-runner --version) "
            '&& mkdir -p "$cache"; then',
            f'  find "$cache" -type f -mtime +{COUNT_DAYS} -delete || true',
            f'  read -r -a fingerprints <<<"$({keys} {shlex.quote(workload_scope)} "$tools" {inputs})"',
            "fi",
        ]
    build = shlex.join(parallel_gate_build(rollout))
    lines = [
        "set -eo pipefail",
        progress("build: checking benchmark binaries with Cargo"),
        "bins=$(",
        f"  {build} | python3 -c 'import json, sys",
        "for line in sys.stdin:",
        '  if not line.startswith("{"): continue',
        "  msg = json.loads(line)",
        '  if msg.get("reason") == "compiler-message":',
        '    sys.stderr.write(msg.get("message", {}).get("rendered") or "")',
        '  if msg.get("reason") == "compiler-artifact" and msg.get("executable"):',
        '    print(msg["target"]["name"], msg["executable"])',
        "'",
        ")",
    ]
    rollout_target = rollout.benchmark.split("::")[0]
    lines.append(
        f"rollout_bin=$(printf '%s\\n' \"$bins\" | awk '$1==\"{rollout_target}\"{{print $2}}')"
    )
    lines.append('test -n "$rollout_bin"')
    for series, name in TRACKED.items():
        variable = series.replace("-", "_")
        lines.append(
            f"{variable}_bin=$(printf '%s\\n' \"$bins\" | awk '$1==\"{name.split('::')[0]}\"{{print $2}}')"
        )
        lines.append(f'test -n "${variable}_bin"')
    lines += [
        progress("count: running benchmarks"),
        'mkdir -p "$GUNGRAUN_HOME"',
        'out=$(mktemp -d "$GUNGRAUN_HOME/run.XXXXXX")',
        "trap 'rm -rf -- \"$out\"' EXIT",
        f"count_jobs={max(1, jobs)}",
        "cpus=$(nproc)",
        "if ((count_jobs > cpus)); then count_jobs=$cpus; fi",
        *prepare_cache,
        "counted=0",
        "failed=0",
        "run() {",
        '  local tag="$1"; shift',
        *run,
        "  counted=$((counted + 1))",
        "  " + progress(f"count: $counted of {len(TRACKED) + 1} benchmarks finished"),
        "}",
    ]
    counting = f'--bench --output-format=json {CALLGRIND_ARGS} "--parallel=$count_jobs"'
    for tag, name, variable in workloads:
        steps_file = steps.format(tag=tag)
        lines.append(
            f'run {tag} "${variable}_bin" {counting} '
            f'"--envs=LUCCA_STEPS=$out/{steps_file}" {shlex.quote(name)}'
        )
    lines += [
        progress("measurement finished"),
        'for f in "$out"/*.stderr; do [ -s "$f" ] && cat "$f" >&2; done',
        'for f in "$out"/*.stdout; do [ -s "$f" ] && cat "$f"; done',
        # The script's status is its last command's (avoid `exit` in Ubuntu's login shell).
        'test "$failed" = 0',
    ]
    return "\n".join(lines)


def measure(
    setup: CalibratedGate, commit: str | None, *, base: bool = False
) -> tuple[int, str, bool]:
    """Collect the raw output on this verifier before judging it for this checkout.
    The guest also stores it, but asking the guest again starts another connection,
    sends the sources and can take another place in the queue before the first finishes.
    """
    cargo = parallel_gate_build(setup.rollout)
    scope = (
        json.dumps(
            (setup.profile.digest, setup.runtime, CALLGRIND_ARGS), sort_keys=True
        )
        if commit is not None
        else ""
    )
    body = parallel_gate_body(setup.rollout, bench.count_jobs(), workload_scope=scope)
    if commit is None:
        code, out = bench.run_count(cargo, bench.GATE_NAME, body=body, key=None)
        return code, out, False

    key = count_key(commit, setup)
    tools = count_publish.shared_runtime(setup.runtime)
    shared = count_key(commit, replace(setup, runtime=tools))
    folder = paths.cache_root() / "champion-counts"
    folder.mkdir(exist_ok=True)
    result = folder / f"{key}.out"
    with ExitStack() as stack:
        wait = 0
        while True:
            try:
                stack.enter_context(
                    system.file_lock(folder / f"{key}.lock", timeout=wait)
                )
                break
            except system.LockHeld:
                if not wait:
                    print(f"{MARK}VM queue: waiting for count {key}", file=sys.stderr)
                else:
                    bench.log(f"still waiting for count {key}")
                wait = 300

        if wait:
            print(f"{MARK}collecting count {key}", file=sys.stderr)
            if not base and measured_commit(paths.REPO) != commit:
                bench.log("checkout changed while waiting for the count")
                return CANNOT_RUN, "", False
        cutoff = time.time() - COUNT_DAYS * 86400
        try:
            out = (
                result.read_text(encoding="utf-8")
                if result.stat().st_mtime >= cutoff
                else ""
            )
        except FileNotFoundError:
            out = ""
        if out:
            bench.log(f"collected count for the same benchmark inputs ({key})")
            count_publish.publish(setup.profile, shared, out)
            return 0, out, True

        # The native guest's cached output is available before we archive the checkout.
        # Keep the guest's own reuse check for counts published while a run is queued.
        stored = bench.read_stored(key) if base else read_local_count(key)
        if stored and champion_total(stored):
            if not base and measured_commit(paths.REPO) != commit:
                return 0, stored, False
            out = stored
        elif (
            base
            and (published := count_publish.fetch(setup.profile, shared))
            and champion_total(published)
        ):
            bench.log(f"downloaded the count of base commit {commit[:12]} ({shared})")
            out = published
        else:
            root: Path | vm_host.Commit = paths.REPO
            if base:
                bench.log(f"counting base commit {commit[:12]}")
                root = vm_host.Commit(commit)
            code, out = bench.run_count(
                cargo, bench.GATE_NAME, body=body, key=key, root=root
            )
            if code != 0:
                return code, out, False
            # A commit's files cannot change while they are counted.
            changed = not base and measured_commit(paths.REPO) != commit
            if changed or not champion_total(out):
                bench.forget_stored(key)
                return 0, out, False
        # Publish only complete output. The OS releases the lock if the owner dies.
        partial = folder / f"{key}.new"
        partial.write_text(out, encoding="utf-8")
        partial.replace(result)
        for old in folder.glob("*.out"):
            try:
                if old.stat().st_mtime < cutoff:
                    old.unlink()
            except FileNotFoundError:
                pass
        count_publish.publish(setup.profile, shared, out)
        return 0, out, True


def compare_base(setup: CalibratedGate, commit: str | None, out: str) -> int:
    """Judge a worker over the bar without counting the worker a second time."""
    from . import count_relative

    base = count_relative.started_from()
    if base is None:
        bench.log(
            "cannot identify the base commit; fetch origin/staging or use --relative BASE"
        )
        return 2
    if base == commit:
        previous = out
    else:
        code, previous, recorded = measure(setup, base, base=True)
        if code or not recorded:
            bench.log(f"could not verify the count for base commit {base[:12]}")
            return code or 2
    gate = setup.rollout
    before = count_relative.read_counts(previous, gate.benchmark)
    after = count_relative.read_counts(out, gate.benchmark)
    if isinstance(before, str) or isinstance(after, str) or before.rollout <= 0:
        bench.log("missing or invalid count for the relative comparison")
        return 2
    drift = before.rollout - gate.instructions
    report_drift(setup, base, before.rollout)
    ok, lines = count_relative.judge_relative(gate, before, after)
    bench.log(
        f"staging base {base[:12]} counted {before.rollout:,}, {drift:+,} instructions "
        f"({100 * drift / gate.instructions:+.2f}%) against the bar. "
        f"This checkout adds {after.rollout - before.rollout:+,} instructions."
    )
    for line in lines:
        bench.log(line)
    if ok:
        bench.log(
            f"passed within the {gate.tolerance_percent}% allowance against the base"
        )
    return 0 if ok else 1


def report_drift(setup: CalibratedGate, base: str, measured: int) -> None:
    """Files the creep ticket that the count `measured` of the staging commit `base` calls for.
    It only reports: no failure here changes what the worker's own run says."""
    from . import count_trend
    from .ignite.rest import IgniteTickets

    gate = setup.rollout
    try:
        for line in count_trend.report_base(
            base,
            measured,
            gate.instructions,
            judge(gate, measured)[0],
            count_trend.bar_moved_at(base, GATE_FILE.as_posix()),
            IgniteTickets(),
            setup.profile.verifier,
            setup.profile.digest,
        ):
            bench.log(line)
    except Exception as error:  # noqa: BLE001 - best effort by design
        bench.log(f"count trend: {error}")


def look_for_drift(
    setup: CalibratedGate, commit: str | None, measured: int, out: str
) -> None:
    """For a worker's passing count that is near the tolerance: counts the commit the work
    started from, unless its count is stored or a creep ticket is already open, and reports it.
    Without this, staging drifts unseen between two daily sweeps until workers' runs fail.
    """
    from . import count_relative, count_trend
    from .ignite.rest import IgniteTickets

    try:
        if not count_trend.base_may_have_drifted(
            measured, setup.rollout.instructions, IgniteTickets()
        ):
            return
        base = count_relative.started_from()
        if base is None:
            return
        if base != commit:
            bench.log(
                "this checkout passes and is near the tolerance. Checking the staging"
                " base for drift"
            )
            code, out, recorded = measure(setup, base, base=True)
            if code or not recorded:
                return
        before = champion_total(out)
    except Exception as error:  # noqa: BLE001 - best effort by design
        bench.log(f"count trend: {error}")
        return
    if before is not None:
        report_drift(setup, base, before)


def count_gate(args: argparse.Namespace) -> int:
    # Imported here: `count_relative` builds on this module's helpers.
    from . import count_relative

    relative = getattr(args, "relative", None)
    if relative is not None:
        if args.measure or args.environment:
            bench.log("--relative takes no other option")
            return 2
        return count_relative.relative_gate(relative or None)
    try:
        if args.environment:
            print(
                json.dumps(
                    {
                        "verifier": calibration.verifier(),
                        "runtime": observe_runtime(paths.REPO),
                    }
                )
            )
            return 0
        setup = load_gate(paths.REPO)
    except (calibration.SetupError, OSError) as error:
        bench.log(str(error))
        # Ignite's `counts` family (`--measure`) needs the calibrated verdict; anyone else gets
        # the before and after counts.
        if vm_host.NATIVE and not (args.measure or args.environment):
            bench.log(
                "this Linux host has no calibration it matches, so the gate compares this"
                " checkout with the commit its work started from instead"
            )
            return count_relative.relative_gate(None)
        return CANNOT_RUN
    sharing = (
        f"{setup.profile.sharer} sharing verifier {setup.profile.verifier}'s calibration"
        if setup.profile.sharer
        else f"verifier {setup.profile.verifier}, calibration"
    )
    bench.log(f"{sharing} at {setup.profile.revision[:12]}")
    gate = setup.rollout
    commit = measured_commit(paths.REPO)
    code, out, recorded = measure(setup, commit)
    if code != 0:
        return code if code == CANNOT_RUN else vm_host.vm_failed(code, bench.VM)
    measured = champion_total(out)
    tracked = {
        series: n
        for series, name in TRACKED.items()
        if (n := counted(out, name)) is not None
    }
    if measured is None:
        bench.log(f"Gungraun reported no count for {gate.benchmark}")
        return 2
    if args.measure and commit is not None and not recorded:
        bench.log("checkout changed during the count")
        return CANNOT_RUN
    ok, message = judge(gate, measured)
    if not ok and not args.measure:
        bench.log(
            f"{gate.benchmark}: {measured:,} instructions exceed the tolerance "
            f"against the bar of {gate.instructions:,}. Comparing with the base."
        )
    else:
        bench.log(f"{gate.benchmark}: {message}")
    if (
        args.measure
        and not ok
        and (share := base_share(setup, commit, measured)) is not None
    ):
        bench.log(share)
        message = f"{message}. {share[0].upper()}{share[1:]}"
    for line in champion_lines(out, measured, tracked):
        bench.log(line)
    if not ok and not args.measure:
        return compare_base(setup, commit, out)
    if not args.measure:
        look_for_drift(setup, commit, measured, out)
    deck_values = champion_counts.per_step_by_deck(
        champion_counts.decide_counts(out), champion_counts.steps_by_pairing(out)
    )
    if args.measure:
        # Ignite's `counts` family judges the trend itself and files its tickets.
        Path(args.measure).write_text(
            json.dumps(
                {
                    "measured": measured,
                    "bar": gate.instructions,
                    "ok": ok,
                    "message": message,
                    # Counting this commit again would print the stored output.
                    "recorded": recorded,
                    "verifier": setup.profile.verifier,
                    "calibration": setup.profile.digest,
                    "tracked": tracked,
                    "decks": deck_values,
                }
            )
            + "\n"
        )
    return 0 if ok else 1


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "count-gate",
        help="compare over-budget instruction counts with the base commit",
    )
    p.add_argument(
        "--measure",
        metavar="FILE",
        help="write the count, the bar and the verdict to FILE as JSON and leave the trend's"
        " tickets to the caller",
    )
    p.add_argument(
        "--relative",
        metavar="BASE",
        nargs="?",
        const="",
        help="on a Linux host, count BASE (by default the commit this branch started from) and"
        " this checkout and judge the change, with no calibration. A Linux host with no calibration does this without the flag",
    )
    p.add_argument(
        "--environment",
        action="store_true",
        help="print the verifier ID and guest runtime for calibration",
    )
    p.set_defaults(func=count_gate)


def main(argv: list[str]) -> int:
    """`python -m vellum_tools.count_gate count-gate ...`: the count gate without `cli.py`, so that
    Ignite's `counts` family loads only this module and the ones it declares as inputs.
    """
    parser = argparse.ArgumentParser(prog="vellum_tools.count_gate")
    register(parser.add_subparsers(dest="command", required=True))
    args = parser.parse_args(argv)
    if args.command != "count-gate":
        parser.error("only count-gate runs this way; run the others as `vl <command>`")
    return int(count_gate(args))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
