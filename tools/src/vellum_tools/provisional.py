"""The line that marks a card file as provisional: landed before everything about it was settled.

`just set check --mark` writes it directly below the header's end marker:

    // Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

The words are the card's debts (`DEBTS`). A card with no debt has no line. The debts are kept in
the card's own file, not in one list, so that tickets writing different cards of a set never
edit the same file. Two things read the line:

- `card-scenarios` (`ignite/card_scenarios.py`) passes a card with the debt `proof` whose
  scenarios show too little, and still fails one whose scenarios fail.
- The interface corpus (`client/corpus.py`) leaves out the recordings of a card with `ui`, and
  those of a card with the note `sampled`: someone looked at its moments, and the nightly
  sweep goes on testing one such card in eight, as it does for Phase drafts.

An agent wrote or read a provisional card, so it counts as audited everywhere else. This module
imports nothing of the package, so that a check that reads the line has it as its only new input.
"""

from __future__ import annotations

import re
from collections.abc import Iterable
from pathlib import Path

# `card_header.END` (a test holds the two together).
HEADER_END = "// End of the generated card header."
PROOF = "proof"
ORACLE_GAP = "oracle-gap"
NO_ORACLE = "no-oracle"
RULINGS = "rulings"
UI = "ui"
# Not a debt: the card's moments were looked at, and its recordings stay out of the corpus.
SAMPLED = "sampled"
DEBTS: dict[str, str] = {
    PROOF: "a mutant survives the card's scenarios, or an ability is exercised by none",
    ORACLE_GAP: "neither XMage nor Forge confirmed some of its scenarios",
    NO_ORACLE: "neither XMage nor Forge confirmed any of its scenarios",
    RULINGS: "a Scryfall ruling has no entry in the ledger or the ruling groups",
    UI: "nobody has looked at its moments from both seats",
}
ORDER: tuple[str, ...] = (*DEBTS, SAMPLED)
LINE: re.Pattern[str] = re.compile(r"^// Provisional \(([^)\n]*)\):.*\n", re.M)


def words(text: str) -> tuple[str, ...]:
    """The words of the file's provisional line, or none for a file without one."""
    found = LINE.search(text)
    if found is None:
        return ()
    return tuple(w for w in re.split(r"[,\s]+", found.group(1)) if w)


def read(path: Path) -> tuple[str, ...]:
    return words(path.read_text(encoding="utf-8"))


def stamp(text: str, debts: Iterable[str]) -> str:
    """The file's text with a line naming `debts`, or with no line when there are none."""
    wanted = set(debts)
    if unknown := wanted - set(ORDER):
        raise ValueError(f"unknown debt(s): {', '.join(sorted(unknown))}")
    bare = LINE.sub("", text, count=1)
    if not wanted:
        return bare
    head, end, rest = bare.partition(HEADER_END + "\n")
    if not end:
        raise ValueError("the card file has no generated header")
    named = ", ".join(w for w in ORDER if w in wanted)
    line = f"// Provisional ({named}): `just set debt` says what is left to settle.\n"
    return head + end + line + rest


def outside_corpus(path: Path) -> bool:
    """Whether the interface corpus leaves out the recordings of the card in this file."""
    return bool({UI, SAMPLED} & set(read(path)))
