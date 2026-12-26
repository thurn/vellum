"""`just card recall`: finds and corrects the card files `just card ingest` wrote after the
translator or the Phase pin changed.

A marked card file (one with `unread` on its provisional line, `card_ingest/marker.py`) is a
draft nobody has read. When a reader of the translator turns out to be wrong, the cards it drafted must be
drafted again. The translator is deterministic, so recall does this for every marked file:

1. It drafts the card again with the current translator and pin, on every core it was granted.
2. When the new draft's file text (`driver.text`) equals the file's from the provisional line
   on, it does nothing (`unchanged`). The line itself may differ, because a debt on it may be
   settled before anyone reads the card.
3. Otherwise, when the file's digits no longer match its text, someone changed it by hand and
   kept the word. It lists the file as `edited` and never rewrites it.
4. Otherwise, when the card has no complete draft now, it withdraws the file: it deletes it.
5. Otherwise it rewrites the file with the new draft and a fresh line.

It first makes the drafts that need no rendered card, which builds nothing. Only when a draft
borrows an ability from a hand-written card, or a file is to be rewritten, does it have Ignite
build the `engine-scenario` product (`build_scenario`), and it renders cards with that product's
`vellum_scenario`. It never runs a cargo build of its own to draft.

Then it runs `driver.verify` (every step of the landing rule) over the rewritten files,
withdraws each one that a step rejects, and writes on the line of each other what it owes. It is the one command that may delete a card file, and
only a draft that nobody has edited.

The report goes to `$VELLUM_CACHE/phase/recall.json`. The command prints how many files were
unchanged, rewritten, withdrawn and edited, and exits 2 when any file was edited. It changes
nothing and exits 1 when the pinned Phase data or the rendered cards the drafter borrows from
are unavailable, since a draft made without them would differ for that reason alone.

`problems` is behind three checks of `ignite/checks/rules.toml`: every marked file must be what
the current translator drafts. In a landing they draft only the files whose inputs the landing
changes (`draft_scope.affected`). `phase-drafts` makes the drafts that need no rendered card, so
it builds nothing, and leaves the few that borrow an ability to `borrowed-drafts`, which has the
binary that renders cards. The `phase-drafts-daily` family drafts every file.
"""

from __future__ import annotations

import argparse
import os
import subprocess
from collections.abc import Callable
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass, field
from enum import Enum
from functools import partial
from itertools import batched
from pathlib import Path

from . import (
    card,
    card_files,
    card_store,
    draft,
    draft_borrow,
    draft_scope,
    paths,
    phase_coverage,
    render_diff,
    set_groups,
    system,
)
from .card_ingest import driver, marker
from .card_ingest.report import Report
from .draft_wording import same_but_for_wordings

Json = card_store.Json
Verify = Callable[[list[driver.Card], Report, bool], list[driver.Card]]
# How many files one drafting process takes at a time.
CHUNK = 100
# `ignite test` builds the products of the checks it runs, and skips a build the tree already
# holds. This check is the cheapest one that needs `engine-scenario`, and `--rerun` keeps a cached
# pass from skipping the build.
SCENARIO_BUILD: tuple[str, ...] = ("ignite", "test", "--rerun", "card-text:allowlist")

RECALL = "run `just card recall`"
EDITED = "this file was changed by hand: read it and run `just set read`"


class Unavailable(Exception):
    """An input of the drafter is missing, so no draft made now can be trusted."""


class Borrows(Exception):
    """The draft has a clause to borrow, and its drafter lends none."""


class Part(Enum):
    """Which of the picked drafts `problems` makes."""

    ALL = "all"
    # Those with no clause to borrow, which need no rendered card.
    TRANSLATED = "translated"
    # Those with one.
    BORROWED = "borrowed"


class Translator(draft.Drafter):
    """A drafter that renders no card: it raises `Borrows` for a draft with a clause that
    Phase does not translate."""

    @property
    def fallback(self) -> tuple[draft_borrow.Candidate, ...]:  # type: ignore[override]
        raise Borrows


