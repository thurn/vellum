"""`just set check`: tests a batch of hand-written card files with one command per step.

`just card check` takes one card and starts the oracles for each. This runs every card through
the steps of `just card ingest` that say whether a card is right, each step once for the whole
batch:

1. `build`: the card files compile. A file that does not is hidden (`.rs.hidden`) for the rest
   of the run and always put back, so the other cards are still tested.
2. `render`: the rules text matches the Oracle text, or differs only as the `card-text` check
   allows (card_text.py). A card that neither oracle confirms needs its exact text.
   `--mark` also removes the allowlist entries that these cards no longer need.
3. `play`: `vellum_scenario check`, as the `card-scenarios` family runs it, which also fails a
   card whose emblem creates something the emblem does not list, or whose scenarios name a card
   they may not.
4. `oracles`: no scenario fails in XMage or Forge.
5. `ui`: the moments play from both seats, and the recordings pass the interface rules in one
   desktop and one phone window. A fault in how a recording looks (`set_drafts.LOOKS`) is a debt,
   `ui`, for a card that may land provisionally. Any other fault is a failure.

With no names it takes the card files this change adds or edits. `--fast` stops after `play`.
A card that already fails does not go on to `oracles` and `ui`: it has to be run again anyway,
and those two steps cost far more than the three before them. That is a card that fails `build`,
`render` or `play`, one edited without recording that someone read it, and one that had passed
before and is now unproven. The edited one is still built, because a file that does not compile
would stop the other cards, but it is not rendered or played. The other cards of the batch go on.
Only cards that pass the oracle step and its text check go on to `ui`. A full run builds the
command line client that `ui` plays in the same Cargo command as `vellum_scenario`, so no second
command prepares it. `--fast` builds `vellum_scenario` alone. A batch of only unread edits runs
no step.

What a run finds is a failure or a debt. A failure means the card is wrong. A debt means that
something is not settled yet (`provisional.DEBTS`), and `--mark` writes the debts on the
card's `// Provisional` line, with which the card may land. `--mark` marks a card file that is
new in this change or that is provisional already. For any other card an unproven part is a
failure, because the card had passed the whole check before. A card that `just card ingest`
wrote and nobody has read keeps the word `unread` until `just set read` removes it, and fails
if someone edited it without recording that they read it.

`--moments` measures the interface corpus first, which takes minutes, and then lists the
recordings that show something no recording in the corpus shows, one for each name less its
number (`kinds`), because a card's generated recordings are mostly variations of a few. The
report file names them all. Without it the interface rules are the same, but the run cannot
say which moments are new.

`--mark`, the run before landing, also checks the files this change adds or edits, as
`source:citations` (Rust) and `source:file-length` (Rust and Python) do, naming the long files
before the build too. A problem there fails the command, but no card's verdict or debts depend
on it.
"""

from __future__ import annotations

import argparse
import json
import re
import shlex
import signal
import subprocess
import sys
import time
import zlib
from collections.abc import Callable, Iterable, Iterator
from contextlib import ExitStack, contextmanager
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

from . import (
    card,
    card_check,
    card_files,
    card_store,
    card_text,
    count_relative,
    draft,
    draft_scope,
    paths,
    progress,
    provisional,
    render_diff,
    rulings,
    set_drafts,
    set_groups,
    set_sources,
)
from .card_ingest import driver
from .card_ingest.report import InfrastructureError, Report
from .card_ingest.steps import build, generated, oracles, render, ui

Json = card_store.Json
# How many lines of a failure are printed. The report file holds all of them.
SHOWN = 8
# The signatures of a corpus with no recording, as `client corpus --snapshot` writes them:
# compressed with no header. Every recording is then new, and the interface rules run the same.
NO_SIGNATURES: bytes = b"\0"
STEPS = ("build", "render", "play", "oracles", "ui")
KEPT_DEBTS: set[str] = {provisional.UNREAD, provisional.UI, provisional.SAMPLED}


@dataclass(eq=False)
class HandCard(driver.Card):
    """A card file someone wrote. The steps call `remove` for a file nothing later can run, and
    this one hides it instead."""

    @property
    def hidden(self) -> Path:
        return self.path.with_name(self.path.name + build.HIDDEN)

    def remove(self) -> None:
        if self.path.is_file():
            self.path.rename(self.hidden)


