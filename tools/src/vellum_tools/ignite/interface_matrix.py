"""Choose replay windows while retaining each story's recent failures."""

from __future__ import annotations

import fnmatch
import hashlib
import json
import os
import subprocess
import tempfile
import tomllib
from collections.abc import Callable, Iterable
from dataclasses import dataclass
from functools import cache
from pathlib import Path

from ..client import pack, paths
from ..system import write_atomic_text
from . import Listed, listed, stage_history
from .client_profile_digests import PROFILE_FILES, window_key
from .rust import asked


@dataclass(frozen=True)
class Replay(Listed):
    candidate_required: bool = False
    rule_sample: bool = False


def emit(rows: Iterable[Listed]) -> None:
    for row in rows:
        flags: dict[str, bool] = {}
        if isinstance(row, Replay):
            if row.candidate_required:
                flags["candidate_required"] = True
            if row.rule_sample:
                flags["rule_sample"] = True
        if flags:
            line = {"check": row.check, "inputs": row.inputs, "digest": row.digest}
            print(json.dumps({**line, **flags}), flush=True)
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


# The plain desktop and phone windows, at which the rule sample plays every recording.
RULE_WINDOWS = ("1440x900", "375x647")


def rule_sample(names: Iterable[str], split: Split) -> frozenset[str]:
    """The interface tests that the gate of a change to a rule runs: each recording at each of
    `RULE_WINDOWS` that it has, from one seat, without a variant. A layout fault often shows at
    only one of the two windows, so half of the recordings at each would miss it: the two
    recordings that a new rule failed on 2026-12-23 fail at the desktop windows alone. The seat
    is the first one listed, the viewer's own except in the few recordings that have only the
    opponent's."""
    found: dict[tuple[str, str], str] = {}
    for name in names:
        if split(name)[1]:
            continue
        recording, _, window = name.rsplit("/", 2)
        if window in RULE_WINDOWS:
            found.setdefault((recording, window), name)
    return frozenset(found.values())


def edits_rules(root: Path, paths: Iterable[str]) -> bool:
    """Whether a path is one of the family's `rule_inputs`, the files that hold its rules."""
    manifest = tomllib.loads((root / "ignite/checks/client.toml").read_text())
    patterns = manifest["family"]["client-interface"]["rule_inputs"]
    return any(fnmatch.fnmatchcase(path, p) for path in paths for p in patterns)


def select(
    names: list[str],
    stage: str,
    root: Path,
    split: Split,
    cards: dict[str, list[str]],
) -> Iterable[tuple[str, bool, bool]]:
    if stage in {"legacy", "author", "nightly"}:
        return ((name, False, False) for name in names)
    if stage not in {"candidate", "gate"}:
        raise ValueError(f"Unexpected interface stage {stage}")
    history: stage_history.History = stage_history.read()
    if stage == "candidate" and not history.known:
        # No proof that other sizes are clean. A narrower result cannot stand in
        # for the failures that a disconnected worker might have missed.
        return ((name, True, False) for name in names)
    edited: set[bytes] = (
        windows(root, "edited", history.paths)
        if stage == "candidate" and history.paths
        else set()
    )
    chosen: set[bytes] = windows(root, stage, history.paths)
    recent: set[tuple[str, str]] = set()
    if stage == "candidate":
        for check in history.failed | history.required:
            family, _, name = check.partition(":")
            if family in {"client-interface", "client-interface-nightly"}:
                recording, _, window = split(name)[0].rsplit("/", 2)
                recent.add((recording, window))
    changed: frozenset[str] = history.paths if stage == "gate" else frozenset()
    # A gate with unknown changed paths also lists the sample. Otherwise only a
    # change to the rules needs to scan every recording for its two plain windows.
    sample: frozenset[str] = (
        rule_sample(names, split)
        if stage == "gate"
        and (not history.supplied_paths or edits_rules(root, history.paths))
        else frozenset()
    )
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
        if name in sample or f"client-interface:{name}" in history.required:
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
    return (
        (name, stage == "candidate", name in sample) for name in names if include(name)
    )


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
ALL_MADE_GROUPS: frozenset[str] = frozenset((*MADE_GROUPS, *STRESS_GROUPS))
# A run of tests from more groups than this plays them from the full pack.
MOST_GROUPS = 32
# A run of tests from up to this many recordings builds a partial pack with `--recordings`
# instead of the full corpus pack.
MOST_RECORDINGS = 256


def group_of(name: str) -> str:
    return name.partition("/")[0]


def card_slug(name: str) -> str:
    """Match `vellum_cli::specs::slug` so a recording's prefix maps back to its card file."""
    out: list[str] = []
    for ch in name:
        if ch.isascii() and ch.isalnum():
            out.append(ch.lower())
        elif out and out[-1] != "-" and ch in (" ", "-"):
            out.append("-")
    return "".join(out).rstrip("-")