def drafter(
    sources: card.Sources,
    audit: bool = True,
    binary: Path | None = None,
    lends: bool = True,
) -> draft.Drafter:
    """A drafter that raises `Unavailable` instead of drafting without the pinned Phase data
    or without the rendered cards it borrows abilities from. Without `audit`, which only the
    `agree` step reads, it renders cards only when a draft has a clause to borrow. It renders
    them with `binary`, a built `vellum_scenario`, or builds one when given none. When it does
    not lend, it raises `Borrows` for such a draft instead."""

    def render(names: list[str]) -> render_diff.Rendered | str:
        if binary is not None and not binary.is_file():
            raise Unavailable(f"the cards could not be rendered: no {binary}")
        result = render_diff.rendered(names, binary)
        if isinstance(result, str):
            raise Unavailable(f"the cards could not be rendered: {result}")
        return result

    found = (draft.Drafter if lends else Translator)(sources, render, audit)
    if isinstance(found.phase, str):
        raise Unavailable(found.phase)
    return found


@dataclass
class Redraft:
    name: str
    path: Path
    record: Json | None
    # The current draft, or None when the card has none that is complete.
    proposal: draft.Draft | None
    # The file text of `proposal`.
    text: str | None

    @property
    def unchanged(self) -> bool:
        """Whether the file says what the draft does after its provisional line."""
        text = self.text
        if text is None:
            return False
        now = marker.split(self.path.read_text(encoding="utf-8"))[2]
        return same_but_for_wordings(now, marker.split(text)[2])

    def reason(self) -> str:
        """Why the card has no complete draft now."""
        if self.record is None:
            return "the card store has no such card"
        if self.proposal is None or not self.proposal.unresolved:
            return "no draft"
        first = self.proposal.unresolved[0]
        return first.node_kind or first.reason


# The drafter of this process, when it is one of `redraft`'s workers.
_worker: dict[str, draft.Drafter] = {}


def _attempt(record: Json, make: draft.Drafter) -> tuple[draft.Draft | None, bool]:
    """The draft of `record`, or `True` when its drafter lends none and it borrows."""
    try:
        return make.draft(record), False
    except Borrows:
        return None, True


def _chunk(
    make: Callable[[], draft.Drafter], records: tuple[Json, ...]
) -> list[tuple[draft.Draft | None, bool]]:
    # Made here rather than by the pool's initializer, so that `Unavailable` reaches the
    # caller as itself.
    if "drafter" not in _worker:
        _worker["drafter"] = make()
    return [_attempt(record, _worker["drafter"]) for record in records]


def redraft(
    found: dict[str, Path],
    sources: card.Sources,
    make: Callable[[], draft.Drafter],
    left: list[str] | None = None,
    workers: int = 1,
) -> list[Redraft]:
    """Each marked file with what the current translator drafts for its card, in name order.
    It writes nothing, so an `Unavailable` raised here leaves the tree as it was. The cards
    whose draft raises `Borrows` are added to `left` instead. With `workers`, more than
    `CHUNK` files are drafted by that many processes (drafting is Python that holds the
    interpreter lock), each with a drafter of its own from `make`, which must then pickle.
    """
    with card_store.Store(sources.store) as store:
        records = [
            (name, path, store.card(name)) for name, path in sorted(found.items())
        ]
    known = [record for _, _, record in records if record is not None]
    attempts: list[tuple[draft.Draft | None, bool]] = []
    if workers > 1 and len(known) > CHUNK:
        with ProcessPoolExecutor(workers) as pool:
            for part in pool.map(partial(_chunk, make), batched(known, CHUNK)):
                attempts += part
    elif known:
        drafts = make()
        attempts = [_attempt(record, drafts) for record in known]
    out: list[Redraft] = []
    complete: list[tuple[int, Json, draft.Draft]] = []
    made = iter(attempts)
    for name, path, record in records:
        if record is None:
            out.append(Redraft(name, path, None, None, None))
            continue
        proposal, borrows = next(made)
        if proposal is None or borrows:
            if left is None:
                raise Borrows
            left.append(name)
            continue
        if proposal.complete:
            complete.append((len(out), record, proposal))
        out.append(Redraft(name, path, record, proposal, None))
    if complete:
        formatted = driver.texts(
            [(record, proposal) for _, record, proposal in complete]
        )
        for (index, _, _), content in zip(complete, formatted, strict=True):
            out[index].text = content
    return out