@dataclass
class Verdicts:
    """What the steps found, by card name: `report` holds the failures."""

    report: Report
    debts: dict[str, set[str]] = field(default_factory=dict)
    # What each unproven part is, and what neither oracle could play.
    unproven: dict[str, list[str]] = field(default_factory=dict)
    gaps: dict[str, list[str]] = field(default_factory=dict)
    # The interface faults that a card may land with.
    looks: dict[str, list[str]] = field(default_factory=dict)
    # How the text of each card that passed differs from its Oracle text.
    worded: dict[str, list[str]] = field(default_factory=dict)
    # Every rendered card's comparison with its Oracle text, by its name in the card store.
    compared: dict[str, render_diff.Diff] = field(default_factory=dict)
    # The recordings that show something new to the corpus.
    moments: list[str] = field(default_factory=list)
    # The cards that failed before `oracles` and `ui`, so those steps did not run them.
    skipped: list[str] = field(default_factory=list)
    skipped_ui: list[str] = field(default_factory=list)
    # The cards that built but were not rendered or played, being edited drafts.
    unplayed: list[str] = field(default_factory=list)
    # The batch, when every card failed on its file alone and no step ran.
    unbuilt: list[str] = field(default_factory=list)
    # What was measured, which `just sprint record` reads: the cards whose scenarios ran and
    # passed, whether an oracle confirmed each card it did not fail, and how many rulings of
    # each card nothing records.
    played: list[str] = field(default_factory=list)
    confirmed: dict[str, bool] = field(default_factory=dict)
    unrecorded: dict[str, int] = field(default_factory=dict)

    def owe(self, name: str, debt: str) -> None:
        self.debts.setdefault(name, set()).add(debt)


def restore_file(hidden: Path) -> None:
    path = hidden.with_name(hidden.name.removesuffix(build.HIDDEN))
    if path.exists():
        raise ValueError(f"both {path} and {hidden.name} exist: keep the right one")
    hidden.rename(path)


def restore(root: Path) -> None:
    """Put back any card files left hidden by an earlier invocation."""
    for hidden in root.glob(f"*/*/*.rs{build.HIDDEN}"):
        restore_file(hidden)


@contextmanager
def hiding(cards: Iterable[HandCard]) -> Iterator[None]:
    """Restore any of this batch's hidden files on exit, including on a stop signal."""

    def stop(*_: object) -> None:
        sys.exit(143)

    before = signal.signal(signal.SIGTERM, stop)
    try:
        yield
    finally:
        signal.signal(signal.SIGTERM, before)
        for one in cards:
            hidden = one.hidden
            if hidden.exists():
                restore_file(hidden)


def git(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", "-C", str(paths.REPO), *args],
        capture_output=True,
        text=True,
        check=False,
    )


def changed(base: str) -> list[str]:
    """The card files that differ from the commit `base`, committed or not."""
    found: list[str] = []
    for command in (
        ("diff", "--name-only", "--diff-filter=d", base, "--", "engine/cards"),
        ("ls-files", "--others", "--exclude-standard", "--", "engine/cards"),
    ):
        done = git(*command)
        if done.returncode:
            raise ValueError(done.stderr.strip())
        found += done.stdout.splitlines()
    return sorted(set(found))


def at_base(paths_to_read: Iterable[Path], base: str) -> dict[Path, tuple[str, ...]]:
    """The provisional words of each card present at the base revision."""
    specs = {
        f"{base}:{path.relative_to(paths.REPO).as_posix()}": path
        for path in paths_to_read
    }
    try:
        before = draft_scope.blobs(paths.REPO, specs, allow_missing=True)
    except draft_scope.GitFailed as error:
        raise ValueError(str(error)) from error
    return {
        specs[spec]: provisional.words(text.replace("\r\n", "\n").replace("\r", "\n"))
        for spec, text in before.items()
    }


def named(names: Iterable[str], sources: card.Sources) -> list[HandCard]:
    """Each named card with its file."""
    with card_store.Store(sources.store) as store:
        return card_paths(card.find_many(dict.fromkeys(names), store), sources.cards)


def edited(base: str, sources: card.Sources) -> list[HandCard]:
    """Each changed card with its file, using the record already found by its path."""
    with card_store.Store(sources.store) as store:
        return card_paths(
            (
                record
                for _, record in card_files.records_in(changed(base), paths.REPO, store)
            ),
            sources.cards,
        )


