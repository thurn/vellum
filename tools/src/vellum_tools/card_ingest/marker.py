"""The card files that `just card ingest` wrote and nobody has read.

Such a file has the word `unread` on its `// Provisional` line, whose form and other words
`provisional.py` describes. A card file without the word is audited: an agent wrote or read it.
`just card recall` rewrites or withdraws only files for which `untouched` is true, the drafter
borrows only from audited cards, and the interface corpus names no recording of an unread one.
"""

from __future__ import annotations

from collections.abc import Iterable
from pathlib import Path

from .. import card_files, card_store, provisional

CARDS: Path = card_files.CARDS

# What every card that ingest lands owes, which ingest never measures: nobody has read it,
# checked its rulings or looked at its moments.
ALWAYS: tuple[str, ...] = (provisional.UNREAD, provisional.RULINGS, provisional.UI)


def split(text: str) -> tuple[str, str | None, str]:
    """`text` as the part before the provisional line, the digits of an unread file (None for
    any other) and the text after the line."""
    parts = provisional.split(text)
    return parts.head, parts.digits, parts.rest


def stamp(text: str, debts: Iterable[str] = ()) -> str:
    """The text of an unread file, with a new line that names `ALWAYS` and `debts`."""
    return provisional.stamp(text, {*ALWAYS, *debts}, fresh=True)


def digits(path: Path) -> str | None:
    """The digits of an unread file, or None for an audited one."""
    return split(path.read_text(encoding="utf-8"))[1]


def untouched(path: Path) -> bool:
    """Whether nobody has read the file, nor changed the text after its line."""
    _, found, rest = split(path.read_text(encoding="utf-8"))
    return found is not None and found == provisional.hashed(rest)


def drafts(root: Path = CARDS, store: Path = card_store.STORE) -> dict[str, Path]:
    """Every unread card file under `root`, by card name."""
    return {
        name: path
        for name, path in card_files.implemented(root, store).items()
        if digits(path) is not None
    }
