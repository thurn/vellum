"""`just card recall`: finds and corrects the card files `just card ingest` wrote after the
translator or the Phase pin changed.

A marked card file (one with the Phase draft line, `card_ingest/marker.py`) is a draft nobody
has read. When a reader of the translator turns out to be wrong, the cards it drafted must be
drafted again. The translator is deterministic, so recall does this for every marked file:

1. It drafts the card again with the current translator and pin.
2. When the new draft's file text (`driver.text`) equals the file, it does nothing
   (`unchanged`).
3. Otherwise, when the file's digits no longer match its text, someone changed it by hand and
   kept the line. It lists the file as `edited` and never rewrites it.
4. Otherwise, when the card has no complete draft now, it withdraws the file: it deletes it.
5. Otherwise it rewrites the file with the new draft and a fresh marker line.

Then it runs `driver.verify` (every step of the landing rule) over the rewritten files, and
withdraws each one that fails a step. It is the one command that may delete a card file, and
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
from collections.abc import Callable
from dataclasses import dataclass, field
from enum import Enum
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
)
from .card_ingest import driver, marker
from .card_ingest.report import Report

Json = card_store.Json
Verify = Callable[[list[driver.Card], Report, bool], list[driver.Card]]

RECALL = "run `just card recall`"
EDITED = "this file was changed by hand: delete its Phase draft line"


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
        return self.text == self.path.read_text(encoding="utf-8")

    def reason(self) -> str:
        """Why the card has no complete draft now."""
        if self.record is None:
            return "the card store has no such card"
        if self.proposal is None or not self.proposal.unresolved:
            return "no draft"
        first = self.proposal.unresolved[0]
        return first.node_kind or first.reason


def redraft(
    found: dict[str, Path],
    sources: card.Sources,
    make: draft.Drafter,
    left: list[str] | None = None,
) -> list[Redraft]:
    """Each marked file with what the current translator drafts for its card. It writes
    nothing, so an `Unavailable` raised here leaves the tree as it was. The cards whose draft
    raises `Borrows` are added to `left` instead."""
    out: list[Redraft] = []
    complete: list[tuple[int, Json, draft.Draft]] = []
    with card_store.Store(sources.store) as store:
        for name, path in sorted(found.items()):
            record = store.card(name)
            if record is None:
                out.append(Redraft(name, path, None, None, None))
                continue
            try:
                proposal = make.draft(record)
            except Borrows:
                if left is None:
                    raise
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
    """Every marked card file, by card name. A tree with no file carrying the line, as most
    are, is found without opening the card store."""
    if not any(
        "// Phase draft " in p.read_text("utf-8")
        for p in card_files.files(sources.cards)
    ):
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


def recall(
    sources: card.Sources,
    make: Callable[[card.Sources], draft.Drafter] | None = None,
    verify: Verify | None = None,
) -> Recall:
    make = make or drafter
    verify = verify or driver.verify
    found = marked(sources)
    drafts = redraft(found, sources, make(sources)) if found else []
    groups = set_groups.SetGroups()
    crates = sorted({groups.group_of(d.record) for d in drafts if d.record is not None})
    done = Recall(Report(crates, phase_coverage.release_of()))
    rewritten: list[driver.Card] = []
    for d in drafts:
        if d.unchanged:
            done.files["unchanged"].append(d.name)
            done.report.add(d.name)
            done.report.settle([d.name], "unchanged")
        elif not marker.untouched(d.path):
            done.files["edited"].append(d.name)
            done.edited.append(d.path)
            done.report.add(d.name)
            done.report.settle([d.name], "edited")
        elif d.record is None or d.proposal is None or d.text is None:
            done.files["withdrawn"].append(d.name)
            target = driver.Card(
                d.name, d.path, "", d.proposal or draft.Draft(""), d.record or {}
            )
            done.report.reject(target, "withdrawn", d.reason(), "incomplete draft")
            target.remove()
        else:
            d.path.write_text(d.text, encoding="utf-8")
            rewritten.append(
                driver.Card(
                    driver.engine_name(d.record),
                    d.path,
                    groups.group_of(d.record),
                    d.proposal,
                    d.record,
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
    return done


def report_path() -> Path:
    return paths.cache_root() / "phase" / "recall.json"


def run(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    try:
        done = recall(sources)
    except Unavailable as reason:
        print(f"card recall: nothing changed: {reason}")
        return 1
    destination = Path(args.report) if args.report else report_path()
    done.report.write(destination)
    for kind, names in done.files.items():
        print(f"{kind}: {len(names)}")
    for line in done.report.bucket_lines():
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
    """The line number of the file's Phase draft line."""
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
    """Each marked file someone edited without deleting its line, and each untouched one the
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
        redraft(rest, sources, making(lends=part is not Part.TRANSLATED), left)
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