def card_paths(records: Iterable[Json | str], root: Path) -> list[HandCard]:
    groups = set_groups.SetGroups()
    found: dict[Path, HandCard] = {}
    for record in records:
        if isinstance(record, str):
            raise ValueError(record)
        path = groups.card_path(record, root)
        if not path.is_file():
            raise ValueError(f"{record['name']} has no card file")
        found[path] = HandCard(
            driver.engine_name(record),
            path,
            groups.group_of(record),
            draft.Draft(""),
            record,
        )
    return [found[path] for path in sorted(found)]


def checked(cards: list[driver.Card]) -> tuple[dict[str, Json], str]:
    """The complete verdict lines, including those written before a crash."""
    names = [arg for c in cards for arg in ("--card", c.name)]
    done = card_check.command([*build.COMMAND_RUN, "check", *names])
    complete = done.stdout.rpartition("\n")[0]
    return generated.lines(complete), done.stdout + done.stderr


def play(cards: list[driver.Card], found: Verdicts) -> None:
    """The third step."""
    completed: dict[str, Json] = {}
    # A run that crashes is followed by runs of halves of the cards it left without a verdict,
    # not of halves of the cards it was given: the whole unfinished set would only crash again.
    # Every run takes fewer cards than the one that led to it, so none is repeated.
    pending = [cards] if cards else []
    while pending:
        group = pending.pop()
        lines, output = checked(group)
        completed.update((c.name, lines[c.name]) for c in group if c.name in lines)
        left = [c for c in group if c.name not in completed]
        if not left:
            continue
        if len(group) == 1:
            found.report.reject(
                group[0], "play", generated.crash(output), "play:crashed"
            )
        elif len(left) == 1:
            # Only a run of its own can blame the card for the crash.
            pending.append(left)
        else:
            half = len(left) // 2
            pending += [left[half:], left[:half]]
    for one in cards:
        if line := completed.get(one.name):
            if failures := cast(list[str], line["failures"]):
                found.report.reject(one, "play", "\n".join(failures), "play:failed")
            else:
                found.played.append(one.name)
            if unproven := cast(list[str], line["unproven"]):
                found.unproven[one.name] = unproven
                found.owe(one.name, provisional.PROOF)


class Oracles(oracles.Oracles):
    """The oracle step, except that a scenario neither oracle can play is a debt."""

    scenario_built = True

    def __init__(self, found: Verdicts) -> None:
        self.found = found

    def judged(
        self, cards: list[driver.Card], full: Json, report: Report
    ) -> list[driver.Card]:
        passed: list[driver.Card] = []
        for one, by_engine in oracles.scenarios_of(cards, full) if cards else []:
            wrong = False
            for bucket, detail in oracles.problems(one.name, by_engine):
                if set_drafts.debt(bucket) is None:
                    report.reject(one, "oracle", detail, bucket)
                    wrong = True
                else:
                    names = ", ".join(detail.splitlines())
                    self.found.gaps.setdefault(one.name, []).append(
                        f"{bucket.removeprefix('oracle:')}: {names}"
                    )
            confirmed = any(
                s["status"] == "pass" for x in by_engine.values() for s in x
            )
            if not confirmed and not wrong:
                self.found.owe(one.name, provisional.NO_ORACLE)
            elif self.found.gaps.get(one.name):
                self.found.owe(one.name, provisional.ORACLE_GAP)
            if not wrong:
                self.found.confirmed[one.name] = confirmed
                passed.append(one)
        return passed


def unconfirmed_texts(
    cards: list[driver.Card], differing: dict[str, render_diff.Diff], found: Verdicts
) -> None:
    """Fails a card worded unlike its Oracle text of which neither oracle confirmed anything: the
    `card-text` check will hold it to its exact text (`card_text.needs_exact_text`)."""
    for one in cards:
        diff = differing.get(one.name)
        name = str(one.record["name"])
        if (
            diff
            and provisional.NO_ORACLE in found.debts.get(one.name, set())
            and card_text.accepted(name, diff, True) is None
        ):
            detail = [
                "neither oracle confirmed the card, so its entry must pin the exact text",
                *diff.lines,
                card_text.suggested(name, {"diff": diff.lines}),
            ]
            found.report.reject(one, "render", "\n".join(detail), "render:unconfirmed")
            found.worded.pop(one.name)


