"""`just card ingest`: writes the card files that Phase's parse drafts completely and keeps only
those that pass every step of the landing rule, with no agent reading them.

It selects the store cards first printed in the crates named with `--crate` that have no card
file, are not complete from the store, have no entry in `data/card-escalations.json`, have
a layout the drafter reads (`draft.DRAFTED_LAYOUTS`), and have a complete draft
(`draft.Drafter`). It writes each as `just card new`
does, with no `scenarios` module, and adds the marker line (`marker.py`) that says nobody has
read it. `verify` then runs `STEPS` in the landing rule's order:

1. `build`: the file compiles.
2. `render`: its rendered rules text equals its Oracle text exactly.
3. `agree`: no ability differs from an audited card's ability with the same text.
4. `unmutated`: every node of the definition a game can read has a mutant.
5. `generated`: it has generated scenarios, and they kill every mutant where an oracle can see.
6. `oracles`: every scenario passes in XMage or Forge and fails in neither.
7. `ui`: its spec moments and recordings pass the interface rules.
8. `fuzz`: random games that include it raise no invariant.

A card that fails a step is not written: its file is deleted. One that passes them all stays
in the tree as outcome `kept`. `--measure` runs every step through `oracles` on every card (a
card stops only at `build`, `render` or a crash in `generated`, after which nothing can run),
so the report holds every reason each card fails at those steps, and then deletes every file
the run wrote. It runs `ui` and `fuzz` only over the cards that passed every earlier step,
since a card that already failed cannot land in this run: these two steps took most of a
measuring run's time while changing none of its figures. The counts by outcome and every
bucket of the steps through `oracles` are as if `ui` and `fuzz` had run on every card, but the
`ui` and `fuzz` buckets hold only the cards that reached them clean, and an `alone` count can
be higher than a full run would give for a card that would also have failed `ui` or `fuzz`.
`--dry-run` drafts and reports which
cards have a complete draft and writes no card file. The report goes to
`$VELLUM_CACHE/phase/ingest-<crates>.json` unless `--report` names another path (a value with no `/` is a file name in
that `phase/` directory). With a manifest, `--checkpoint KEY` saves each stage under
`$VELLUM_CACHE/phase/checkpoints/`. Omit `--report` for a unique cache report per attempt,
or pass a bare filename to choose its name in the cache. The command prints the report and
summary paths. Repeat the command in a clean checkout to resume from the last stage whose
inputs and results still match.
The `seconds` note gives wall times for selection, the baseline, writing, each step and
the whole run. The baseline overlaps checkpoint draft formatting. The `baseline` note
separates cache lookup and waiting from compilation and corpus signatures. Each stage
writes to `IGNITE_PROGRESS_FILE` as it starts so `ignite run --hang-limit` shows progress.

Ingest never edits a file it did not write, and never adds an entry to an allowlist,
`data/card-escalations.json` or any other list that would let a card through.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import tempfile
import time
from collections import Counter
from collections.abc import Sequence
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
from dataclasses import dataclass, field
from pathlib import Path
from typing import Protocol, cast

from .. import (
    card,
    card_check,
    card_header,
    card_new,
    card_store,
    draft,
    paths,
    phase_coverage,
    progress,
    set_groups,
    set_plan,
    store_cards,
    system,
)
from . import baseline_cache, checkpoint, marker
from .checkpoint_files import Files
from .report import InfrastructureError, Report, load, summary_path
from .report import merge as merge_reports
from .steps import agree, build, fuzz, generated, oracles, render, ui, unmutated

Json = card_store.Json


@dataclass(eq=False)
class Card:
    # The name the engine knows the card by (`engine_name`).
    name: str
    # The card file ingest wrote.
    path: Path
    crate: str
    draft: draft.Draft
    # The card's record in the card store, for its Oracle text.
    record: Json
    owner: Files | None = None

    def remove(self) -> None:
        """Deletes the file ingest wrote, and its set's directory if that is left empty."""
        if self.owner is not None and not self.owner.present(self.path):
            return
        self.path.unlink(missing_ok=True)
        if self.path.parent.is_dir() and not any(self.path.parent.iterdir()):
            self.path.parent.rmdir()


