"""The line that marks a card file as provisional: landed before everything about it was settled.

It is directly below the header's end marker:

    // Provisional (unread 3f9c2a41d07b, proof, rulings, ui): `just set debt` says what is left to settle.

The words are the card's debts (`DEBTS`). A card with no debt has no line. The debts are kept in
the card's own file, not in one list, so that tickets writing different cards of a set never
edit the same file. `just card ingest` writes the line for a card that it lands, and
`just set check --mark` for a card that an agent wrote.

`unread` means that ingest wrote the file and nobody has read it. The twelve hexadecimal digits
after it are the start of the SHA-256 of the file's text after the line, so a file that someone
edited no longer matches them. A card file without `unread` counts as audited: an agent wrote or
read it. `just set read` removes the word. `card_ingest/marker.py` finds the unread files.

What reads the line, besides the readers of `unread`:

- `card-scenarios` (`ignite/card_scenarios.py`) passes a card with the debt `proof` whose
  scenarios show too little, and still fails one whose scenarios fail. It passes a card that
  `data/unproven-cards.txt` names in the same way, so that the tolerance outlasts the line.
  `just set debt --write-unproven` adds the cards with `proof` to that list.
- The interface corpus (`client/corpus.py`) leaves out the recordings of a card with `unread` or
  `ui`, and those of a card with the note `sampled`: someone looked at its moments, and the
  nightly sweep goes on testing one such card in eight.

This module imports nothing of the package, so that a check that reads the line has it as its
only new input.
"""

from __future__ import annotations

import hashlib
import re
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path

# `card_header.END` (a test holds the two together).
HEADER_END = "// End of the generated card header."
UNREAD = "unread"
PROOF = "proof"
ORACLE_GAP = "oracle-gap"
NO_ORACLE = "no-oracle"
RULINGS = "rulings"
UI = "ui"
# Not a debt: the card's moments were looked at, and its recordings stay out of the corpus.
SAMPLED = "sampled"
# The cards whose scenarios may show too little with or without a line: one
# `<crate>/<set>/<card>` per line, sorted. Whoever proves a card deletes its name.
UNPROVEN_LIST = "data/unproven-cards.txt"
DEBTS: dict[str, str] = {
    UNREAD: "`just card ingest` wrote the file and nobody has read it",
    PROOF: "a mutant survives the card's scenarios, or an ability is exercised by none",
    ORACLE_GAP: "neither XMage nor Forge confirmed some of its scenarios",
    NO_ORACLE: "neither XMage nor Forge confirmed any of its scenarios",
    RULINGS: "a Scryfall ruling has no entry in the ledger or the ruling groups",
    UI: "nobody has looked at its moments from both seats",
}
ORDER: tuple[str, ...] = (*DEBTS, SAMPLED)
LINE: re.Pattern[str] = re.compile(r"^// Provisional \(([^)\n]*)\):.*\n", re.M)
DIGITS: re.Pattern[str] = re.compile(r"[0-9a-f]{12}")


@dataclass(frozen=True)
class Parts:
    """A card file's text, taken apart at its provisional line."""

    # What comes before the line: the generated header, when the line is where it belongs.
    head: str
    # The words of the line, or none for a file without one.
    words: tuple[str, ...]
    # The digits after `unread`, empty when someone deleted them, or None without that word.
    digits: str | None
    # What comes after the line. In a file without one, what comes after the header.
    rest: str


def split(text: str) -> Parts:
    if found := LINE.search(text):
        given = [w for w in re.split(r"[,\s]+", found.group(1)) if w]
        digits = [w for w in given if DIGITS.fullmatch(w)]
        words = tuple(w for w in given if w not in digits)
        unread = (digits or [""])[0] if UNREAD in words else None
        return Parts(text[: found.start()], words, unread, text[found.end() :])
    head, end, rest = text.partition(HEADER_END + "\n")
    return Parts(head + end, (), None, rest) if end else Parts("", (), None, text)


def words(text: str) -> tuple[str, ...]:
    """The words of the file's provisional line, or none for a file without one."""
    return split(text).words


def read(path: Path) -> tuple[str, ...]:
    return words(path.read_text(encoding="utf-8"))


def unproven_cards(root: Path) -> frozenset[str]:
    """The names in the unproven list of the repository at `root`, none if it has no list."""
    path = root / UNPROVEN_LIST
    if not path.is_file():
        return frozenset()
    return frozenset(path.read_text(encoding="utf-8").split())


def hashed(rest: str) -> str:
    """The digits for a file whose text after the line is `rest`."""
    return hashlib.sha256(rest.encode("utf-8")).hexdigest()[:12]


def stamp(text: str, debts: Iterable[str], fresh: bool = False) -> str:
    """The file's text with a line naming `debts`, or with no line when there are none. A file
    that was `unread` keeps its digits, which still show whether someone edited it, unless
    `fresh` asks for the digits of the text as it is."""
    wanted = set(debts)
    if unknown := wanted - set(ORDER):
        raise ValueError(f"unknown debt(s): {', '.join(sorted(unknown))}")
    parts = split(text)
    if not wanted:
        return parts.head + parts.rest
    head, end, rest = (parts.head + parts.rest).partition(HEADER_END + "\n")
    if not end:
        raise ValueError("the card file has no generated header")
    digits = parts.digits
    if fresh or digits is None:
        digits = hashed(rest)
    named = ", ".join(
        f"{word} {digits}".rstrip() if word == UNREAD else word
        for word in ORDER
        if word in wanted
    )
    line = f"// Provisional ({named}): `just set debt` says what is left to settle.\n"
    return head + end + line + rest


def outside_corpus(path: Path) -> bool:
    """Whether the interface corpus leaves out the recordings of the card in this file."""
    return bool({UNREAD, UI, SAMPLED} & set(read(path)))