def look(
    cards: list[driver.Card], found: Verdicts, moments: bool, resources: ExitStack[None]
) -> None:
    """The fifth step."""
    if moments:
        against = ui.baseline(resources)
        if isinstance(against, str):
            raise InfrastructureError("ui", "ui:setup", against)
    else:
        against = paths.cache_root() / "set-check" / "no-signatures.bin"
        against.parent.mkdir(parents=True, exist_ok=True)
        packer = zlib.compressobj(wbits=-15)
        against.write_bytes(packer.compress(NO_SIGNATURES) + packer.flush())
    step = ui.Ui(against, cli_built=True)
    step.run(cards, found.report, True)
    if moments and step.found is not None:
        found.moments = sorted(step.found.sweep.missing)
    # A card with nothing to show, such as one whose every ability is a keyword, is not wrong.
    for failures in found.report.failures.values():
        failures[:] = [f for f in failures if f["bucket"] != "script:no-moments"]


def check_outside(
    cards: list[driver.Card],
    found: Verdicts,
    differing: dict[str, render_diff.Diff],
    moments: bool,
    begin: Callable[[str, int | None], driver.Timer],
) -> None:
    """The steps that judge a card from outside the scenario binary: `oracles` and `ui`."""
    with begin("oracles", len(cards)):
        Oracles(found).run(cards, found.report, True)
    unconfirmed_texts(cards, differing, found)
    found.skipped_ui = [c.name for c in cards if found.report.failures[c.name]]
    ready = [c for c in cards if not found.report.failures[c.name]]
    if ready:
        with begin("ui", len(ready)), ExitStack() as resources:
            look(ready, found, moments, resources)


def unrecorded(cards: Iterable[driver.Card], ledger_path: Path) -> dict[str, int]:
    """How many of each card's Scryfall rulings neither the ledger nor the groups record."""
    records = {c.name: c.record for c in cards}
    ledger = rulings.load(ledger_path) if ledger_path.is_file() else {}
    held = rulings.load_groups(rulings.GROUPS)
    try:
        bulk = card.ruling_bulk()
    except ValueError as error:
        print(f"set check: skipping rulings check: {error}", file=sys.stderr)
        return {}
    ids = {str(r["oracle_id"]) for r in records.values()}
    found = rulings.from_bulk(bulk, ids)
    out: dict[str, int] = {}
    for name, record in records.items():
        entries = rulings.indexed(ledger.get(str(record["name"]), []))
        done = {
            key
            for key, entry in entries.items()
            if any(entry.get(word) for word in rulings.DISPOSITIONS)
        }
        names = rulings.card_names_of(record)
        out[name] = sum(
            rulings.key(r) not in done and rulings.group_key(r, names) not in held
            for r in found[str(record["oracle_id"])]
        )
    return out


@dataclass
class CardFile:
    """A card file as a run finds it, before any step."""

    text: str
    part: provisional.Parts
    # The provisional words it had at the base revision, or `None` for a card new since then.
    previous: tuple[str, ...] | None

    @property
    def may_owe(self) -> bool:
        return self.previous is None or bool(self.part.words or self.previous)


def card_files_of(
    cards: list[HandCard], base: str, *, marking: bool
) -> dict[HandCard, CardFile]:
    texts = {one: one.path.read_text(encoding="utf-8") for one in cards}
    parts = {one: provisional.split(text) for one, text in texts.items()}
    # A card that has provisional words may owe debts whatever it had before, so its base
    # version is read only when marking needs it.
    before = at_base(
        (
            one.path
            for one, part in parts.items()
            if not part.words or (marking and KEPT_DEBTS.isdisjoint(part.words))
        ),
        base,
    )
    return {
        one: CardFile(texts[one], parts[one], before.get(one.path)) for one in cards
    }


