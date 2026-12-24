"""Whether what the translator writes still compiles against the engine's types.

The readers write Rust as strings, so nothing else notices when a struct gains a field or a
builder's argument changes type until ingest compiles a whole batch. `problems` drafts every
card of the card store, picks a small set whose drafts hold every struct literal and `use`
line that any complete draft holds, puts each of those in its card crate, checks those crates
with cargo and then restores the tree.

The set is picked on every run, so that a new reader needs no list to be kept up to date.
"""

from __future__ import annotations

import re
from pathlib import Path

from . import (
    card,
    card_check,
    card_recall,
    draft,
    phase_coverage,
    set_groups,
)
from .card_ingest import driver

# A struct literal in a draft.
DRAFTED: re.Pattern[str] = re.compile(r"\b((?:[A-Z]\w*::)*[A-Z]\w*) \{ ")
USES: re.Pattern[str] = re.compile(r"^use [^;]+;", re.MULTILINE)


def features(proposal: draft.Draft) -> set[str]:
    """The struct literals and `use` lines of a draft."""
    text = f"{proposal.preamble}\n{proposal.expression}"
    return {*DRAFTED.findall(text), *USES.findall(proposal.preamble)}


def cover(drafts: dict[str, draft.Draft]) -> list[str]:
    """A small set of the cards of `drafts` whose drafts hold every feature of all of them,
    taken greedily: each card is the one that adds the most, the first by name on a tie.
    """
    held = {name: features(proposal) for name, proposal in sorted(drafts.items())}
    missing: set[str] = set().union(*held.values())
    chosen: list[str] = []
    while missing:
        name = max(held, key=lambda n: len(held[n] & missing))
        chosen.append(name)
        missing -= held[name]
    return sorted(chosen)


def check_crates(root: Path, crates: list[str]) -> list[str]:
    """The errors cargo reports for the card crates `crates`."""
    packages = [argument for crate in crates for argument in ("-p", crate)]
    result = card_check.command(
        ["cargo", "check", "--locked", "--keep-going", "--profile", "test", *packages],
        cwd=root / "engine",
    )
    if result.returncode == 0:
        return []
    lines = result.stderr.splitlines()
    errors = [
        " ".join(line.strip() for line in lines[i : i + 2])
        for i, line in enumerate(lines)
        if line.startswith("error")
    ]
    return errors or [card_check.first_error(result.stderr)]


def problems(root: Path) -> list[str]:
    sources = card.Sources(
        store=root / "data" / "card-store.tsv",
        cards=root / "engine" / "cards",
        escalations=root / "data" / "card-escalations.json",
    )
    records = {str(r["name"]): r for r in phase_coverage.all_records(sources.store)}
    # A draft that borrows from a hand-written card needs a built renderer, so none is used.
    drafter = card_recall.drafter(sources, audit=False, lends=False)
    complete: dict[str, draft.Draft] = {}
    for name, record in records.items():
        try:
            proposal = drafter.draft(record)
        except card_recall.Borrows:
            continue
        if proposal is not None and proposal.complete:
            complete[name] = proposal
    chosen = [(records[name], complete[name]) for name in cover(complete)]
    groups = set_groups.SetGroups()
    # Each file written over, with what it held.
    saved: dict[Path, bytes | None] = {}
    try:
        for (record, _), text in zip(chosen, driver.texts(chosen), strict=True):
            path = groups.card_path(record, sources.cards)
            saved[path] = path.read_bytes() if path.is_file() else None
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        crates = sorted({groups.group_of(record) for record, _ in chosen})
        return check_crates(root, crates)
    finally:
        for path, content in saved.items():
            if content is not None:
                path.write_bytes(content)
                continue
            path.unlink(missing_ok=True)
            if path.parent.is_dir() and not any(path.parent.iterdir()):
                path.parent.rmdir()
