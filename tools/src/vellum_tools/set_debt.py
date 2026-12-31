"""`just set debt`, `just set seen` and `just set read`: what the cards of a set still owe.

`debt` reads the `// Provisional` line (`provisional.py`) of each card printed under a set's
code, or with `--all` of every card file. With `--write-unproven` it adds every card whose line
says `proof` to `data/unproven-cards.txt`, which keeps `card-scenarios` tolerating those cards
once their lines are gone. It removes no name. `read` records that someone compared a card that
`just card ingest` wrote with its Oracle text and rulings, clause by clause: it settles
`unread`, after which the card counts as audited. `seen` records that someone looked at a card's
moments: it settles `ui`. Its recordings then stay out of the interface corpus, where the
nightly sweep tests one such card in eight, unless `--corpus` says that they show something the
corpus needs. Then run `just client corpus --update`, which adds the recordings that show
something new.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from . import (
    card,
    card_files,
    card_store,
    paths,
    provisional,
    set_check,
    set_groups,
    set_plan,
    store_cards,
)

Json = card_store.Json
UNWRITTEN = "unwritten"
MEANING: dict[str, str] = {
    UNWRITTEN: "has no card file",
    **provisional.DEBTS,
}


def owed(path: Path) -> list[str]:
    """What the card in this file owes."""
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


def owed_by_all(sources: card.Sources) -> dict[str, list[str]]:
    """The cards that owe each debt, over every card file."""
    out: dict[str, list[str]] = {word: [] for word in provisional.DEBTS}
    for name, path in card_files.implemented(sources.cards, sources.store).items():
        for word in owed(path):
            out[word].append(name)
    return {word: sorted(names) for word, names in out.items()}


def run_all(args: argparse.Namespace, sources: card.Sources) -> int:
    found = owed_by_all(sources)
    if args.json:
        print(json.dumps(found, indent=1, ensure_ascii=False))
        return 0
    for word, names in found.items():
        print(f"{word:11}{len(names):6}  {provisional.DEBTS[word]}")
    return 0


def write_unproven(cards: Path, root: Path) -> int:
    """Adds each card file under `cards` whose line says `proof` to the list under `root`."""
    kept = provisional.unproven_cards(root)
    owing = {
        path.relative_to(cards).with_suffix("").as_posix()
        for path in card_files.files(cards)
        if provisional.PROOF in provisional.read(path)
    }
    names = sorted(kept | owing)
    path = root / provisional.UNPROVEN_LIST
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        "".join(f"{name}\n" for name in names), encoding="utf-8", newline="\n"
    )
    added = len(owing - kept)
    print(f"{provisional.UNPROVEN_LIST}: added {added}, {len(names)} cards listed")
    return 0


def run_debt(
    args: argparse.Namespace,
    sources: card.Sources = card.Sources(),
    root: Path = paths.REPO,
) -> int:
    if getattr(args, "write_unproven", False):
        if args.all or args.code is not None:
            print("set debt: --write-unproven takes no code or --all", file=sys.stderr)
            return 2
        return write_unproven(sources.cards, root)
    if args.all == (args.code is not None):
        print("set debt: name a set's code or give --all, not both", file=sys.stderr)
        return 2
    if args.all:
        return run_all(args, sources)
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
    for one in cards:
        text = one.path.read_text(encoding="utf-8")
        words = set(provisional.words(text)) - {provisional.UI, provisional.SAMPLED}
        if not args.corpus:
            words.add(provisional.SAMPLED)
        one.path.write_text(provisional.stamp(text, words), encoding="utf-8")
        print(f"{one.name}: {', '.join(sorted(words)) or 'nothing owed'}")
    return 0


def run_read(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    try:
        cards = set_check.named(args.names, sources)
    except ValueError as error:
        print(f"set read: {error}", file=sys.stderr)
        return 1
    for one in cards:
        text = one.path.read_text(encoding="utf-8")
        words = [w for w in provisional.words(text) if w != provisional.UNREAD]
        one.path.write_text(provisional.stamp(text, words), encoding="utf-8")
        print(f"{one.name}: {', '.join(words) or 'nothing owed'}")
    return 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = commands.add_parser("debt", help="what each card of a set still owes")
    p.add_argument("code", nargs="?")
    p.add_argument(
        "--all", action="store_true", help="count what every card file owes instead"
    )
    p.add_argument(
        "--json",
        action="store_true",
        help="each card's debts as JSON, or with --all the cards that owe each debt",
    )
    p.add_argument(
        "--write-unproven",
        action="store_true",
        help=f"add every card that owes `proof` to {provisional.UNPROVEN_LIST}",
    )
    p.set_defaults(func=run_debt)
    p = commands.add_parser(
        "read",
        help="record that an ingested card was compared with its Oracle text and rulings",
    )
    p.add_argument("names", nargs="+")
    p.set_defaults(func=run_read)
    p = commands.add_parser("seen", help="record that a card's moments were looked at")
    p.add_argument("names", nargs="+")
    p.add_argument(
        "--corpus",
        action="store_true",
        help="let the interface corpus name the card's recordings",
    )
    p.set_defaults(func=run_seen)
