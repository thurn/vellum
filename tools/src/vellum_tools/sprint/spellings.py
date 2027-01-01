"""`just sprint spellings`: the clauses the cards define in more than one way, so that one
spelling of each can be kept.

A card's clauses are the paragraphs of its Oracle text. Its definitions are the elements of
its `.abilities(..)` lists, and the two are paired in order. A card whose numbers of
paragraphs and elements differ is counted as "not paired" and left out. This is a report, not
a check: a wrong pair costs only a look.

Spellings are compared without white space, the card's names, numbers or mana costs, and with
the file's own `const` and `static` items written out where an element names them.
"""

from __future__ import annotations

import argparse
import re
import sys
from collections.abc import Callable, Iterable, Iterator
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from .. import bugs, card_files, card_store, render_diff, set_plan
from . import calendar, depth, plan

Json = card_store.Json
EXAMPLES = 3

# A string, a character or a comment. Strings are matched so that no `//` or bracket inside
# one counts.
TOKEN: re.Pattern[str] = re.compile(
    r'(?P<kept>"(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)\')|//[^\n]*|/\*.*?\*/', re.S
)
ITEM: re.Pattern[str] = re.compile(
    r"^(?:pub(?:\([^)]*\))? )?(?:const|static) ([A-Z][A-Z0-9_]*)\s*:[^=]*=", re.M
)
# Where a file's scenarios and other conditional items start. No definition follows.
SCENARIOS: re.Pattern[str] = re.compile(r"^#\[cfg\(", re.M)
MANA: re.Pattern[str] = re.compile(
    r'\bmana\("[^"]*"\)|\bManaCost::(?:generic\([^()]*\)|NONE)|\bManaSet::(?:of|one)\([^()]*\)'
)
NUMBER_WORD: re.Pattern[str] = re.compile(
    r"\b(?:two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fifteen|twenty)\b"
)


@dataclass(frozen=True)
class Spelling:
    """One way the cards define a clause."""

    # One card's element, as written, on one line.
    shown: str
    # The cards that write it this way, sorted.
    cards: list[str]


def uncommented(source: str) -> str:
    """The definitions of a card file: no comments and no scenarios."""
    text = TOKEN.sub(lambda found: found["kept"] or "", source)
    end = SCENARIOS.search(text)
    return text[: end.start()] if end else text


def split(text: str, start: int = 0) -> tuple[list[str], int]:
    """The parts of the list or expression at `start`, split at its commas outside brackets,
    up to the closing bracket or `;` that ends it, and where that is."""
    parts: list[str] = []
    depth = 0
    begin = at = start
    while at < len(text):
        char = text[at]
        if char in "\"'" and (token := TOKEN.match(text, at)):
            at = token.end()
            continue
        if char in "([{":
            depth += 1
        elif char in ")]}":
            if depth == 0:
                break
            depth -= 1
        elif depth == 0 and char == ";":
            break
        elif depth == 0 and char == ",":
            parts.append(text[begin:at])
            begin = at + 1
        at += 1
    parts.append(text[begin:at])
    return [part.strip() for part in parts if part.strip()], at


def items(text: str) -> dict[str, str]:
    """The file's `const` and `static` items by name."""
    found: dict[str, str] = {}
    for item in ITEM.finditer(text):
        _, end = split(text, item.end())
        found[item[1]] = text[item.end() : end].strip()
    return found


def expanded(element: str, named: dict[str, str], seen: frozenset[str]) -> str:
    """`element` with each of the file's items written out in place of its name."""

    def write(found: re.Match[str]) -> str:
        name = found["name"]
        if name is None or name not in named or name in seen:
            return found[0]
        return expanded(named[name], named, seen | {name})

    return re.sub(
        r'"(?:[^"\\]|\\.)*"|&?(?<![:\w])(?P<name>[A-Z][A-Z0-9_]+)\b(?!::)',
        write,
        element,
    )


