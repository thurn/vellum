"""`just count-gate --relative [<base>]` counts the base commit and this checkout on the same
host, and judges the change between them. With no base it uses the commit the work started
from, where this branch meets the landing branch ([`started_from`]). It needs no calibrated
verifier. It runs only on a Linux host (`vm_host.NATIVE`), which needs no VM. It counts twice
unless the base's count is stored, so its first run takes longer than the calibrated gate. The base's sources come from git's objects, with no
second checkout. Both sides build from one folder that receives each side's files in turn
(`bench.run_count`), so the second side compiles only the crates that differ and the crates that
depend on them. A side that is a commit stores its count, as the calibrated gate does, so the
next attempt from the same base builds and counts only the checkout. Tip verification still
judges the calibrated bars on the fleet's verifiers.

A cloud container normally shares cygnus's calibration (`sharers` in count-gate.toml, and
calibration.py) and gets the calibrated verdict. A plain `just count-gate` on a Linux host whose
tools match no calibration, such as a container after an Ubuntu update to one of its packages,
runs the relative comparison by itself, so a ticket, a skill or a guide can say "run
`just count-gate`" for every machine and never needs a separate instruction for the cloud.
"""

from __future__ import annotations

import os
import subprocess
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

from . import bench, calibration, champion_counts, count_gate, paths, vm_host
from .count_gate import (
    GATE_FILE,
    TRACKED,
    CalibratedGate,
    Gate,
    champion_total,
    counted,
    parallel_gate_body,
    parallel_gate_build,
)


@dataclass(frozen=True)
class Counts:
    """One side of a relative run: the champion count and the tracked counts."""

    rollout: int
    tracked: dict[str, int]
    # Each deck's instructions per step (`champion_counts.deck_rows`).
    decks: dict[str, float] = field(default_factory=dict)


def read_counts(out: str, rollout: str) -> Counts | str:
    """The counts in one run's output, or what is missing from it."""
    measured = champion_total(out)
    if measured is None:
        return f"Gungraun reported no count for {rollout}"
    tracked = {
        series: n
        for series, name in TRACKED.items()
        if (n := counted(out, name)) is not None
    }
    decks = champion_counts.per_step_by_deck(
        champion_counts.decide_counts(out), champion_counts.steps_by_pairing(out)
    )
    return Counts(measured, tracked, decks)


def judge_relative(gate: Gate, before: Counts, after: Counts) -> tuple[bool, list[str]]:
    """Judges the change from `before` to `after`. The champion count fails a rise past the
    gate's tolerance, as the calibrated gate does against its bar.
    """
    change = 100.0 * (after.rollout - before.rollout) / before.rollout
    ok = change <= gate.tolerance_percent
    said = (
        f"{gate.benchmark}: {before.rollout:,} instructions before, {after.rollout:,} after, "
        f"{change:+.3f}%"
    )
    lines = [
        (
            said
            if ok
            else f"{said}: over the {gate.tolerance_percent}% tolerance. Make the new cost free "
            f"for these decks"
        )
    ]
    for series, name in TRACKED.items():
        if series in before.tracked and series in after.tracked:
            was, now = before.tracked[series], after.tracked[series]
            lines.append(
                f"{name}: {was:,} before, {now:,} after, {100.0 * (now - was) / was:+.3f}%,"
                " tracked and not gated"
            )
        elif series in after.tracked:
            # A series that the starting commit does not count yet.
            lines.append(
                f"{name}: {after.tracked[series]:,} after, tracked and not gated"
            )
    for deck, now in sorted(after.decks.items()):
        if deck in before.decks:
            was = before.decks[deck]
            lines.append(
                f"{deck}: {was:,.0f} instructions per step before, {now:,.0f} after, "
                f"{100.0 * (now - was) / was:+.3f}%"
            )
    return ok, lines


# The branches a change lands on, in the order to try them. The commit where this branch meets
# the first one that exists is the one the work started from, also after a rebase onto a newer
# tip.
LANDING_REFS = ("origin/staging", "origin/master")


def started_from() -> str | None:
    """The commit this checkout's work started from, or `None` when git cannot tell, as in a
    shallow clone that lacks the landing branch's history."""
    for ref in LANDING_REFS:
        found = subprocess.run(
            ["git", "-C", str(paths.REPO), "merge-base", "HEAD", ref],
            capture_output=True,
            text=True,
            check=False,
        )
        if found.returncode == 0 and found.stdout.strip():
            return found.stdout.strip()
    return None