def verify(
    cards: list[HandCard],
    report: Report,
    ledger: Path,
    files: dict[HandCard, CardFile],
    *,
    fast: bool = False,
    moments: bool = False,
) -> Verdicts:
    """Runs the steps. `InfrastructureError` when one could not run at all."""
    found = Verdicts(report)
    for one in cards:
        report.add(one.name)
        part = files[one].part
        if part.digits is not None and part.digits != provisional.hashed(part.rest):
            report.reject(
                one,
                "marker",
                "the file was edited: compare it with its Oracle text and rulings, then run "
                f"`just set read {shlex.quote(one.name)}`",
                "marker:edited draft",
            )
    if all(report.failures[c.name] for c in cards):
        found.unbuilt = [c.name for c in cards]
        return found
    alive: list[driver.Card] = list(cards)

    def begin(name: str, count: int | None = None) -> driver.Timer:
        count = len(alive) if count is None else count
        progress.say(f"set check {name}: {count} cards")
        print(f"set check: {name}, {count} cards", file=sys.stderr, flush=True)
        return driver.Timer(report, name)

    # A full run almost always reaches `ui`, so one Cargo command builds what both need.
    building = build.SCENARIO_STEP if fast else build.STEP
    with begin("build"):
        alive = building.run(alive, report, True)
    # Only the marker has rejected a card that built, and it must be read and run again.
    eligible = [c for c in alive if not report.failures[c.name]]
    found.unplayed = [c.name for c in alive if report.failures[c.name]]
    texts = render.Render(pins=True, scenario=build.COMMAND_RUN)
    if eligible:
        with begin("render", len(eligible)):
            # The build just produced the test-profile binary. A separate cargo run
            # would build the dev profile and replace that binary before play.
            texts.run(eligible, report, True)
            found.worded = {name: diff.lines for name, diff in texts.differing.items()}
            found.compared = texts.compared
        with begin("play", len(eligible)):
            play(eligible, found)
    for one, file in files.items():
        if not file.may_owe and (unproven := found.unproven.get(one.name)):
            report.reject(one, "play", "\n".join(unproven), "play:unproven")
    if fast:
        return found
    sound = [c for c in alive if not report.failures[c.name]]
    found.skipped = [c.name for c in alive if report.failures[c.name]]
    if sound:
        check_outside(sound, found, texts.differing, moments, begin)
    found.unrecorded = unrecorded(alive, ledger)
    for name, count in found.unrecorded.items():
        if count:
            found.owe(name, provisional.RULINGS)
    return found


def reject_changed(files: dict[HandCard, CardFile], found: Verdicts) -> None:
    """Fail each card whose file no longer holds the text that this run began with. The results
    are about the old text, so they may neither mark the new one nor remove its entry in the
    `card-text` allowlist."""
    for one, file in files.items():
        try:
            if one.path.read_text(encoding="utf-8") == file.text:
                continue
            event = "changed"
        except FileNotFoundError:
            event = "removed"
        found.report.reject(
            one,
            "marker",
            f"the file was {event} while this check ran, so its results are about the old text: "
            "check the card again",
            f"marker:{event} during the check",
        )
        found.compared.pop(str(one.record["name"]), None)


def settle(
    files: dict[HandCard, CardFile], found: Verdicts, *, marking: bool
) -> tuple[set[str], dict[HandCard, tuple[str, bool]]]:
    """Decide which cards can owe debts and prepare the new text of the cards to mark."""
    allowed: set[str] = set()
    stamps: dict[HandCard, tuple[str, bool]] = {}
    for one, file in files.items():
        may_owe = file.may_owe
        if may_owe:
            allowed.add(one.name)
        # The only debts that a step reports itself are the faults of the interface step.
        looks = found.report.debts.pop(one.name, [])
        if looks and may_owe:
            found.looks[one.name] = [f"{f['bucket']}: {f['detail']}" for f in looks]
            found.owe(one.name, provisional.UI)
        else:
            found.report.failures[one.name] += looks
        if marking and may_owe and not found.report.failures[one.name]:
            kept = KEPT_DEBTS.intersection(file.part.words)
            if not kept and not file.previous:
                # Only `just set seen` settles the UI debt of a new card.
                kept = {provisional.UI}
            stamped = provisional.stamp(
                file.text, found.debts.get(one.name, set()) | kept
            )
            stamps[one] = stamped, stamped != file.text
    return allowed, stamps