def elements(source: str) -> list[str]:
    """The elements of the card's lists of abilities: the front face's (`CARD`'s), then those
    of its other faces in the file's order."""
    text = uncommented(source)
    named = items(text)
    main = text.find("static CARD:")
    calls = sorted(
        re.finditer(r"\.abilities\(\s*", text),
        key=lambda call: (call.start() < main, call.start()),
    )
    found: list[str] = []
    for call in calls:
        arguments, _ = split(text, call.end())
        for argument in arguments:
            value = argument
            if re.fullmatch(r"&?[A-Z][A-Z0-9_]*", value):
                value = named.get(value.lstrip("&"), value)
            if value.startswith("&["):
                parts, _ = split(value, 2)
            else:
                parts = [value]
            found += [expanded(part, named, frozenset()) for part in parts]
    return found


def spelling(element: str, names: Iterable[str]) -> str:
    """What two elements must share to be one spelling."""
    text = MANA.sub("#", element)
    text = re.sub(r"\bManaColor::\w+", "ManaColor::#", text)
    text = re.sub(r"\bPrinted::\w+", "Printed::~", text)
    for name in sorted(names, key=len, reverse=True):
        text = text.replace(f'"{name}"', '"~"')
    text = re.sub(r"(?:\{[^}\"]*\})+(?=[^\"\n]*\")|\b\d+\b", "#", text)
    text = "".join(text.split())
    return re.sub(r",(?=[)\]}])", "", text)


def paragraphs(record: Json) -> list[tuple[str, str]]:
    """The card's Oracle paragraphs, each as printed without reminder text and as a clause. A
    mode's line belongs to the paragraph that offers it."""
    faces = render_diff.oracle_faces(record)
    names = [face.name for face in faces]
    found: list[tuple[str, str]] = []
    for face in faces:
        context = render_diff.context_of(
            str(record["name"]),
            names,
            face.spell,
            legendary=face.legendary,
            planeswalker=face.planeswalker,
        )
        lines: list[str] = []
        for line in face.text.split("\n"):
            if line.startswith("•") and lines:
                lines[-1] += " " + line
            else:
                lines.append(line)
        for line in lines:
            clause = " ".join(set_plan.sentences_of(line, context))
            if clause := NUMBER_WORD.sub("#", clause).strip():
                printed = re.sub(r"\([^)]*\)", "", line).strip().casefold()
                found.append((printed, clause))
    return found


def keywords_of(printed: str) -> list[str] | None:
    """The keywords a paragraph lists, or None when it says more than that."""
    keywords = calendar.catalog("keyword-abilities")
    parts = re.split(r"[,;] ", printed)
    listed = "." not in printed and all(
        any(part == word or part.startswith(f"{word} ") for word in keywords)
        for part in parts
    )
    return parts if listed else None


def declared(printed: str, source: str) -> bool:
    """Whether a paragraph only lists keywords that the card writes as `Keywords::..`."""
    parts = keywords_of(printed)
    return parts is not None and all(
        re.search(rf"\bKeywords::{part.upper().replace(' ', '_')}\b", source)
        for part in parts
    )


def pair(record: Json, source: str) -> list[tuple[str, str]] | None:
    """Each of the card's clauses with the element that defines it, or None when the numbers
    of the two differ. A line of keywords that the card writes as `Keywords::..` is left out, and
    so is any other line that only lists keywords when that makes the numbers agree."""
    written = elements(source)
    kept = [line for line in paragraphs(record) if not declared(line[0], source)]
    if len(kept) != len(written):
        kept = [line for line in kept if keywords_of(line[0]) is None]
    clauses = [clause for _, clause in kept]
    faces = render_diff.oracle_faces(record)
    # An instant or a sorcery writes all of its paragraphs as one spell ability.
    if len(written) == 1 and len(faces) == 1 and faces[0].spell and clauses:
        clauses = [" ".join(clauses)]
    if len(clauses) != len(written):
        return None
    return list(zip(clauses, written))


