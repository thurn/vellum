"""Whether what the translator writes still compiles against the engine's types.

The readers write Rust as strings, so nothing else notices when a struct gains a field or a
builder's argument changes type until ingest compiles a whole batch. `problems` drafts the
cards of `data/phase-draft-compile.json`, chosen as a small set whose drafts hold every
struct literal and `use` line the readers write, puts each draft in its card crate, checks
those crates with cargo and then restores the tree.

A literal that a reader can write and no listed card's draft holds is a problem too: the
data file lists under `unwritten` the ones no complete draft writes at all.
"""

from __future__ import annotations

import json
import re
from pathlib import Path
from typing import cast

from . import (
    card,
    card_check,
    card_recall,
    card_store,
    draft,
    phase_coverage,
    set_groups,
)
from .card_ingest import driver

Json = card_store.Json

DATA = "data/phase-draft-compile.json"
TOOLS = "tools/src/vellum_tools"
# A struct literal in a reader's source, whose braces an f-string doubles.
WRITTEN: re.Pattern[str] = re.compile(
    r"\b((?:[A-Z]\w*::)*[A-Z]\w*) \{\{? (?=[a-z_]\w*[:,]|[a-z_]\w* \}|\.\.|\{)"
)
# A struct literal in a draft.
DRAFTED: re.Pattern[str] = re.compile(r"\b((?:[A-Z]\w*::)*[A-Z]\w*) \{ ")
USES: re.Pattern[str] = re.compile(r"^use [^;]+;", re.MULTILINE)


def written(root: Path) -> set[str]:
    """The name of every struct literal the readers' sources spell."""
    tools = root / TOOLS
    paths = [*(tools / "phase_draft").rglob("*.py"), *tools.glob("draft*.py")]
    names: set[str] = set()
    for path in paths:
        if path.name != "draft_compile.py":
            names.update(WRITTEN.findall(path.read_text(encoding="utf-8")))
    return names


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
    listed = cast(Json, json.loads((root / DATA).read_text(encoding="utf-8")))
    names = cast(list[str], listed["cards"])
    unwritten = set(cast(list[str], listed["unwritten"]))
    sources = card.Sources(
        store=root / "data" / "card-store.tsv",
        cards=root / "engine" / "cards",
        escalations=root / "data" / "card-escalations.json",
    )
    records = {str(r["name"]): r for r in phase_coverage.all_records(sources.store)}
    # A draft that borrows from a hand-written card needs a built renderer, so no listed
    # card may borrow.
    drafter = card_recall.drafter(sources, audit=False, lends=False)
    found: list[str] = []
    chosen: list[tuple[Json, draft.Draft]] = []
    for name in names:
        try:
            proposal = drafter.draft(records[name])
        except card_recall.Borrows:
            proposal = None
        if proposal is not None and proposal.complete:
            chosen.append((records[name], proposal))
        else:
            found.append(
                f"{DATA}: {name!r} no longer drafts in full from Phase alone; "
                "list a card whose draft writes what it did"
            )
    covered: set[str] = set().union(*(features(p) for _, p in chosen))
    found.extend(
        f"{DATA}: no listed card's draft writes the literal `{literal}`; add one to "
        "`cards`, or the name to `unwritten` if no complete draft writes it"
        for literal in sorted(written(root) - covered - unwritten)
    )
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
        found.extend(check_crates(root, crates))
    finally:
        for path, content in saved.items():
            if content is not None:
                path.write_bytes(content)
                continue
            path.unlink(missing_ok=True)
            if path.parent.is_dir() and not any(path.parent.iterdir()):
                path.parent.rmdir()
    return found