def borrowers(
    found: dict[str, Path], sources: card.Sources, make: draft.Drafter
) -> dict[str, Path]:
    """The marked files whose drafts have a clause to borrow, by a drafter that lends none."""
    out: dict[str, Path] = {}
    with card_store.Store(sources.store) as store:
        for name, path in found.items():
            if record := store.card(name):
                try:
                    make.draft(record)
                except Borrows:
                    out[name] = path
    return out


def marked(sources: card.Sources) -> dict[str, Path]:
    """Every marked card file, by card name. A tree with none is found without opening the card
    store."""
    if not any(marker.digits(p) is not None for p in card_files.files(sources.cards)):
        return {}
    return marker.drafts(sources.cards, sources.store)


@dataclass
class Recall:
    report: Report
    files: dict[str, list[str]] = field(
        default_factory=lambda: {
            k: [] for k in ("unchanged", "rewritten", "withdrawn", "edited")
        }
    )
    # The files listed as `edited`.
    edited: list[Path] = field(default_factory=list)


def build_scenario() -> Path:
    """The `vellum_scenario` of the `engine-scenario` product, built by Ignite when the tree's is
    missing or old."""
    # Imported here: only a recall that renders cards needs it.
    from .ignite.rust import SCENARIO_PROGRAM

    # Its output goes through, so that a wait for cores or a build error is seen.
    try:
        built = subprocess.run(SCENARIO_BUILD, cwd=paths.REPO, check=False)
    except OSError as error:
        raise Unavailable(f"engine-scenario was not built: {error}") from error
    if built.returncode != 0:
        raise Unavailable(f"`{' '.join(SCENARIO_BUILD)}` exited {built.returncode}")
    return system.exe(paths.ENGINE.parent / SCENARIO_PROGRAM)


def granted_cores() -> int:
    return int(os.environ.get("IGNITE_CORES") or os.cpu_count() or 1)


def recall(
    sources: card.Sources,
    make: Callable[..., draft.Drafter] | None = None,
    verify: Verify | None = None,
    build: Callable[[], Path] | None = None,
    workers: int = 1,
) -> Recall:
    """`make` takes the arguments of `drafter`, and `build` returns the binary that renders
    cards."""
    make = make or drafter
    verify = verify or driver.verify
    build = build or build_scenario
    found = marked(sources)
    drafts: list[Redraft] = []
    if found:
        left: list[str] = []
        # Without audits, which change no draft's text, so that only a clause Phase does not
        # translate needs a rendered card.
        translate = partial(make, sources, audit=False, lends=False)
        drafts = redraft(found, sources, translate, left, workers)
        binary: Path | None = None
        if left:
            binary = build()
            borrowing = {name: found[name] for name in left}
            lend = partial(make, sources, audit=False, binary=binary)
            drafts += redraft(borrowing, sources, lend)
        # The files to rewrite are drafted once more with their `audits`, which the `agree`
        # step of `verify` reads. Comparing with the audited cards renders them.
        changed = {
            d.name: d.path
            for d in drafts
            if d.text is not None and not d.unchanged and marker.untouched(d.path)
        }
        if changed:
            audit = partial(make, sources, audit=True, binary=binary or build())
            again = {d.name: d for d in redraft(changed, sources, audit)}
            drafts = [again.get(d.name, d) for d in drafts]
        drafts.sort(key=lambda d: d.name)
    groups = set_groups.SetGroups()
    crates = sorted({groups.group_of(d.record) for d in drafts if d.record is not None})
    done = Recall(Report(crates, phase_coverage.release_of()))
    rewritten: list[driver.Card] = []
    for d in drafts:
        record, proposal, text = d.record, d.proposal, d.text
        if d.unchanged:
            done.files["unchanged"].append(d.name)
            done.report.add(d.name)
            done.report.settle([d.name], "unchanged")
        elif not marker.untouched(d.path):
            done.files["edited"].append(d.name)
            done.edited.append(d.path)
            done.report.add(d.name)
            done.report.settle([d.name], "edited")
        elif record is None or proposal is None or text is None:
            done.files["withdrawn"].append(d.name)
            target = driver.Card(
                d.name, d.path, "", proposal or draft.Draft(""), record or {}
            )
            done.report.reject(target, "withdrawn", d.reason(), "incomplete draft")
            target.remove()
        else:
            d.path.write_text(text, encoding="utf-8")
            rewritten.append(
                driver.Card(
                    driver.engine_name(record),
                    d.path,
                    groups.group_of(record),
                    proposal,
                    record,
                )
            )
    passed = verify(rewritten, done.report, False) if rewritten else []
    for target in rewritten:
        if target in passed:
            done.files["rewritten"].append(target.name)
        else:
            done.files["withdrawn"].append(target.name)
            target.remove()
    done.report.settle((t.name for t in passed), "rewritten")
    driver.record_debts(passed, done.report)
    return done


