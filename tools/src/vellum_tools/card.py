"""`card`: the tools a card is written with.

See `.agents/skills/card-writing/SKILL.md` for the card-writing procedure.

`card brief <name>` shows the Oracle text, a Rust draft, its render status and rulings.
For clauses the draft cannot cover, it looks up vocabulary, nearby card files and the
XMage class for the card writer.

A card someone found the vocabulary cannot express has an entry in data/card-escalations.json
(ESCALATIONS): the mechanic it needs, the rule that mechanic falls under and the ability's Oracle
text. Its brief shows that entry as a section after the Oracle text, so the next writer knows the
card is blocked until the mechanic exists. An entry with `"partial": true` is a card whose file
exists but leaves out the ability its `text` quotes, a gap data/card-text-allowlist.json pins
(card_text.py).

Never Forge's script, nor anything derived from one (K16): this module does not import forge.py
and reads nothing under Forge's checkout. A part whose source is missing (offline with no
rulings cached, no XMage checkout) says so and the brief goes on. A name the store lacks exits
1, naming the closest names it has.

`card new <name>` writes the draft and reports its render status (card_new.py).
`card check <name>` builds the card, reports generated mutation coverage, plays
its scenarios in Vellum, XMage and Forge, and checks rendered text (card_check.py).
`card diverge` records a verified oracle fault when the other oracle agrees
with Vellum (card_diverge.py).

`card rulings <name> [--add]` shows each ruling with its ledger entry and can add drafts.

`card render <name>...` (or `--all`) prints a card's rendered rules text and its diff against its
Oracle text (render_diff.py).

`card crates` writes the set crates under engine/cards from data/set-groups.json (card_crates.py).

`card header <name>` (or `--all`) rewrites a card file's generated header (card_header.py).

`card ingest --crate <crate>` writes the card files Phase's parse drafts completely and keeps
only those that pass every step of the landing rule, unread (card_ingest/).

`card recall` drafts every file ingest wrote and nobody has read again, and rewrites or
withdraws each one the translator now drafts differently (card_recall.py).

`card path <name>` prints the card's file, `engine/cards/<crate>/<set>/<card>.rs` by its first
printing (set_groups.py). A card complete from the store (store_cards.py) needs no file: it
says so and exits 0. Another card with no file yet is a record in the store alone: it says so,
with where the file would go, and exits 1. `card brief` says so of a complete card too.
"""

from __future__ import annotations

import argparse
import difflib
import json
import re
import sys
from collections.abc import Iterable, Iterator
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, cast

from . import (
    card_crates,
    card_files,
    card_header,
    card_store,
    nearest,
    paths,
    rulings as rulings_ledger,
    scryfall,
    set_groups,
    store_cards,
    vocabulary,
    xmage_classes,
)

if TYPE_CHECKING:
    from . import draft

Json = card_store.Json

# Cards the vocabulary cannot express yet, by name: the mechanic each needs (the card-writing
# skill writes these; see .agents/skills/card-writing/SKILL.md).
ESCALATIONS: Path = paths.REPO / "data" / "card-escalations.json"


@dataclass(frozen=True)
class Sources:
    """Where a brief reads from: the card store, vellum_card's source (the vocabulary) and
    the card files under engine/cards (the implemented cards). The rulings and XMage's checkout are in the cache.
    """

    store: Path = card_store.STORE
    vocabulary: Path = vocabulary.SOURCES
    cards: Path = card_files.CARDS
    escalations: Path = ESCALATIONS
    ledger: Path = rulings_ledger.LEDGER
    decks: Path = card_files.DECKS
    library: Path = rulings_ledger.LIBRARY


def find(name: str, store: card_store.Store) -> Json | str:
    """The card named `name`, by its name, a face's, or either's slug or case; else what to
    say: the closest names the store has."""
    return next(find_many((name,), store))


def find_many(names: Iterable[str], store: card_store.Store) -> Iterator[Json | str]:
    """Resolve names in order. When a slug is needed, scan the store's names at most once."""
    available: list[str] | None = None
    pending: Iterator[str] = iter(())
    by_slug: dict[str, str] = {}
    for name in names:
        if (record := store.card(name)) is not None:
            yield record
            continue
        if available is None:
            available = store.names("card")
            pending = iter(available)
        wanted = nearest.slug(name)
        if wanted not in by_slug:
            for other in pending:
                slug = nearest.slug(other)
                by_slug.setdefault(slug, other)
                if slug == wanted:
                    break
        match = by_slug.get(wanted)
        if match is not None:
            yield cast(Json, store.card(match))
        else:
            yield missing_name(name, available)


