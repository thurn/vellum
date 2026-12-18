"""The line that marks a card file as a draft nobody has read.

`just card ingest` writes each card file it lands with this line directly below the header's
end marker (`card_header.END`):

    // Phase draft 3f9c2a41d07b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

The twelve hexadecimal digits are the start of the SHA-256 of the file's text after the line,
so a file someone edited without deleting the line no longer matches them. `just card header`
rewrites only the lines between the header's two markers, so it never removes this line.

A card file without the line is audited: an agent wrote or read it. `just card recall` rewrites
or withdraws only files for which `untouched` is true, and the interface corpus names no
recording of a marked card.
"""

from __future__ import annotations

import hashlib
import re
from pathlib import Path

from .. import card_files, card_header, card_store

CARDS: Path = card_files.CARDS

LINE: re.Pattern[str] = re.compile(
    r"^// Phase draft ([0-9a-f]{12}): written by `just card ingest` and read by no one\. "
    r"Delete this line when you change this file by hand\.\n",
    re.M,
)


def hashed(rest: str) -> str:
    """The digits for a file whose text after the line is `rest`."""
    return hashlib.sha256(rest.encode("utf-8")).hexdigest()[:12]


def line(rest: str) -> str:
    """The marker line for a file whose text after the line is `rest`."""
    return (
        f"// Phase draft {hashed(rest)}: written by `just card ingest` and read by no one. "
        "Delete this line when you change this file by hand.\n"
    )


def split(text: str) -> tuple[str, str | None, str]:
    """`text` as the part up to and including the header's end marker, the marker line's
    digits (None when it has none) and the text after the line. A file with no generated
    header has no line: all its text is the part after it."""
    end = card_header.END + "\n"
    at = text.find(end)
    if at < 0:
        return "", None, text
    head, rest = text[: at + len(end)], text[at + len(end) :]
    found = LINE.match(rest)
    if found is None:
        return head, None, rest
    return head, found.group(1), rest[found.end() :]


def stamp(text: str) -> str:
    """The file's text with the line added below its header, or its digits refreshed."""
    if card_header.END + "\n" not in text:
        raise ValueError("the card file has no generated header")
    head, _, rest = split(text)
    return head + line(rest) + rest


def digits(path: Path) -> str | None:
    """The line's digits, or None for a file without the line."""
    return split(path.read_text(encoding="utf-8"))[1]


def untouched(path: Path) -> bool:
    """Whether the line is present and its digits match the text after it."""
    _, found, rest = split(path.read_text(encoding="utf-8"))
    return found is not None and found == hashed(rest)


def drafts(root: Path = CARDS, store: Path = card_store.STORE) -> dict[str, Path]:
    """Every marked card file under `root`, by card name."""
    return {
        name: path
        for name, path in card_files.implemented(root, store).items()
        if digits(path) is not None
    }