def lines(
    cards: Iterable[HandCard], found: Verdicts, verbose: int = SHOWN
) -> list[str]:
    """What the command prints: a line for each card, then what is wrong with it."""
    out: list[str] = []
    for one in cards:
        failures = found.report.failures[one.name]
        debts = found.debts.get(one.name, set())
        owes = [w for w in provisional.ORDER if w in debts]
        out.append(
            f"{'FAIL' if failures else 'pass'}  {one.name}"
            + (f"  (owes {', '.join(owes)})" if owes else "")
        )
        for failure in failures:
            detail = str(failure["detail"]).splitlines()
            out.append(f"      {failure['bucket']}")
            out += [f"        {line[:300]}" for line in detail[:verbose]]
            if len(detail) > verbose:
                out.append(f"        ... {len(detail) - verbose} more lines")
    if same := [
        f"  {line[:300]}" for c in cards for line in found.worded.get(c.name, [])
    ]:
        out += [
            "",
            "Worded unlike the Oracle text. Check who does what to whom:",
            *same,
        ]
    if looks := [
        f"  {line[:300]}"
        for c in cards
        for fault in found.looks.get(c.name, [])
        for line in fault.splitlines()[:verbose]
    ]:
        out += [
            "",
            "Interface faults that a card may land with, owing `ui`. The UI sweep settles them:",
            *looks,
        ]
    if found.unplayed:
        out += [
            "",
            f"Not rendered or played, being edited drafts: {', '.join(found.unplayed)}.",
        ]
    if found.skipped:
        out += [
            "",
            f"Not run through `oracles` or `ui`, having failed first: {', '.join(found.skipped)}.",
            "The full check, which they still need, may find more.",
        ]
    if found.skipped_ui:
        out += [
            "",
            f"Skipped UI after oracle or text failure: {', '.join(found.skipped_ui)}.",
            "These cards still need the full check.",
        ]
    if found.unbuilt:
        out += [
            "",
            f"Not built or tested, having failed first: {', '.join(found.unbuilt)}.",
            "The full check, which they still need, may find more.",
        ]
    if cold := [
        c.name for c in cards if provisional.NO_ORACLE in found.debts.get(c.name, set())
    ]:
        out += [
            "",
            f"Neither oracle confirmed anything about: {', '.join(cold)}.",
            "Have a fresh subagent read each one's Oracle text, rulings and definition, and say "
            "what the card would do.",
            "Fix what differs from what you meant, and write one scenario from its reading.",
        ]
    if found.moments:
        shown = kinds(found.moments)
        out += [
            "",
            f"{len(found.moments)} recordings show something new, of {len(shown)} kinds:",
        ]
        for first, count in shown:
            out.append(f"  {first}" + (f"  (and {count - 1} like it)" * (count > 1)))
    return out


def kinds(moments: Iterable[str]) -> list[tuple[str, int]]:
    """The first recording of each kind and how many there are: `bear/generated-3-cast` and
    `bear/generated-12-cast` are one kind."""
    found: dict[str, list[str]] = {}
    for moment in moments:
        found.setdefault(re.sub(r"/generated-\d+-", "/", moment), []).append(moment)
    return [(same[0], len(same)) for same in found.values()]


def packet(found: Verdicts) -> Json:
    return {
        **found.report.packet(),
        "debts": {name: sorted(owed) for name, owed in found.debts.items()},
        "unproven": found.unproven,
        "gaps": found.gaps,
        "looks": found.looks,
        "moments": found.moments,
        "played": found.played,
        "confirmed": found.confirmed,
        "unrecorded": found.unrecorded,
    }


def unneeded_entries(cards: Iterable[HandCard], found: Verdicts) -> dict[str, str]:
    """The allowlist entries that these cards no longer need (`card_text.unneeded`), judged by
    what their files say now."""
    exact = {
        str(one.record["name"])
        for one in cards
        if str(one.record["name"]) in found.compared
        and card_text.needs_exact_text(one.path)
    }
    allowlist = card_text.load(card_text.ALLOWLIST)
    return card_text.unneeded(found.compared, allowlist, exact)