def missing_name(name: str, names: list[str]) -> str:
    folded = {n.casefold(): n for n in names}
    close = difflib.get_close_matches(name.casefold(), list(folded), n=5, cutoff=0.6)
    hint = f"; closest: {', '.join(folded[c] for c in close)}" if close else ""
    return f"no card named {name} in the card store{hint}"


def oracle_text(record: Json) -> str:
    """Each face's printed characteristics, as the card shows them."""
    out: list[str] = []
    for face in cast(list[Json], record["faces"]):
        lines = [f"{face['name']} {face.get('mana_cost', '')}".rstrip()]
        lines.append(str(face.get("type_line", "")))
        if face.get("oracle_text"):
            lines.append(str(face["oracle_text"]))
        if "power" in face:
            lines.append(f"{face['power']}/{face.get('toughness', '')}")
        for stat in ("loyalty", "defense"):
            if stat in face:
                lines.append(f"{stat.capitalize()}: {face[stat]}")
        out.append("\n".join(lines))
    return "\n\n".join(out)


def ruling_bulk() -> Path:
    """Use the last downloaded rulings when a refresh fails."""
    try:
        return scryfall.bulk_file("rulings")
    except (OSError, LookupError, ValueError) as error:
        path = scryfall.cache_dir() / "rulings.jsonl.gz"
        if not path.is_file():
            raise ValueError(
                f"Scryfall's rulings file is not cached and could not be fetched ({error})"
            ) from error
        return path


def rulings(oracle_id: str) -> list[Json] | str:
    """Scryfall's rulings on the card with `oracle_id`, oldest first, or why none can be shown."""
    try:
        path = ruling_bulk()
    except ValueError as error:
        return str(error)
    return rulings_ledger.from_bulk(path, {oracle_id})[oracle_id]


# Where a card file's scenarios begin: the module behind the `scenarios` feature.
SCENARIOS_START = r'#\[cfg\(feature = "scenarios"\)\]|pub const SCENARIOS'


def definition(path: Path) -> str:
    """A card file's definition: its code before its scenarios, comments left out."""
    return code(path.read_text())


def code(source: str) -> str:
    """The definition in the card file text `source`, as `definition` gives it."""
    text = re.split(SCENARIOS_START, source, maxsplit=1)[0]
    return "\n".join(line.split("//", 1)[0] for line in text.splitlines())


def uses(entry: vocabulary.Entry, code: str) -> bool:
    """Whether `code` names `entry`: `Effect::Counter` as written, a builder or constant of a
    module (`build::counter`) by its own name."""
    owner, item = entry.name.rsplit("::", 1)
    written = item if owner.islower() else f"{owner}::{item}"
    return re.search(rf"(?<![\w:]){re.escape(written)}\b", code) is not None


def escalation(name: str, path: Path) -> str | None:
    """What data/card-escalations.json says the card named `name` needs, as lines to print;
    None when it has no entry or the file does not exist."""
    if not path.is_file():
        return None
    entry = cast(dict[str, Json], json.loads(path.read_text())).get(name)
    if entry is None:
        return None
    if entry.get("partial") is True:
        return (
            f"Partly written: its file leaves out an ability the vocabulary cannot express "
            f"yet, and data/card-text-allowlist.json pins the missing words.\n"
            f"- Missing mechanic: {entry.get('mechanic', '?')}\n"
            f"- Rule: {entry.get('rule', '?')}\n"
            f"- Left out: {entry.get('text', '?')}\n\n"
            "Once vellum_card has an entry for that mechanic, finish the definition and delete "
            "this entry and the allowlist's in the same commit."
        )
    return (
        f"Escalated: the vocabulary cannot express it yet.\n"
        f"- Missing mechanic: {entry.get('mechanic', '?')}\n"
        f"- Rule: {entry.get('rule', '?')}\n"
        f"- Ability: {entry.get('text', '?')}\n\n"
        "Write it only once vellum_card has an entry for that mechanic; then delete this "
        "entry in the same commit."
    )


