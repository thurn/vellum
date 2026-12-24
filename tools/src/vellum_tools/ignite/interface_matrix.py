"""Choose replay windows while retaining each story's recent failures."""

from __future__ import annotations

import hashlib
import json
import subprocess
from collections.abc import Callable, Iterable
from dataclasses import dataclass
from functools import cache
from pathlib import Path

from . import Listed, listed, stage_history
from .client_profile_digests import PROFILE_FILES, window_key
from .rust import asked


@dataclass(frozen=True)
class Replay(Listed):
    candidate_required: bool = False


def emit(rows: Iterable[Listed]) -> None:
    for row in rows:
        if isinstance(row, Replay) and row.candidate_required:
            print(
                json.dumps(
                    {
                        "check": row.check,
                        "inputs": row.inputs,
                        "digest": row.digest,
                        "candidate_required": True,
                    }
                ),
                flush=True,
            )
        else:
            listed([row])


Window = tuple[float, float, float]
Split = Callable[[str], tuple[str, tuple[str, ...]]]


@cache
def key(label: str) -> bytes:
    size, _, scale = label.partition("@")
    width, height = size.split("x")
    return window_key(float(width), float(height), float(scale or "1"))


def windows(root: Path, stage: str, changed: frozenset[str]) -> set[bytes]:
    """Use the inspector's named profiles, including the usual desktop window."""
    profiles: dict[str, list[Window]] = {}
    usual: dict[str, Window] = {}
    thresholds: set[float] = set()
    extra: list[Window] = []
    for name in PROFILE_FILES:
        path = f"data/client/profiles/{name}.json"
        profile = json.loads((root / path).read_text())
        matrix = profile["test_matrix"]
        entries = matrix["windows"]
        sizes = [e["window"] if isinstance(e, dict) else e for e in entries]
        profiles[name] = [(w, h, s) for w, h, s in sizes]
        usual[name] = profiles[name][matrix["usual_window"]]
        if stage in {"gate", "edited"} and (
            path in changed or any("kit_base/src/data/profiles/" in p for p in changed)
        ):
            extra.append(usual[name])
            if "shorter_side_below" in profile:
                thresholds.add(float(profile["shorter_side_below"]))
    desktop = profiles["desktop"]
    area = lambda w: w[0] * w[1]
    smallest = min(profiles["phone"], key=area)
    if stage == "candidate":
        # The tablet is the landscape window nearest a 10-inch display in points.
        tablet = min(desktop, key=lambda w: abs(w[0] - 1180) + abs(w[1] - 820))
        selected = [smallest, tablet, max(desktop, key=area)]
    else:
        selected = extra if stage == "edited" else [smallest, usual["desktop"], *extra]
        all_sizes = [s for group in profiles.values() for s in group]
        for boundary in thresholds:
            below = [s for s in all_sizes if min(s[:2]) < boundary]
            above = [s for s in all_sizes if min(s[:2]) >= boundary]
            if below:
                selected.append(max(below, key=lambda w: min(w[:2])))
            if above:
                selected.append(min(above, key=lambda w: min(w[:2])))
    return {window_key(*size) for size in selected}


def select(
    names: list[str],
    stage: str,
    root: Path,
    split: Split,
    cards: dict[str, list[str]],
) -> Iterable[tuple[str, bool]]:
    if stage in {"legacy", "author", "nightly"}:
        return ((name, False) for name in names)
    if stage not in {"candidate", "gate"}:
        raise ValueError(f"Unexpected interface stage {stage}")
    history: stage_history.History = stage_history.read()
    if stage == "candidate" and not history.known:
        # No proof that other sizes are clean. A narrower result cannot stand in
        # for the failures that a disconnected worker might have missed.
        return ((name, True) for name in names)
    edited: set[bytes] = (
        windows(root, "edited", history.paths)
        if stage == "candidate" and history.paths
        else set()
    )
    chosen: set[bytes] = windows(root, stage, history.paths)
    recent: set[tuple[str, str]] = set()
    for check in history.failed | history.required:
        family, _, name = check.partition(":")
        if family in {"client-interface", "client-interface-nightly"}:
            recording, _, window = split(name)[0].rsplit("/", 2)
            recent.add((recording, window))
    changed: frozenset[str] = history.paths if stage == "gate" else frozenset()
    crates: set[str] = {
        p.split("/")[2]
        for p in changed
        if p.startswith("client/crates/") and p.count("/") >= 3
    }
    only_features: bool = bool(crates) and all(
        p.startswith("client/crates/") for p in changed
    )
    only_cards: bool = bool(changed) and all(
        p.startswith("engine/cards/") and p.endswith(".rs") for p in changed
    )
    if only_features:
        represented = {
            name.split("/")[1] for name in names if name.startswith("story/")
        }
        only_features = crates <= represented

    def include(name: str) -> bool:
        if f"client-interface:{name}" in history.required:
            return True
        recording, _, window = split(name)[0].rsplit("/", 2)
        if stage == "candidate" and (
            (recording, window) in recent or key(window) in edited
        ):
            return True
        if key(window) not in chosen:
            return False
        if only_features:
            return name.startswith("story/") and name.split("/")[1] in crates
        if only_cards:
            return not changed.isdisjoint(cards.get(recording, []))
        return True

    # Every selected candidate variant is required, so admission under the family's small CPU
    # share cannot rotate one out and leave the candidate with fewer sizes than it selected.
    # A required variant that does not fit blocks the candidate. The gate keeps its
    # ordinary, rotatable selection.
    return ((name, stage == "candidate") for name in names if include(name))