def retry_command(
    failed: Iterable[HandCard],
    found: Verdicts,
    *,
    fast: bool,
    mark: bool,
    moments: bool,
) -> str:
    """The commands to re-run only the failed cards. `--fast` takes those it can show a failure
    of, and the full run that follows names every failed card and no card that passed.
    """
    failed = list(failed)
    early = {"build", "render", "play", "marker"}
    quick = [
        c
        for c in failed
        if fast
        or any(
            f["outcome"] in early and f["bucket"] != "render:unconfirmed"
            for f in found.report.failures.get(c.name, ())
        )
    ]

    def command(flags: list[str], cards: list[HandCard]) -> str:
        return f"just set check {' '.join([*flags, shlex.join(c.name for c in cards)])}"

    full = [flag for flag, on in (("--mark", mark), ("--moments", moments)) if on]
    if not quick:
        return command(full, failed)
    out = command(["--fast"], quick)
    if not fast:
        out += f"\nThen, once that passes: {command(full, failed)}"
    return out


def run(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    if args.fast and (args.mark or args.moments):
        print("set check: --fast skips what --mark and --moments need", file=sys.stderr)
        return 2
    base = count_relative.started_from()
    if base is None:
        print("set check: git cannot tell where this change starts", file=sys.stderr)
        return 2
    start = time.monotonic()
    report = Report([])
    destination = paths.cache_root() / "set-check" / f"{paths.REPO.name}.json"
    try:
        restore(sources.cards)
        cards = named(args.names, sources) if args.names else edited(base, sources)
        if not cards:
            print("set check: this change touches no card file")
            problems = set_sources.problems(base) if args.mark else []
            if problems:
                print("\n".join(problems))
            return 1 if problems else 0
        files = card_files_of(cards, base, marking=args.mark)
        if args.mark and (long := set_sources.long_files(base)):
            print("\n".join(long), flush=True)
        with hiding(cards):
            found = verify(
                cards,
                report,
                sources.ledger,
                files,
                fast=args.fast,
                moments=args.moments,
            )
        # Keep anything slow, printing included, out of the lines from here to the last write: an
        # edit made between them would be overwritten.
        reject_changed(files, found)
        allowed, stamps = settle(files, found, marking=args.mark)
        if args.mark:
            for one, (stamped, changed_text) in stamps.items():
                if changed_text:
                    one.path.write_text(stamped, encoding="utf-8")
        # After marking, which can make a card need its exact text.
        stale = unneeded_entries(cards, found)
        if args.mark and stale:
            card_text.remove_entries(stale)
    except InfrastructureError as error:
        print(
            f"set check: could not run, no card is to blame: {error}", file=sys.stderr
        )
        return 2
    except ValueError as error:
        print(f"set check: {error}", file=sys.stderr)
        return 2
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_text(json.dumps(packet(found), indent=1) + "\n", encoding="utf-8")
    print("\n".join(lines(cards, found)))
    failed = [c for c in cards if found.report.failures[c.name]]
    if args.mark:
        for one, (stamped, _) in stamps.items():
            words = provisional.words(stamped)
            print(f"marked {one.name}: {', '.join(words) or 'nothing owed'}")
    elif any(c.name in allowed and c.name in found.debts for c in cards):
        print("\n`--mark` writes what a card owes in its file, so that it may land.")
    if stale:
        if args.mark:
            print("\n".join(f"removed the entry of {name}" for name in stale))
        else:
            print("\n".join(["", *stale.values(), "`--mark` removes such entries."]))
    # After marking, which adds a line to a card file.
    problems = set_sources.problems(base) if args.mark else []
    if problems:
        print("\n".join(problems))
    seconds = cast(dict[str, float], report.notes.get("seconds", {}))
    spent = ", ".join(
        f"{name} {seconds[name]:.0f}" for name in STEPS if name in seconds
    )
    print(
        f"\n{len(cards) - len(failed)} of {len(cards)} cards pass, in "
        f"{time.monotonic() - start:.0f} s{f' ({spent})' if spent else ''}. "
        f"Everything found: {destination}"
    )
    if failed:
        print(
            "After fixing them: "
            + retry_command(
                failed,
                found,
                fast=args.fast,
                mark=args.mark,
                moments=args.moments,
            )
        )
    return 1 if failed or problems else 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "check", help="test this change's card files in one batch, oracles and UI too"
    )
    p.add_argument("names", nargs="*", help="cards to test instead")
    p.add_argument(
        "--fast", action="store_true", help="stop before the oracles and the UI"
    )
    p.add_argument(
        "--mark", action="store_true", help="write what each passing card still owes"
    )
    p.add_argument(
        "--moments",
        action="store_true",
        help="list the recordings that show something new (takes minutes more)",
    )
    p.set_defaults(func=run)