def section(title: str, body: str) -> str:
    return f"## {title}\n\n{body.strip()}\n"


def brief(record: Json, sources: Sources, drafter: draft.Drafter | None = None) -> str:
    """The packet for the card of `record`. A caller with several cards passes one `drafter`,
    which takes seconds to load."""
    from . import draft

    name = str(record["name"])
    parts = [f"# {name}\n", section("Oracle text", oracle_text(record))]
    body = ruling_lines(record, sources.ledger)
    if (complete := complete_note(record, sources)) is not None:
        parts.append(section("Complete from the store", complete))
        if body != "Scryfall has none.":
            parts.append(section("Rulings", body))
        return "\n".join(parts)
    if (escalated := escalation(name, sources.escalations)) is not None:
        parts.append(section("Escalation", escalated))

    drafter = drafter or draft.Drafter(sources)
    proposal = drafter.draft(record)
    if proposal.expression:
        code = (
            f"```rust\n{proposal.preamble}"
            f"pub static CARD: CardDef = {proposal.expression};\n```"
        )
        parts.append(section("Draft", code))
        if name in drafter.files:
            status = draft.render_status(record, drafter.renderer([name]))
        else:
            status = "Pending. Run `just card new` to write and render this draft."
        parts.append(section("Render status", status))
    if body != "Scryfall has none." or proposal.unresolved:
        parts.append(section("Rulings", body))
    if proposal.source_note:
        parts.append(section("Draft source", proposal.source_note))
    if proposal.complete:
        return "\n".join(parts)

    files = drafter.files
    entries = vocabulary.entries(sources.vocabulary)
    listed: list[str] = []
    with card_store.Store(sources.store) as store:
        for clause in proposal.unresolved:
            listed.append(f"- {clause.text} ({clause.reason})")
            for example in nearest.nearest(clause.text, name, store, files, most=3):
                path = files[example]
                code = definition(path)
                used = [entry.name for entry in entries if uses(entry, code)]
                listed.append(
                    f"  - {example}: {where(path)}"
                    + (f"\n    uses {', '.join(used)}" if used else "")
                )
    parts.append(section("Unresolved clauses", "\n".join(listed)))
    text = "\n".join(clause.text for clause in proposal.unresolved)
    shown = vocabulary.matching(text, name, entries)
    parts.append(
        section(
            "Vocabulary",
            "\n\n".join(
                f"### {entry.name} ({where(entry.path)}:{entry.line})\n\n{entry.doc}"
                for entry in shown
            )
            or "No entry shares a word with its rules text.",
        )
    )

    checkout = xmage_classes.checkout()
    if not checkout.is_dir():
        body = f"None shown: no XMage checkout at {checkout} (`just oracle-setup` makes it)."
    elif (source := xmage_classes.card_source(name, checkout)) is None:
        body = "XMage has no class for it."
    else:
        body = f"{where(source)}\n\n```java\n{source.read_text().strip()}\n```"
    parts.append(section("XMage class", body))
    return "\n".join(parts)


def where(path: Path) -> str:
    """A path in the repository relative to its root; another whole. Both with forward
    slashes, as on every machine."""
    return (
        path.relative_to(paths.REPO) if path.is_relative_to(paths.REPO) else path
    ).as_posix()


def complete_note(record: Json, sources: Sources) -> str | None:
    """What to say of a card complete from the store (store_cards.py), whose definition the
    build writes; None for a card that needs a file."""
    found = store_cards.complete(record)
    if found is None:
        return None
    path = set_groups.SetGroups().card_path(record, sources.cards)
    said = ", ".join(k.lower().replace("_", " ") for k in found) or "no abilities"
    if path.is_file():
        return (
            f"Its record is all it needs ({said}), but it has a file, {where(path)}, "
            "which the build uses instead."
        )
    return (
        f"No file is needed: {set_groups.SetGroups().group_of(record)}'s build script writes "
        f"its definition from its record ({said})."
    )


def ruling_lines(
    record: Json, ledger: Path, details: bool = False, add: bool = False
) -> str:
    found = rulings(str(record["oracle_id"]))
    if isinstance(found, str):
        if details:
            raise ValueError(found)
        return f"None shown: {found}."
    if not found:
        return "Scryfall has none."
    name = str(record["name"])
    if add:
        entries = rulings_ledger.append(ledger, name, found)
    else:
        data = rulings_ledger.load(ledger) if ledger.is_file() else {}
        entries = rulings_ledger.indexed(data.get(name, []))
    return "\n".join(
        rulings_ledger.describe(
            ruling, entries.get(rulings_ledger.key(ruling)), details
        )
        for ruling in found
    )