def static_cards_by_recording(
    recordings: Iterable[str],
    names: dict[str, str],
    by_deck: dict[str, set[str]],
) -> dict[str, list[str]]:
    """Card inputs for each recording without building or reading a recordings pack: each card
    spec recording maps to its own card file, and each deck fixture maps to its deck's cards.
    """
    by_slug: dict[str, str] = {}
    for card_name, path in names.items():
        by_slug.setdefault(card_slug(card_name), path)
    found: dict[str, list[str]] = {}
    for recording in recordings:
        cards: set[str] = set(by_deck.get(recording, set()))
        if "/" in recording:
            slug = group_of(recording)
            if slug in by_slug:
                cards.add(by_slug[slug])
        if cards:
            found[recording] = sorted(cards)
    return found


def replay_manifest(binary: Path) -> str:
    """List current generated moments and keep required recordings in the inventory.

    The recorder can replace stale generated names when it builds a pack. A missing
    handwritten moment still needs a check so its absence is reported.
    """
    declared = pack.manifest(binary).splitlines()
    verified = pack.manifest(binary, verify=True).splitlines()
    rows = [row for row in declared if not pack.generated_name(row.partition("\t")[0])]
    rows.extend(row for row in verified if pack.generated_name(row.partition("\t")[0]))
    return "\n".join(sorted(rows))


def _inventory_key(
    root: Path, recorder: Path, inspector: Path, variants: Iterable[str]
) -> str:
    """Hash the programs and checkout files that produce the unfiltered test names."""
    # The recorder reads the fixtures, corpus and conventions. The inspector also
    # reads client tuning and discovers stories in directories with a Cargo manifest.
    patterns = (
        "data/client/corpus.txt",
        "data/client/*.json",
        "data/client/conventions/*.json",
        "data/client/effects/*.json",
        "data/client/profiles/*.json",
        "client/crates/*/Cargo.toml",
        "client/crates/*/**/*.story",
        "tools/src/vellum_tools/client/pack.py",
        "tools/src/vellum_tools/ignite/client.py",
        "tools/src/vellum_tools/ignite/interface_matrix.py",
    )
    digest = hashlib.sha256(json.dumps([1, list(variants)]).encode())
    inputs = {
        file.relative_to(root).as_posix(): file
        for pattern in patterns
        for file in root.glob(pattern)
    }
    for name, file in [
        ("record", recorder),
        ("client", inspector),
        *sorted(inputs.items()),
    ]:
        with file.open("rb") as opened:
            digest.update(json.dumps([name, file.is_symlink()]).encode())
            digest.update(hashlib.file_digest(opened, "sha256").digest())
    return digest.hexdigest()


def manifest_names(
    root: Path,
    recorder: Path,
    inspector: Path,
    variants: Iterable[str],
    list_names: Callable[[], list[str]],
) -> list[str]:
    """Reuse names across stages and retries. The current stage still selects and keys checks."""
    key = ""
    kept: Path | None = None
    if (
        os.environ.get("IGNITE_PROGRAMS")
        and not {"VELLUM_CLIENT_DATA", pack.PACK_ENV} & os.environ.keys()
    ):
        try:
            key = _inventory_key(root, recorder, inspector, variants)
            checkout = hashlib.sha256(os.fsencode(root)).hexdigest()[:16]
            kept = paths.cache() / f"ignite-interface-names-{checkout}.json"
            previous = json.loads(kept.read_text(encoding="utf-8"))
            if isinstance(previous, dict) and previous.get("key") == key:
                names = previous.get("names")
                if (
                    isinstance(names, list)
                    and names
                    and all(isinstance(name, str) for name in names)
                ):
                    return names
        except (OSError, ValueError):
            pass

    manifest = replay_manifest(recorder)
    with tempfile.TemporaryDirectory(prefix="vellum-manifest-") as tmp:
        file = Path(tmp) / "manifest.tsv"
        file.write_text(manifest, encoding="utf-8")
        with pack.using_manifest(file):
            names = list_names()
    if kept is not None:
        try:
            if _inventory_key(root, recorder, inspector, variants) == key:
                write_atomic_text(kept, json.dumps({"key": key, "names": names}))
        except OSError:
            pass
    return names


def uses_manifest(args: list[str]) -> bool:
    """Whether an interface listing can use the recorder manifest instead of building a full
    recordings pack: ungrouped listings for `client-interface` and `client-interface-nightly`.
    """
    return (
        len(args) >= 4
        and args[0] in ("client-interface", "client-interface-nightly")
        and args[1] == "list"
        and args[2] == "--stage"
        and not requested_groups(args)
    )


def requested_recordings(
    args: list[str], recording_of: Callable[[str], str]
) -> tuple[str, ...] | None:
    """The exact pack recordings a `run` command needs, `()` when every requested check is
    standalone (stories, screens, stress boards) and needs no pack, or `None` when the run
    spans more than `MOST_RECORDINGS` recordings and should use the full pack."""
    family, verb, *names = args
    if names[:1] == ["--stage"]:
        names = names[2:]
    if verb != "run":
        return None
    recs = tuple(
        sorted(
            {
                recording_of(name)
                for name in asked(family, names)
                if group_of(name) not in ALL_MADE_GROUPS
            }
        )
    )
    return recs if len(recs) <= MOST_RECORDINGS else None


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
