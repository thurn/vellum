"""How much of a session each card of the Proven Sprint gets: its level of depth.

A card is *Deep* if no oracle confirmed it, one of its mechanics is on few cards, or it uses a
vocabulary entry that no other card file uses or that `docs/bugs.md` names often. It is *Plain*
if its generated text is its Oracle text and every entry it uses is also used by a card file
without a provisional line. Every other card is *Standard*. A vocabulary entry is an
`Owner::name` in the card's definition.
"""

from __future__ import annotations

import json
import re
from collections import Counter
from collections.abc import Iterable, Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from .. import card_files, card_store, paths, provisional
from . import calendar

Json = card_store.Json
BUGS: Path = paths.REPO / "docs" / "bugs.md"
ALLOWLIST: Path = paths.REPO / "data" / "card-text-allowlist.json"
DEEP, STANDARD, PLAIN = "Deep", "Standard", "Plain"
LEVELS: tuple[str, ...] = (DEEP, STANDARD, PLAIN)
# A mechanic on fewer cards than this is rare.
RARE = 10
# This many entries of the bug history make a vocabulary entry suspect.
OFTEN = 3

ENTRY: re.Pattern[str] = re.compile(r"\b([A-Z]\w*)::([A-Za-z_]\w*)")
# Comments and string literals, which may name an entry that the definition doesn't use.
PROSE: re.Pattern[str] = re.compile(r'//[^\n]*|"(?:[^"\\]|\\.)*"')
SPAN: re.Pattern[str] = re.compile(r"`([^`]+)`")


@dataclass(frozen=True)
class Facts:
    """What the whole pool says about one card's mechanics and vocabulary."""

    # How many implemented cards have each mechanic.
    carriers: Mapping[str, int]
    # How many card files use each vocabulary entry.
    files: Mapping[str, int]
    # The entries that a card file without a provisional line uses.
    settled: frozenset[str]
    # The entries that `OFTEN` or more entries of the bug history name.
    suspect: frozenset[str]
    # The cards whose generated text differs from their Oracle text.
    differs: frozenset[str]


def entries(source: str) -> frozenset[str]:
    """The vocabulary entries of a card file. `Printed::` names the card itself."""
    return frozenset(
        f"{owner}::{name}"
        for owner, name in ENTRY.findall(PROSE.sub(" ", source))
        if owner not in ("Printed", "Self")
    )


def suspects(history: str) -> frozenset[str]:
    """The entries that `OFTEN` or more bugs of this history name in backticks. A bug is a
    top-level list item."""
    named: Counter[str] = Counter()
    for bug in re.split(r"^- ", history, flags=re.M)[1:]:
        spans = " ".join(SPAN.findall(bug))
        named.update({f"{owner}::{name}" for owner, name in ENTRY.findall(spans)})
    return frozenset(entry for entry, count in named.items() if count >= OFTEN)


def level(
    name: str,
    words: Iterable[str],
    mechanics: Iterable[str],
    vocabulary: frozenset[str],
    facts: Facts,
) -> str:
    """The level of a card with these words on its provisional line."""
    if (
        provisional.NO_ORACLE in words
        or any(facts.carriers.get(m, 0) < RARE for m in mechanics)
        or any(facts.files.get(e, 0) <= 1 or e in facts.suspect for e in vocabulary)
    ):
        return DEEP
    if name not in facts.differs and vocabulary <= facts.settled:
        return PLAIN
    return STANDARD


@dataclass(frozen=True)
class Pool:
    """The implemented cards, read once."""

    facts: Facts
    records: Mapping[str, Json]
    texts: Mapping[str, str]

    def level(self, name: str) -> str:
        return level(
            name,
            provisional.words(self.texts[name]),
            calendar.mechanics_of(self.records[name]),
            entries(self.texts[name]),
            self.facts,
        )

    def provisional(self) -> dict[str, Json]:
        """The record of each card whose file has a `// Provisional` line."""
        return {
            name: record
            for name, record in self.records.items()
            if provisional.LINE.search(self.texts[name])
        }


def read(
    cards: Path = card_files.CARDS,
    store: Path = card_store.STORE,
    bugs: Path = BUGS,
    allowlist: Path = ALLOWLIST,
) -> Pool:
    files = card_files.implemented(cards, store)
    names = sorted(files)
    with card_store.Store(store) as opened:
        records = dict(zip(names, opened.cards(names)))
    texts = {name: files[name].read_text(encoding="utf-8") for name in names}
    used: Counter[str] = Counter()
    settled: set[str] = set()
    for text in texts.values():
        found = entries(text)
        used.update(found)
        if not provisional.LINE.search(text):
            settled |= found
    carriers: Counter[str] = Counter(
        m for record in records.values() for m in calendar.mechanics_of(record)
    )
    facts = Facts(
        carriers,
        used,
        frozenset(settled),
        suspects(bugs.read_text(encoding="utf-8")),
        frozenset(cast(Json, json.loads(allowlist.read_text(encoding="utf-8")))),
    )
    return Pool(facts, records, texts)