def report(
    cards: Iterable[tuple[str, Json, str]],
) -> tuple[list[tuple[str, list[Spelling]]], int, int]:
    """The clauses of `cards` (each a name, record and source) with more than one spelling,
    the most spellings first, and the numbers of cards paired and not paired."""
    found: dict[str, dict[str, tuple[str, set[str]]]] = {}
    paired = unpaired = 0
    for name, record, source in sorted(cards, key=lambda card: card[0]):
        pairs = pair(record, source)
        if pairs is None:
            unpaired += 1
            continue
        paired += 1
        faces = cast(list[Json], record["faces"])
        names = [name, *(str(face["name"]) for face in faces)]
        for clause, element in pairs:
            ways = found.setdefault(clause, {})
            _, users = ways.setdefault(
                spelling(element, names), (" ".join(element.split()), set())
            )
            users.add(name)
    clauses = [
        (
            clause,
            sorted(
                (Spelling(shown, sorted(users)) for shown, users in ways.values()),
                key=lambda way: (-len(way.cards), way.shown),
            ),
        )
        for clause, ways in found.items()
        if len(ways) > 1
    ]
    clauses.sort(key=lambda entry: (-len(entry[1]), entry[0]))
    return clauses, paired, unpaired


def shown(clauses: list[tuple[str, list[Spelling]]]) -> Iterator[str]:
    for clause, ways in clauses:
        yield f"{len(ways)} spellings: {clause}"
        for way in ways:
            examples = "; ".join(way.cards[:EXAMPLES])
            yield f"  {len(way.cards)} cards ({examples})"
            yield f"    {way.shown}"
        yield ""


def chosen(
    day: int | None,
    mechanic: str | None,
    *,
    cards: Path = card_files.CARDS,
    store: Path = card_store.STORE,
    path: Path = calendar.SPRINT,
    filed: Callable[[], plan.Filed] = plan.filed,
) -> list[tuple[str, Json, str]]:
    """The name, record and source of each card asked for: a day's provisional cards, the
    implemented cards with a mechanic, or every implemented card."""
    files = card_files.implemented(cards, store)
    if day is not None:
        held = filed()
        if day in held.lists:
            names = [name for name in sorted(held.lists[day]) if name in files]
        else:
            assigned = calendar.assign(
                level=depth.read(cards, store, sprint=path).level,
                lists=held.lists,
                held=held.cards,
                cards=cards,
                store=store,
                path=path,
            )
            if day not in assigned:
                raise SystemExit(f"the calendar has no day {day}")
            names = assigned[day]
    else:
        names = sorted(files)
    with card_store.Store(store) as opened:
        records = opened.cards(names)
    return [
        (name, record, files[name].read_text(encoding="utf-8"))
        for name, record in zip(names, records)
        if mechanic is None or mechanic.lower() in calendar.mechanics_of(record)
    ]


def run(args: argparse.Namespace) -> int:
    try:
        cards = chosen(args.day, args.mechanic)
    except bugs.TicketError as error:
        print(f"sprint spellings: {error}", file=sys.stderr)
        return 1
    if not cards:
        print("no implemented card was chosen")
        return 1
    clauses, paired, unpaired = report(cards)
    for line in shown(clauses):
        print(line)
    print(
        f"{len(clauses)} clauses with more than one spelling; "
        f"{paired} cards paired, {unpaired} not paired"
    )
    return 0


def register(commands: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = commands.add_parser("spellings", help="The ways cards write the same idea")
    which = parser.add_mutually_exclusive_group(required=True)
    which.add_argument("day", type=int, nargs="?", help="a day of the calendar")
    which.add_argument("--mechanic", help="every implemented card with this mechanic")
    which.add_argument("--all", action="store_true", help="every implemented card")
    parser.set_defaults(func=run)
