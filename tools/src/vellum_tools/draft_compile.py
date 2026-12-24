"""Whether what the translator writes still compiles against the engine's types.

The readers write Rust as strings, so nothing else notices when a struct gains a field or a
builder's argument changes type until ingest compiles a whole batch. `problems` drafts every
card of the card store, picks a small set whose drafts hold every struct literal and `use`
line that any complete draft holds, puts each of those in its card crate in a mirror of the
tree (`mirror`) and checks those crates with cargo.

The tree itself is never written. The gate runs other checks in it at the same time, and Ignite
refuses a landing whose source changes while its checks run.

The set is picked by the check itself, so that a new reader needs no list to be kept up to
date. Its names are cached under a hash of everything drafting reads, so a change that drafting
does not read, such as one to the vocabulary, drafts only the picked cards.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
from pathlib import Path
from typing import cast

from . import (
    card,
    card_check,
    card_recall,
    card_store,
    draft,
    draft_scope,
    paths,
    phase_coverage,
    set_groups,
)
from .card_ingest import driver

Json = card_store.Json

TOOLS = "tools/src/vellum_tools"
# What checking any crate costs, counted in card files.
CRATE_COST = 200

# A struct literal in a draft.
DRAFTED: re.Pattern[str] = re.compile(r"\b((?:[A-Z]\w*::)*[A-Z]\w*) \{ ")
USES: re.Pattern[str] = re.compile(r"^use [^;]+;", re.MULTILINE)


def features(proposal: draft.Draft) -> set[str]:
    """The struct literals and `use` lines of a draft."""
    text = f"{proposal.preamble}\n{proposal.expression}"
    return {*DRAFTED.findall(text), *USES.findall(proposal.preamble)}


def greedy(held: dict[str, set[str]], cost: dict[str, int]) -> list[str]:
    """Keys of `held` that together hold every feature of all of them, taken greedily: each is
    the one that adds the most for its cost, the first by name on a tie.
    """
    missing: set[str] = set().union(*held.values())
    chosen: list[str] = []
    while missing:
        name = max(sorted(held), key=lambda n: len(held[n] & missing) / cost.get(n, 1))
        chosen.append(name)
        missing -= held[name]
    return sorted(chosen)


def cover(
    drafts: dict[str, draft.Draft], crate_of: dict[str, str], sizes: dict[str, int]
) -> list[str]:
    """A small set of the cards of `drafts` whose drafts hold every feature of all of them.
    Cargo's time goes on the crates it checks, far more than on the cards in them, so the
    crates are picked first, from `sizes` (the card files of each), and then the cards.
    """
    held = {name: features(proposal) for name, proposal in drafts.items()}
    by_crate: dict[str, set[str]] = {}
    for name, found in held.items():
        by_crate.setdefault(crate_of[name], set()).update(found)
    cost = {crate: sizes.get(crate, 0) + CRATE_COST for crate in by_crate}
    crates = set(greedy(by_crate, cost))
    return greedy({n: f for n, f in held.items() if crate_of[n] in crates}, {})


def mirror(root: Path, crates: list[str]) -> Path:
    """The workspace of `root` again, under its ignored `target/`, whose card crates `crates` are
    copies that drafts may be written into. Everything else is a link to the file or directory of
    the tree. The place is always the same, so that Cargo finds what it compiled there before.
    """
    into = root / "target" / "draft-compile"
    if into.exists():
        shutil.rmtree(into)
    cards = Path("engine") / "cards"
    # Each directory that holds a copy is a real one, and what else it holds is linked.
    copied = {cards / crate for crate in crates}
    for parent in (Path(), Path("engine"), cards):
        (into / parent).mkdir(parents=True, exist_ok=True)
        source = root / parent
        for entry in source.iterdir() if source.is_dir() else ():
            path = parent / entry.name
            if path in {Path("engine"), cards, Path("target"), Path("engine/target")}:
                continue
            if path not in copied and entry.name != ".git":
                (into / path).symlink_to(entry)
    for path in copied:
        if (root / path).is_dir():
            # Keeps the times Cargo compares.
            shutil.copytree(root / path, into / path)
        else:
            (into / path).mkdir()
    return into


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


def input_hash(root: Path) -> str:
    """A hash of everything a draft that borrows nothing depends on, and of this module."""
    files = sorted((root / TOOLS).glob("draft*.py"))
    for name in (draft_scope.STORE, *draft_scope.SHARED):
        path = root / name
        files.extend(sorted(path.rglob("*.py")) if name.endswith("/") else [path])
    digest = hashlib.sha256()
    for path in files:
        if path.is_file():
            content = hashlib.sha256(path.read_bytes()).hexdigest()
            digest.update(f"{path.relative_to(root).as_posix()} {content}\n".encode())
    return digest.hexdigest()


def complete(drafter: draft.Drafter, record: Json) -> draft.Draft | None:
    """The draft of `record`, or None when it is not complete or borrows from a card."""
    try:
        proposal = drafter.draft(record)
    except card_recall.Borrows:
        return None
    return proposal if proposal.complete else None


def picked(
    root: Path, drafter: draft.Drafter, records: dict[str, Json]
) -> list[tuple[Json, draft.Draft]]:
    """The cards to compile, each with its draft: the `cover` of every complete draft."""
    cache = paths.cache_root() / "phase" / "draft-compile" / f"{input_hash(root)}.json"
    if cache.is_file():
        names = cast(list[str], json.loads(cache.read_text(encoding="utf-8")))
        again = {n: p for n in names if (p := complete(drafter, records[n]))}
        # Every name drafts in full again unless an input is missing from the hash.
        if len(again) == len(names):
            return [(records[name], again[name]) for name in names]
    drafts = {
        name: proposal
        for name, record in records.items()
        if (proposal := complete(drafter, record))
    }
    groups = set_groups.SetGroups()
    crate_of = {name: groups.group_of(records[name]) for name in drafts}
    sizes = {
        crate: len(list((root / "engine" / "cards" / crate).rglob("*.rs")))
        for crate in set(crate_of.values())
    }
    names = cover(drafts, crate_of, sizes)
    cache.parent.mkdir(parents=True, exist_ok=True)
    # Replaced whole, since checks in other trees read the same file.
    partial = cache.with_suffix(f".{os.getpid()}")
    partial.write_text(json.dumps(names), encoding="utf-8")
    partial.replace(cache)
    return [(records[name], drafts[name]) for name in names]


def problems(root: Path) -> list[str]:
    sources = card.Sources(
        store=root / "data" / "card-store.tsv",
        cards=root / "engine" / "cards",
        escalations=root / "data" / "card-escalations.json",
    )
    records = {str(r["name"]): r for r in phase_coverage.all_records(sources.store)}
    # A draft that borrows from a hand-written card needs a built renderer, so none is used.
    drafter = card_recall.drafter(sources, audit=False, lends=False)
    chosen = picked(root, drafter, records)
    groups = set_groups.SetGroups()
    crates = sorted({groups.group_of(record) for record, _ in chosen})
    into = mirror(root, crates)
    for (record, _), text in zip(chosen, driver.texts(chosen), strict=True):
        path = groups.card_path(record, into / "engine" / "cards")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return check_crates(into, crates)