def run_groups(sources: Sources = Sources()) -> int:
    """Group the rulings of every marked card file and write them to the phase cache."""
    try:
        result = rulings_ledger.groups(
            scryfall.bulk_file("rulings"),
            sources.ledger,
            store_path=sources.store,
            cards=sources.cards,
        )
        out = paths.cache_root() / "phase" / "rulings-groups.json"
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    except (ValueError, OSError, LookupError) as error:
        print(f"card rulings: {error}", file=sys.stderr)
        return 1
    print(rulings_ledger.report_groups(result))
    print(f"written to {out}")
    return 0


def unlisted_rulings(sources: Sources, count: int) -> None:
    ledger = rulings_ledger.load(sources.ledger)
    implemented = card_files.implemented(sources.cards, sources.store)
    groups = set_groups.SetGroups()
    with card_store.Store(sources.store) as store:
        deck = {
            record["name"]
            for name in card_files.deck_names(sources.decks)
            if (record := store.card(name))
        }
        candidates = {
            name: str(record["oracle_id"])
            for name in sorted(
                implemented.keys() - ledger.keys(),
                key=lambda name: (name not in deck, name),
            )
            if (record := store.card(name)) is not None
            and groups.card_path(record, sources.cards).is_file()
        }
    found = rulings_ledger.from_bulk(ruling_bulk(), set(candidates.values()))
    listed = 0
    for name, oracle_id in candidates.items():
        if entries := found[oracle_id]:
            print(
                f"{name}: {len(entries)} {'ruling' if len(entries) == 1 else 'rulings'}"
            )
            listed += 1
            if listed == count:
                break


def weak_rulings(sources: Sources, count: int, after: str) -> None:
    ledger = rulings_ledger.load(sources.ledger)
    library = rulings_ledger.scenarios(sources.library.rglob("*.rs"))
    groups: set_groups.SetGroups = set_groups.SetGroups()
    selected: dict[str, tuple[str, dict[rulings_ledger.Key, Json]]] = {}
    remaining = count
    store: card_store.Store = card_store.Store(sources.store)
    with store:

        def has_file(name: object) -> bool:
            record = rulings_ledger.full_card(store, name)
            return (
                record is not None and groups.card_path(record, sources.cards).is_file()
            )

        for name in sorted(ledger):
            if name <= after:
                continue
            entries = rulings_ledger.indexed(ledger[name])
            weak = {}
            for key, entry in entries.items():
                waiting = entry.get("waiting")
                if (
                    "untestable" in entry
                    or ("covered" in entry and str(entry["covered"]) not in library)
                    or (
                        isinstance(waiting, list)
                        and waiting
                        and all(has_file(card) for card in waiting)
                    )
                ):
                    weak[key] = entry
            if not weak:
                continue
            record = rulings_ledger.full_card(store, name)
            if record is None:
                raise ValueError(
                    f"{name}: use the card's full name from the card store"
                )
            selected[name] = (str(record["oracle_id"]), weak)
            # The cursor is a card name, so include all weak entries on the boundary card.
            remaining -= len(weak)
            if remaining <= 0:
                break
    if not selected:
        return
    found = rulings_ledger.from_bulk(
        ruling_bulk(), {oracle_id for oracle_id, _ in selected.values()}
    )
    for name, (oracle_id, entries) in selected.items():
        by_key = {rulings_ledger.key(ruling): ruling for ruling in found[oracle_id]}
        for key, entry in entries.items():
            if key not in by_key:
                raise ValueError(f"{name}: {' '.join(key)} matches no ruling")
            print(
                f"{name}: {rulings_ledger.describe(by_key[key], entry, details=True)}"
            )
    print(f"Last card: {next(reversed(selected))}")