class Step(Protocol):
    name: str

    def run(self, cards: list[Card], report: Report, measure: bool) -> list[Card]:
        """Returns the cards that pass, calling `report.reject` for each that fails."""
        ...


# The steps of the landing rule, in its order.
STEPS: tuple[Step, ...] = (
    build.STEP,
    render.STEP,
    agree.STEP,
    unmutated.STEP,
    generated.STEP,
    oracles.STEP,
    ui.STEP,
    fuzz.STEP,
)

# The steps after whose failure nothing later can run, so even `--measure` stops a card there.
STOPPING: frozenset[str] = frozenset({"build", "render"})

# The steps that `--measure` runs only over the cards that passed every earlier step. They are
# the slowest and come last, and a card that already failed cannot land, so running them over
# it would only add buckets to the report at most of the run's cost.
CLEAN_ONLY: frozenset[str] = frozenset({"ui", "fuzz"})


def verify(
    cards: list[Card],
    report: Report,
    measure: bool,
    baseline: Path | None = None,
    resume: checkpoint.Checkpoint | None = None,
) -> list[Card]:
    """Runs `STEPS` on `cards` and returns those that passed all of them. Without `measure`
    a card stops at its first failure. With it, a card goes on after a failure, except to the
    steps of `CLEAN_ONLY`."""
    for found in cards:
        report.add(found.name)
    alive = list(cards) if resume is None else resume.alive
    steps: tuple[Step, ...] = tuple(
        ui.Ui(baseline) if step is ui.STEP and baseline is not None else step
        for step in STEPS
    )
    for i, step in enumerate(steps, 1):
        if resume is not None:
            if step.name in resume.reused:
                progress.say(
                    f"ingest: reused {step.name} from {resume.reused[step.name]}"
                )
                continue
        given = alive
        if measure and step.name in CLEAN_ONLY:
            given = [c for c in alive if not report.failed(c)]
        progress.say(f"ingest step {i}/{len(STEPS)} {step.name}: {len(given)} cards")
        try:
            with Timer(report, step.name):
                passed = step.run(given, report, measure)
        except InfrastructureError as error:
            report.fail_infrastructure(error)
            raise
        if not measure or step.name in STOPPING:
            alive = passed
        else:
            # A step deletes the file of a card nothing later can run, such as one whose
            # generated scenarios crash the engine.
            alive = [c for c in alive if c.path.is_file()]
        if resume is not None:
            resume.completed(step.name, cards, alive)
    return [c for c in alive if not report.failed(c)]


@dataclass
class Selection:
    # The selected cards' records and complete drafts, by name order.
    chosen: list[tuple[Json, draft.Draft]]
    # Why each other card of the crates was left out, with how many.
    skipped: Counter[str]
    # The reason for each skipped store name in an explicit manifest.
    skipped_names: dict[str, str] = field(default_factory=dict)


def _validate_manifest_names(raw: object) -> list[str]:
    """Validates that `raw` is a non-empty, sorted, unique list of non-empty card names."""
    if not isinstance(raw, list) or not raw:
        raise ValueError("manifest must be a non-empty JSON array of card names")
    names: list[str] = []
    for item in raw:
        if not isinstance(item, str) or not item.strip():
            raise ValueError("manifest entries must be non-empty strings")
        names.append(item)
    if len(set(names)) != len(names):
        raise ValueError("manifest contains duplicate card names")
    if names != sorted(names):
        raise ValueError("manifest card names must be sorted")
    return names


def load_manifest(path: Path) -> list[str]:
    """Reads and validates an explicit card manifest JSON file."""
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValueError(f"cannot read manifest {path}: {error}") from error
    return _validate_manifest_names(raw)


