"""`just set debt` and `just set seen`: what the cards of a set still owe.

`debt` reads the `// Provisional` line (`provisional.py`) of each card printed under a set's
code. `seen` records that someone looked at a card's moments: it settles `ui`. Its recordings
then stay out of the interface corpus, where the nightly sweep tests one such card in eight,
unless `--corpus` says that they show something the corpus needs. Then run
`just client corpus --update`, which adds the recordings that show something new.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from . import (
    card,
    card_store,
    provisional,
    set_check,
    set_groups,
    set_plan,
    store_cards,
)
from .card_ingest import marker

Json = card_store.Json
UNWRITTEN = "unwritten"
DRAFT = "phase-draft"
MEANING: dict[str, str] = {
    UNWRITTEN: "has no card file",
    DRAFT: "a Phase draft that passed the landing rule and that nobody has read",
    **provisional.DEBTS,
}


def owed(path: Path) -> list[str]:
    """What the card in this file owes, and `phase-draft` for a draft nobody has read."""
    if marker.digits(path) is not None:
        return [DRAFT]
    return [word for word in provisional.read(path) if word in provisional.DEBTS]


def debts(records: list[Json], cards: Path) -> dict[str, list[str]]:
    """Each card's debts by its name, none for a settled one."""
    groups = set_groups.SetGroups()
    out: dict[str, list[str]] = {}
    for record in records:
        path = groups.card_path(record, cards)
        if path.is_file():
            out[str(record["name"])] = owed(path)
        else:
            complete = store_cards.complete(record) is not None
            out[str(record["name"])] = [] if complete else [UNWRITTEN]
    return out


def run_debt(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    try:
        records = set_plan.members(args.code.lower(), sources.store)
    except ValueError as error:
        print(f"set debt: {error}", file=sys.stderr)
        return 1
    if not records:
        print(f"No cards printed in set {args.code!r}", file=sys.stderr)
        return 1
    found = debts(records, sources.cards)
    if args.json:
        print(json.dumps(found, indent=1, ensure_ascii=False))
        return 0
    settled = sum(not words for words in found.values())
    print(f"{args.code.lower()} · {len(found)} cards, {settled} settled")
    for word, meaning in MEANING.items():
        names = [name for name, words in found.items() if word in words]
        if names:
            print(f"\n{word}: {len(names)} cards ({meaning})\n  {', '.join(names)}")
    return 0


def run_seen(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    try:
        cards = set_check.named(args.names, sources)
    except ValueError as error:
        print(f"set seen: {error}", file=sys.stderr)
        return 1
    if drafts := [c.name for c in cards if marker.digits(c.path) is not None]:
        print(
            f"set seen: {', '.join(drafts)}: delete the `// Phase draft` line first, which "
            "says that you read the file",
            file=sys.stderr,
        )
        return 1
    for one in cards:
        text = one.path.read_text(encoding="utf-8")
        words = set(provisional.words(text)) - {provisional.UI, provisional.SAMPLED}
        if not args.corpus:
            words.add(provisional.SAMPLED)
        one.path.write_text(provisional.stamp(text, words), encoding="utf-8")
        print(f"{one.name}: {', '.join(sorted(words)) or 'nothing owed'}")
    return 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser("debt", help="what each card of a set still owes")
    p.add_argument("code")
    p.add_argument("--json", action="store_true", help="each card's debts as JSON")
    p.set_defaults(func=run_debt)
    p = commands.add_parser("seen", help="record that a card's moments were looked at")
    p.add_argument("names", nargs="+")
    p.add_argument(
        "--corpus",
        action="store_true",
        help="let the interface corpus name the card's recordings",
    )
    p.set_defaults(func=run_seen)