def report_path() -> Path:
    return paths.cache_root() / "phase" / "recall.json"


def run(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    try:
        done = recall(sources, workers=granted_cores())
    except Unavailable as reason:
        print(f"card recall: nothing changed: {reason}")
        return 1
    destination = Path(args.report) if args.report else report_path()
    done.report.write(destination)
    for kind, names in done.files.items():
        print(f"{kind}: {len(names)}")
    for line in done.report.debt_lines() + done.report.bucket_lines():
        print(line)
    for path in done.edited:
        print(f"{where(path)}:{line_of(path)}: {EDITED}")
    print(f"card recall: wrote {destination}")
    return 2 if done.files["edited"] else 0


def where(path: Path) -> str:
    try:
        return path.relative_to(paths.REPO).as_posix()
    except ValueError:
        return path.as_posix()


def line_of(path: Path) -> int:
    """The line number of the file's provisional line."""
    head = marker.split(path.read_text(encoding="utf-8"))[0]
    return head.count("\n") + 1


def problems(
    sources: card.Sources,
    make: Callable[[card.Sources], draft.Drafter] | None = None,
    scope: Callable[[dict[str, Path]], draft_scope.Scope] | None = None,
    say: Callable[[str], None] = lambda line: None,
    part: Part = Part.ALL,
    binary: Path | None = None,
) -> list[str]:
    """Each marked file someone edited but did not record as read, and each untouched one the
    current translator drafts differently. `scope` picks, from the marked files by card name,
    those to draft again; without it, all are. Of those, `part` says which to make. The hand
    edits are looked for in every file, which costs one hash each. `say` is told how many
    drafts were made and how many were skipped. `binary` renders the cards a draft borrows
    from. Raises `Unavailable` when it cannot draft."""
    found = marked(sources)
    if not found:
        return []
    out: list[str] = []
    edited = {name for name, path in found.items() if not marker.untouched(path)}
    for name in sorted(edited):
        out.append(f"{where(found[name])}:{line_of(found[name])}: {EDITED}")
    picked = draft_scope.Scope(None, "a full run") if scope is None else scope(found)
    rest = {
        name: path
        for name, path in found.items()
        if name not in edited and (picked.names is None or name in picked.names)
    }
    skipped = len(found) - len(edited) - len(rest)

    def making(lends: bool) -> draft.Drafter:
        if make is not None:
            return make(sources)
        return drafter(sources, audit=False, binary=binary, lends=lends)

    if rest and part is Part.BORROWED:
        borrowing = borrowers(rest, sources, making(lends=False))
        skipped += len(rest) - len(borrowing)
        rest = borrowing
    left: list[str] = []
    drafts = (
        redraft(rest, sources, partial(making, part is not Part.TRANSLATED), left)
        if rest
        else []
    )
    say(f"made {len(drafts)} drafts and skipped {skipped}: {picked.reason}")
    if left:
        say(f"left {len(left)} drafts that borrow an ability to `borrowed-drafts`")
    for d in drafts:
        if not d.unchanged:
            said = (
                "drafts it differently"
                if d.text
                else f"has no complete draft ({d.reason()})"
            )
            out.append(
                f"{where(d.path)}:{line_of(d.path)}: {RECALL}: the translator now {said}"
            )
    return out


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser(
        "recall",
        help="draft every unread Phase draft again; rewrite or withdraw those that changed",
    )
    p.add_argument(
        "--report",
        help="where to write the JSON report (default $VELLUM_CACHE/phase/recall.json)",
    )
    p.set_defaults(func=run)