def run_rulings(args: argparse.Namespace, sources: Sources = Sources()) -> int:
    if args.after is not None and args.weak is None:
        print("card rulings: --after requires --weak", file=sys.stderr)
        return 1
    if args.unlisted is not None or args.weak is not None:
        count = args.unlisted if args.unlisted is not None else args.weak
        if count < 1 or args.name or args.add:
            print(
                "card rulings: batches need a positive count and take no card name or --add",
                file=sys.stderr,
            )
            return 1
        try:
            if args.unlisted is not None:
                unlisted_rulings(sources, count)
            else:
                weak_rulings(sources, count, args.after or "")
        except (ValueError, OSError, LookupError) as error:
            print(f"card rulings: {error}", file=sys.stderr)
            return 1
        return 0
    if args.groups:
        return run_groups(sources)
    if not args.name:
        print(
            "card rulings: give a card's name, or use --groups, --unlisted or --weak",
            file=sys.stderr,
        )
        return 1
    with card_store.Store(sources.store) as store:
        found = find(args.name, store)
    if isinstance(found, str):
        print(f"card rulings: {found}", file=sys.stderr)
        return 1
    try:
        print(ruling_lines(found, sources.ledger, details=True, add=args.add))
    except (ValueError, OSError) as error:
        print(f"card rulings: {error}", file=sys.stderr)
        return 1
    return 0


def run_brief(args: argparse.Namespace, sources: Sources = Sources()) -> int:
    from . import draft

    with card_store.Store(sources.store) as store:
        found = [find(name, store) for name in args.names]
    drafter = draft.Drafter(sources) if len(found) > 1 else None
    for record in found:
        if isinstance(record, str):
            print(f"card: {record}", file=sys.stderr)
        else:
            print(brief(record, sources, drafter))
    return 1 if any(isinstance(record, str) for record in found) else 0


def run_path(args: argparse.Namespace, sources: Sources = Sources()) -> int:
    with card_store.Store(sources.store) as store:
        found = find(args.name, store)
    if isinstance(found, str):
        print(f"card: {found}", file=sys.stderr)
        return 1
    path = set_groups.SetGroups().card_path(found, sources.cards)
    if path.is_file():
        print(where(path))
        return 0
    if store_cards.complete(found) is not None:
        print(
            f"{found['name']} is complete from the store, with no file: the build of "
            f"{set_groups.SetGroups().group_of(found)} writes its definition"
        )
        return 0
    print(
        f"card: {found['name']} is a record in the card store with no file; its file "
        f"would be {where(path)}",
        file=sys.stderr,
    )
    return 1


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    p = sub.add_parser(
        "card",
        help="the tools a card is written with: brief, rulings, new, check, render, path, header",
    )
    commands = p.add_subparsers(dest="card_command", required=True)
    b = commands.add_parser(
        "brief",
        help="draft a definition and show its Oracle text, render status and rulings",
    )
    b.add_argument(
        "names", nargs="+", help="the cards' names or slugs, e.g. 'Lightning Bolt'"
    )
    b.set_defaults(func=run_brief)
    r = commands.add_parser("rulings", help="show the rulings and their ledger entries")
    r.add_argument("name", nargs="?", help="the card's name or slug")
    modes = r.add_mutually_exclusive_group()
    modes.add_argument(
        "--groups",
        action="store_true",
        help="group the rulings of every marked card file instead",
    )
    r.add_argument(
        "--add", action="store_true", help="add unfinished entries for new rulings"
    )
    modes.add_argument(
        "--unlisted",
        nargs="?",
        const=5,
        type=int,
        help="list card files with rulings and no ledger entry",
    )
    modes.add_argument(
        "--weak",
        nargs="?",
        const=20,
        type=int,
        help="list rulings whose evidence may need another look",
    )
    r.add_argument("--after", help="resume --weak after this card name")
    r.set_defaults(func=run_rulings)
    w = commands.add_parser("path", help="the card's file, by its first printing")
    w.add_argument("name", help="the card's name or slug, e.g. 'Lightning Bolt'")
    w.set_defaults(func=run_path)
    # Imported here: both modules use this one's `find` and `Sources`.
    from . import (
        card_check,
        card_diverge,
        card_ingest,
        card_new,
        card_recall,
        phase_coverage,
        phase_pin,
        render_diff,
    )

    card_new.register(commands)
    phase_coverage.register(commands)
    phase_pin.register(commands)
    card_check.register(commands)
    card_diverge.register(commands)
    render_diff.register(commands)
    card_header.register(commands)
    card_crates.register(commands)
    card_ingest.register(commands)
    card_recall.register(commands)
