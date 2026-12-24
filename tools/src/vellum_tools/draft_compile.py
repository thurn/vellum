"""Whether what the translator writes still compiles against the engine's types.

The readers write Rust as strings, so nothing else notices when a struct gains a field, a
builder's argument changes type or a definition's `check` refuses a value until ingest compiles
a whole batch. `problems` writes the complete draft of every card with no file into its card
crate in a mirror of the tree (`mirror`) and checks those crates with cargo.

The tree itself is never written. The gate runs other checks in it at the same time, and Ignite
refuses a landing whose source changes while its checks run.

It compiles them all. A sample that held every struct literal and `use` line missed an unused
import, a `const` a reader dropped, an argument without its `&`, a token whose printings differ
and every value `check` refuses, since each depends on the rest of a draft or of its crate.
"""

from __future__ import annotations

import json
import shutil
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


def escalated(path: Path) -> set[str]:
    """The cards of `data/card-escalations.json`, which ingest does not draft."""
    if not path.is_file():
        return set()
    return set(cast(Json, json.loads(path.read_text(encoding="utf-8"))))


def problems(root: Path) -> list[str]:
    sources = card.Sources(
        store=root / "data" / "card-store.tsv",
        cards=root / "engine" / "cards",
        escalations=root / "data" / "card-escalations.json",
    )
    # A draft that borrows from a hand-written card needs a built renderer, so none is used.
    drafter = card_recall.drafter(sources, audit=False, lends=False)
    groups = set_groups.SetGroups()
    skipped = escalated(sources.escalations)
    chosen: list[tuple[Json, draft.Draft]] = []
    paths_of: list[Path] = []
    for record in phase_coverage.all_records(sources.store):
        if str(record["name"]) in skipped:
            continue
        path = groups.card_path(record, sources.cards)
        if path.is_file():
            continue
        try:
            proposal = drafter.draft(record)
        except card_recall.Borrows:
            continue
        if proposal.complete:
            chosen.append((record, proposal))
            paths_of.append(path)
    crates = sorted({groups.group_of(record) for record, _ in chosen})
    into = mirror(root, crates)
    for path, text in zip(paths_of, driver.texts(chosen), strict=True):
        path = into / path.relative_to(root)
        path.parent.mkdir(parents=True, exist_ok=True)
        # Two cards can share a file name; the second is left out.
        if not path.is_file():
            path.write_text(text, encoding="utf-8")
    return check_crates(into, crates)