def manifest_sha256(path: Path) -> str:
    """Returns the SHA-256 hex digest of `path`'s raw bytes."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _skip_reason(
    record: Json,
    groups: set_groups.SetGroups,
    sources: card.Sources,
    escalations: dict[str, Json],
) -> str | None:
    """Returns why `record` is skipped before drafting, or None if it should be drafted."""
    name = str(record["name"])
    if groups.card_path(record, sources.cards).is_file():
        return "has a file"
    if store_cards.complete(record) is not None:
        return "complete from the store"
    if name in escalations:
        return "escalated"
    if record.get("layout") not in draft.DRAFTED_LAYOUTS:
        return f"layout {record.get('layout')}"
    return None


def select(
    crates: Sequence[str],
    sources: card.Sources,
    drafter: draft.Drafter,
    limit: int | None = None,
    manifest: Sequence[str] | None = None,
    cached: dict[str, draft.Draft] | None = None,
) -> Selection:
    groups = set_groups.SetGroups()
    escalations = cast(dict[str, Json], set_plan.read_object(sources.escalations))
    skipped: Counter[str] = Counter()
    chosen: list[tuple[Json, draft.Draft]] = []
    all_records = phase_coverage.all_records(sources.store)
    if manifest is not None:
        if crates:
            raise ValueError("cannot combine --crate and --manifest")
        if limit is not None:
            raise ValueError("cannot combine --limit and --manifest")
        names = _validate_manifest_names(list(manifest))
        by_name = {str(r["name"]): r for r in all_records}
        unknown = [n for n in names if n not in by_name]
        if unknown:
            sample = ", ".join(unknown[:5])
            raise ValueError(f"unknown card(s) in manifest: {sample}")
        skipped_names: dict[str, str] = {}
        for name in names:
            record = by_name[name]
            try:
                groups.group_of(record)
            except LookupError as error:
                raise ValueError(f"card {name!r} has no crate") from error
            reason = _skip_reason(record, groups, sources, escalations)
            if reason is None:
                proposal = drafter.draft(record) if cached is None else cached.get(name)
                if proposal is not None and proposal.complete:
                    chosen.append((record, proposal))
                    continue
                reason = "incomplete draft"
            skipped_names[name] = reason
            skipped[reason] += 1
        return Selection(chosen, skipped, skipped_names)
    records = sorted(all_records, key=lambda r: str(r["name"]))
    for record in records:
        try:
            crate = groups.group_of(record)
        except LookupError:
            continue
        if crate not in crates:
            continue
        reason = _skip_reason(record, groups, sources, escalations)
        if reason is not None:
            skipped[reason] += 1
        elif limit is not None and len(chosen) >= limit:
            skipped["past --limit"] += 1
        elif not (proposal := drafter.draft(record)).complete:
            skipped["incomplete draft"] += 1
        else:
            chosen.append((record, proposal))
    return Selection(chosen, skipped)


def text(record: Json, proposal: draft.Draft) -> str:
    """The text of the card file ingest writes for `proposal`: the header, the definition as
    `just card new` writes it without a `scenarios` module, formatted, and the marker line.
    `just card recall` and the `phase-drafts` check compare a marked file with it."""
    raw = card_header.header(record) + card_new.definition(
        record, proposal.expression, proposal.preamble, scenarios=False
    )
    with tempfile.TemporaryDirectory() as scratch:
        unformatted = Path(scratch) / "card.rs"
        unformatted.write_text(raw, encoding="utf-8")
        # A long name can take a line past rustfmt's width; formatting is best effort. The
        # file is outside the tree, so the repository's settings are named.
        card_check.command(
            [
                "rustfmt",
                "--edition",
                "2024",
                "--config-path",
                str(paths.REPO / "rustfmt.toml"),
                str(unformatted),
            ]
        )
        formatted = unformatted.read_text(encoding="utf-8")
    return marker.stamp(formatted)


def write(record: Json, proposal: draft.Draft, sources: card.Sources) -> Card:
    """Writes the card's file (`text`)."""
    groups = set_groups.SetGroups()
    path = groups.card_path(record, sources.cards)
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("x", encoding="utf-8") as file:
        file.write(text(record, proposal))
    return Card(engine_name(record), path, groups.group_of(record), proposal, record)