def base_commit(base: str) -> vm_host.Commit:
    """The commit that `base` names."""
    sha = subprocess.run(
        ["git", "-C", str(paths.REPO), "rev-parse", "--verify", f"{base}^{{commit}}"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    return vm_host.Commit(sha)


# The environment variables that change what Cargo builds or what Gungraun counts. A count
# stored under other values of them is not a count of the same thing.
BUILD_ENVIRONMENT = (
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "CARGO_BUILD_",
    "CARGO_PROFILE_",
    "CARGO_TARGET_",
    "RUSTC",
    "RUSTUP_TOOLCHAIN",
    "GUNGRAUN_",
)
# These name folders, or how many jobs to run, and change no instruction. The count script sets
# each of them itself.
IGNORED_ENVIRONMENT = (
    "CARGO_BUILD_BUILD_DIR",
    "CARGO_BUILD_JOBS",
    "CARGO_TARGET_DIR",
    "GUNGRAUN_HOME",
)


def relative_setup(gate: Gate) -> CalibratedGate | None:
    """What a stored count of a relative run must match besides its sources: this host's tools
    and the build's environment. It has no calibration, and its profile has a name of its own,
    so the calibrated gate never reads these counts. `None` when the tools cannot be
    identified, and then no count is stored or reused."""
    try:
        runtime = count_gate.observe_runtime(paths.REPO)
    except (calibration.SetupError, OSError) as error:
        bench.log(f"{error}; counting both sides without stored counts")
        return None
    runtime.update(
        (f"env:{name}", value)
        for name, value in os.environ.items()
        if name.startswith(BUILD_ENVIRONMENT) and name not in IGNORED_ENVIRONMENT
    )
    profile = calibration.Profile("relative", "uncalibrated", "", runtime, {})
    return CalibratedGate(profile, gate, runtime)


def relative_gate(base: str | None) -> int:
    """Counts the champion benchmark at `base` (by default [`started_from`]) and in
    this checkout, both on this host, and judges the change. 0 if it passes, 1 if it fails, 2
    if nothing could be judged.
    """
    if not vm_host.NATIVE:
        bench.log(
            "--relative runs only on a Linux host; a calibrated verifier runs the gate itself"
        )
        return 2
    if base is None:
        base = started_from()
        if base is None:
            refs = " or ".join(LANDING_REFS)
            bench.log(
                f"could not find where this branch meets {refs}; fetch it, or pass the commit"
                " your work started from as `--relative <base>`"
            )
            return 2
    try:
        text = (paths.REPO / GATE_FILE).read_text(encoding="utf-8")
        data = tomllib.loads(text)
        gate: Gate = Gate(str(data["benchmark"]), 0, float(data["tolerance_percent"]))
    except (OSError, ValueError, KeyError, TypeError) as error:
        bench.log(f"invalid {GATE_FILE.name}: {error}")
        return 2
    try:
        commit = base_commit(base)
    except subprocess.CalledProcessError as error:
        bench.log(f"could not find the commit {base}: {error}")
        return 2
    build: list[str] = parallel_gate_build(gate)
    setup: CalibratedGate | None = relative_setup(gate)

    def count(root: Path | vm_host.Commit) -> tuple[int, str]:
        """Counts one side, or collects its stored count. A checkout with uncommitted changes
        has no commit to store a count under, so it is always counted."""
        is_base = isinstance(root, vm_host.Commit)
        bench.log(f"counting {base}" if is_base else "counting this checkout")
        if isinstance(root, vm_host.Commit):
            sha: str | None = root.sha
        else:
            sha = count_gate.measured_commit(root)
        if setup is not None and sha is not None:
            code, out, _ = count_gate.measure(setup, sha, base=is_base)
            return code, out
        body = parallel_gate_body(gate, bench.count_jobs())
        return bench.run_count(build, bench.GATE_NAME, body=body, root=root)

    sides: list[Path | vm_host.Commit] = [commit, paths.REPO]
    # Let the checkout whose file times match the restored pack seed the
    # mirror first. The script checks ownership again under the lock.
    if bench.native_count_owns_target(build, bench.GATE_NAME, paths.REPO):
        sides.reverse()
    outputs: dict[str, str] = {}
    for root in sides:
        code, out = count(root)
        if code != 0:
            # With one side missing nothing can be judged, so the other is not counted.
            return vm_host.vm_failed(code, bench.VM)
        outputs[str(root)] = out
    out_before, out_after = outputs[str(commit)], outputs[str(paths.REPO)]
    before = read_counts(out_before, gate.benchmark)
    after = read_counts(out_after, gate.benchmark)
    for side, found in (("before", before), ("after", after)):
        if isinstance(found, str):
            bench.log(f"{side}: {found}")
            return 2
        if found.rollout <= 0:
            bench.log(f"{side}: invalid count of {found.rollout} instructions")
            return 2
    assert isinstance(before, Counts) and isinstance(after, Counts)
    ok, lines = judge_relative(gate, before, after)
    for line in lines:
        bench.log(line)
    return 0 if ok else 1