# The scheduled nightly sweep lists one seventh of the matrix, chosen by the listed commit's
# day, so each slice finishes within the day the sweep gets and seven days cover every check.
SLICES = 7


def slice_of(group: str) -> int:
    """The slice a check group falls in. SHA-256, unlike Python's `hash`, gives every process
    and machine the same answer."""
    return int.from_bytes(hashlib.sha256(group.encode()).digest()[:8], "big") % SLICES


def daily_slice(
    rows: Iterable[Listed], day: int, group: Callable[[str], str]
) -> list[Listed]:
    """The rows whose group falls in `day`'s slice. Each check is grouped by `group` of its
    name after the family prefix (its recording), so the seats, windows and variants that
    replay one recording stay in the same slice and still share its decoding in one client
    process."""
    return [
        row
        for row in rows
        if slice_of(group(row.check.partition(":")[2])) == day % SLICES
    ]


def commit_day(root: Path) -> int:
    """The committer date of `root`'s checked-out commit, in whole days since the Unix epoch
    (UTC), so every listing of one commit picks the same slice."""
    stamp = subprocess.run(
        ["git", "log", "-1", "--format=%ct", "HEAD"],
        cwd=root,
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    return int(stamp) // 86400


# A test's group is the first part of its recording's name: a card's slug, or a fixture's name.
# These two hold the scenes that the inspector makes itself, which are in no list.
MADE_GROUPS: tuple[str, ...] = ("screen", "story")
# The stress boards, which the inspector also makes (`vellum_inspect::stress::Board`).
STRESS_GROUPS: tuple[str, ...] = ("stress-1024", "stress-stack", "stress-verbs")
# A run of tests from more groups than this plays them from the full pack.
MOST_GROUPS = 32


def group_of(name: str) -> str:
    return name.partition("/")[0]


def interface_groups(root: Path) -> dict[str, list[str]]:
    """The groups of the interface tests, read from the lists of the full pack
    (`vellum_inspect::full_pack`) without building or playing anything."""
    data = root / "data" / "client"
    names = (data / "corpus.txt").read_text(encoding="utf-8").split()
    for file in sorted((data / "conventions").glob("*.json")):
        entries = json.loads(file.read_text(encoding="utf-8"))["entries"].values()
        names += [entry["recording"] for entry in entries if entry.get("recording")]
    fixtures = json.loads((data / "fixtures.json").read_text(encoding="utf-8"))
    names += [fixture["name"] for fixture in fixtures["fixtures"]]
    groups = {group_of(name) for name in names} - set(STRESS_GROUPS)
    return {
        "groups": sorted(groups | set(MADE_GROUPS)),
        "reserved": list(STRESS_GROUPS),
    }


def requested_groups(args: list[str]) -> tuple[str, ...]:
    """The groups that a `list` or `run` command of an interface family needs, or `()` when it
    needs the full pack: a listing names its groups, and a run names its tests."""
    family, verb, *names = args
    if names[:1] == ["--stage"]:
        names = names[2:]
    if verb == "list":
        return tuple(name for name in names if not name.startswith("--"))
    groups = tuple(sorted({group_of(name) for name in asked(family, names)}))
    return groups if verb == "run" and len(groups) <= MOST_GROUPS else ()