def engine_name(record: Json) -> str:
    """The name the engine knows the card by, which every step's commands print: the front
    face's for a double-faced or adventure card, both halves' for a split card."""
    return set_groups.file_name(record)


class Timer:
    """Adds the wall seconds of a `with` block to the report's note `seconds` under `key`."""

    def __init__(self, report: Report, key: str) -> None:
        self.report = report
        self.key = key
        self.start = 0.0

    def __enter__(self) -> None:
        self.start = time.monotonic()

    def __exit__(self, *_: object) -> None:
        seconds = self.report.notes.setdefault("seconds", {})
        assert isinstance(seconds, dict)
        seconds[self.key] = round(time.monotonic() - self.start, 1)


def head_commit() -> str:
    """The commit the run starts at, or an empty string outside a git checkout."""
    done = subprocess.run(
        ["git", "-C", str(paths.REPO), "rev-parse", "HEAD"],
        capture_output=True,
        text=True,
        check=False,
    )
    return done.stdout.strip() if done.returncode == 0 else ""


def report_path(crates: Sequence[str]) -> Path:
    return paths.cache_root() / "phase" / f"ingest-{'-'.join(crates)}.json"


def destination_of(
    report: str | None,
    crates: Sequence[str],
    manifest_path: Path | None = None,
) -> Path:
    """Where the report goes: the default path without `--report`, a file name in the cache's
    `phase/` directory when the value has no directory separator, else the path given.
    """
    if not report:
        if manifest_path is not None:
            return paths.cache_root() / "phase" / f"ingest-{manifest_path.stem}.json"
        return report_path(crates)
    if "/" not in report and "\\" not in report:
        return paths.cache_root() / "phase" / report
    return Path(report)


def check_writable(destination: Path) -> None:
    """Creates the report's directory and opens the report and its summary for writing, so a
    bad path fails in seconds and not after every step has run. A file that was not there
    before is removed again; one that was there is left as it was. Raises `OSError`."""
    destination.parent.mkdir(parents=True, exist_ok=True)
    for path in (destination, summary_path(destination)):
        existed = path.exists()
        with path.open("a", encoding="utf-8"):
            pass
        if not existed:
            path.unlink()


def ingest(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    expected = args.expect_start_commit
    if expected is not None and not args.measure:
        print("card ingest: --expect-start-commit requires --measure")
        return 1
    start_commit = head_commit()
    if expected is not None and (not start_commit or expected != start_commit):
        actual = start_commit or "(unavailable)"
        print(
            f"card ingest: expected start commit {expected or '(empty)'}, found {actual}"
        )
        return 1
    crates: list[str] = list(getattr(args, "crate", None) or [])
    manifest_arg = getattr(args, "manifest", None)
    if crates and manifest_arg is not None:
        print("card ingest: cannot combine --crate and --manifest")
        return 1
    if not crates and manifest_arg is None:
        print("card ingest: one of --crate or --manifest is required")
        return 1
    if manifest_arg is not None and getattr(args, "limit", None) is not None:
        print("card ingest: cannot combine --limit and --manifest")
        return 1
    manifest_path: Path | None = (
        Path(manifest_arg) if manifest_arg is not None else None
    )
    key = getattr(args, "checkpoint", None)
    requested: Path | None = None
    checkpoint_path: Path | None = None
    if key is not None:
        if manifest_path is None or args.dry_run:
            print(
                "card ingest: --checkpoint requires --manifest and cannot use --dry-run"
            )
            return 1
        try:
            checkpoint.validate_key(key)
        except ValueError as error:
            print(f"card ingest: {error}")
            return 1
        try:
            requested = destination_of(args.report, crates) if args.report else None
            checkpoint_path = checkpoint.destination(key, requested)
        except (ValueError, OSError) as error:
            print(f"card ingest: {error}")
            if args.report:
                print(
                    "Rerun without --report for a fresh report in $VELLUM_CACHE/phase, "
                    "or use a bare filename such as --report ingest-pilot.json. "
                    "The command prints the report and summary paths."
                )
            return 1
    manifest_names: list[str] | None = None
    manifest_digest: str = ""
    if manifest_path is not None:
        try:
            manifest_names = load_manifest(manifest_path)
            manifest_digest = manifest_sha256(manifest_path)
        except (ValueError, OSError) as error:
            print(f"card ingest: {error}")
            return 1
    destination = checkpoint_path or destination_of(args.report, crates, manifest_path)
    report: Report = Report(
        crates, phase_coverage.release_of(), args.measure, start_commit
    )

    def attempt(path: Path, resume: checkpoint.Checkpoint | None = None) -> int:
        try:
            check_writable(path)
        except OSError as error:
            print(f"card ingest: cannot write the report to {path}: {error}")
            return 1
        with ExitStack() as resources:
            try:
                with Timer(report, "total"):
                    run(
                        args,
                        crates,
                        report,
                        sources,
                        resources=resources,
                        manifest_names=manifest_names,
                        manifest_path=manifest_path,
                        manifest_digest=manifest_digest,
                        resume=resume,
                    )
                if resume is not None:
                    resume.validate()
            except InfrastructureError as error:
                report.fail_infrastructure(error)
                print(
                    f"card ingest: infrastructure failure in {error.step} "
                    f"({error.bucket}): {error.detail}"
                )
            result = finish(report, path, exclusive=resume is not None)
            if resume is not None and result == 0:
                resume.files.finish(resume.keep)
            return result

    try:
        if key is None:
            return attempt(destination)
        assert manifest_names is not None
        with checkpoint.session(key, manifest_names, sources, report) as resume:
            path = checkpoint.destination(key, destination)
            if requested is not None and path != requested.absolute():
                print(
                    f"card ingest: a report or summary already exists for {requested}. "
                    f"This attempt will write {path}."
                )
            return attempt(path, resume)
    except (ValueError, OSError, system.LockHeld) as error:
        print(f"card ingest: {error}")
        return 1


def _manifest_crates(names: Sequence[str], sources: card.Sources) -> list[str]:
    groups = set_groups.SetGroups()
    by_name = {str(r["name"]): r for r in phase_coverage.all_records(sources.store)}
    return sorted({groups.group_of(by_name[n]) for n in names if n in by_name})


def run(
    args: argparse.Namespace,
    crates: list[str],
    report: Report,
    sources: card.Sources,
    *,
    resources: ExitStack[None],
    manifest_names: list[str] | None = None,
    manifest_path: Path | None = None,
    manifest_digest: str = "",
    resume: checkpoint.Checkpoint | None = None,
) -> None:
    if manifest_names is not None:
        progress.say(
            f"ingest: selecting and drafting {len(manifest_names)} cards from manifest"
        )
    else:
        progress.say(
            f"ingest: selecting and drafting the cards of {len(crates)} crates"
        )
    with Timer(report, "select"):
        selection = (
            resume.drafts(manifest_names, sources)
            if resume is not None and manifest_names is not None
            else None
        )
        if selection is None:
            selection = select(
                crates,
                sources,
                draft.Drafter(sources),
                args.limit,
                manifest=manifest_names,
            )
    if manifest_names is not None and manifest_path is not None:
        report.crates = _manifest_crates(manifest_names, sources)
        report.selection = {
            "mode": "manifest",
            "manifest": str(manifest_path),
            "manifest_sha256": manifest_digest,
            "crates": list(report.crates),
            "requested": len(manifest_names),
            "selected": len(selection.chosen),
            "skipped": dict(selection.skipped),
            "selected_names": {
                str(record["name"]): engine_name(record)
                for record, _ in selection.chosen
            },
            "skipped_names": selection.skipped_names,
        }
        report.complete = False
    else:
        selection_meta: dict[str, object] = {
            "mode": "crate",
            "crates": list(crates),
            "selected": len(selection.chosen),
            "skipped": dict(selection.skipped),
        }
        if args.limit is not None:
            selection_meta["limit"] = args.limit
        report.selection = selection_meta
    report.note("selected", len(selection.chosen))
    report.note("skipped", dict(selection.skipped))
    if args.dry_run:
        for record, _ in selection.chosen:
            report.add(str(record["name"]))
        report.settle(report.failures, "drafted")
        return
    signatures: Path | None = None
    if not selection.chosen and resume is not None:
        resume.save_drafts(selection)
    if selection.chosen:
        progress.say("ingest: snapshotting the clean client corpus baseline")
        stats = baseline_cache.Diagnostics()
        with ExitStack() as setup:
            # Formatting uses scratch files and saves only to the checkpoint. Both
            # operations must finish before prepare publishes cards in the checkout.
            saving = None
            if resume is not None and "draft" not in resume.reused:
                pool = setup.enter_context(ThreadPoolExecutor(max_workers=1))
                saving = pool.submit(resume.save_drafts, selection)
            with Timer(report, "baseline"):
                baseline = ui.baseline(resources, stats)
            report.note("baseline", stats.packet())
            if saving is not None:
                saving.result()
        if isinstance(baseline, str):
            for record, _ in selection.chosen:
                report.add(engine_name(record))
            report.note("ui_setup", baseline)
            error = InfrastructureError("ui", "ui:setup", baseline)
            report.fail_infrastructure(error)
            raise error
        signatures = baseline
    written: list[Card] = []
    try:
        progress.say(f"ingest: writing {len(selection.chosen)} card files")
        with Timer(report, "write"):
            if resume is not None:
                resume.baseline = signatures
                written = resume.prepare(selection, [step.name for step in STEPS])
            else:
                for record, proposal in selection.chosen:
                    written.append(write(record, proposal, sources))
        passed = verify(written, report, args.measure, signatures, resume)
    except BaseException:
        # A file no step finished with is a draft nobody verified: it never stays.
        if resume is None:
            for found in written:
                found.remove()
        raise
    for found in written:
        if args.measure or found not in passed:
            if resume is None or found.path in resume.files.entries:
                found.remove()
        elif resume is not None:
            resume.keep.add(found.path)
    report.settle(
        (found.name for found in passed), "passed" if args.measure else "kept"
    )
    if report.complete is not None:
        report.complete = (
            not report.has_incomplete_checks() and "pending" not in report.counts()
        )


def finish(report: Report, destination: Path, *, exclusive: bool = False) -> int:
    try:
        if exclusive:
            report.write(destination, exclusive=True)
        else:
            report.write(destination)
    except OSError as error:
        if exclusive:
            raise
        # The figures of a finished run are never lost: they go to the default path.
        fallback = report_path(report.crates)
        print(f"card ingest: cannot write {destination}: {error}")
        report.write(fallback)
        print(f"card ingest: wrote the report to {fallback} instead of {destination}")
        destination = fallback
    for line in report.lines():
        print(line)
    seconds = report.notes.get("seconds")
    if isinstance(seconds, dict) and "total" in seconds:
        minutes, rest = divmod(int(seconds["total"]), 60)
        print(f"card ingest: took {minutes} min {rest} s")
    summary = summary_path(destination)
    print(
        f"card ingest: wrote {destination} and {summary if exclusive else summary.name}"
    )
    return 0 if report.completed else 1


def merge(args: argparse.Namespace) -> int:
    """`card ingest-merge`: combines shard reports and prints what `ingest` prints."""
    try:
        manifest_path = getattr(args, "manifest", None)
        expected = (
            load_manifest(Path(manifest_path)) if manifest_path is not None else None
        )
        merged = merge_reports(
            [load(Path(p)) for p in args.reports], expected_names=expected
        )
    except (OSError, ValueError, TypeError, KeyError, AttributeError) as error:
        print(f"card ingest-merge: {error}")
        return 1
    return finish(merged, destination_of(args.report, merged.crates))


def generate_manifests(
    sources: card.Sources,
    drafter: draft.Drafter | None = None,
    *,
    reports: Sequence[Report] = (),
    outcomes: Sequence[str] = (),
    crates: Sequence[str] = (),
    batch_size: int | None = None,
    limit: int | None = None,
) -> list[list[str]]:
    """Partitions currently eligible complete drafts (optionally filtered by report outcomes
    and crates) into deterministic sorted unique card-name manifests without verification.
    """
    if batch_size is not None and batch_size < 1:
        raise ValueError("--batch-size must be at least 1")
    if limit is not None and limit < 1:
        raise ValueError("--limit must be at least 1")
    if outcomes and not reports:
        raise ValueError("--outcome requires --report")
    allowed_names: set[str] | None = None
    if reports:
        outcome_set = set(outcomes)
        allowed_names = {
            name
            for report in reports
            for name in report.failures
            if not outcome_set or report.outcome(name) in outcome_set
        }
    groups = set_groups.SetGroups()
    escalations = cast(dict[str, Json], set_plan.read_object(sources.escalations))
    crate_set = set(crates)
    active_drafter = drafter or draft.Drafter(sources)
    eligible: list[str] = []
    for record in sorted(
        phase_coverage.all_records(sources.store), key=lambda r: str(r["name"])
    ):
        name = str(record["name"])
        if allowed_names is not None and name not in allowed_names:
            continue
        try:
            crate = groups.group_of(record)
        except LookupError:
            continue
        if crate_set and crate not in crate_set:
            continue
        if _skip_reason(record, groups, sources, escalations) is not None:
            continue
        if not active_drafter.draft(record).complete:
            continue
        eligible.append(name)
    if limit is not None:
        eligible = eligible[:limit]
    if not eligible:
        return []
    if batch_size is None:
        return [eligible]
    return [eligible[i : i + batch_size] for i in range(0, len(eligible), batch_size)]


def write_manifests(batches: Sequence[Sequence[str]], out: Path) -> list[Path]:
    """Writes manifest batches to a single JSON file or a directory of `manifest-NNN.json`."""
    if not batches:
        raise ValueError("no eligible cards matched for manifest generation")
    if len(batches) == 1 and out.suffix == ".json":
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(list(batches[0]), indent=1) + "\n", encoding="utf-8")
        return [out]
    out.mkdir(parents=True, exist_ok=True)
    width = max(3, len(str(len(batches))))
    written: list[Path] = []
    for index, batch in enumerate(batches, 1):
        path = out / f"manifest-{index:0{width}d}.json"
        path.write_text(json.dumps(list(batch), indent=1) + "\n", encoding="utf-8")
        written.append(path)
    return written


def manifest(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    """`card ingest-manifest`: writes partitioned manifests without verification."""
    try:
        loaded_reports = [load(Path(p)) for p in args.report]
        batches = generate_manifests(
            sources,
            reports=loaded_reports,
            outcomes=args.outcome,
            crates=args.crate,
            batch_size=args.batch_size,
            limit=args.limit,
        )
        written = write_manifests(batches, Path(args.out))
    except (ValueError, OSError, json.JSONDecodeError) as error:
        print(f"card ingest-manifest: {error}")
        return 1
    total = sum(len(batch) for batch in batches)
    print(
        f"card ingest-manifest: wrote {len(written)} manifest(s) covering {total} card(s)"
    )
    return 0
