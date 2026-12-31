"""The two lists of disagreements with an oracle, `data/oracle-divergences.json` and
`data/oracle-unconfirmed.json`, laid out to be read on a narrow screen.

An entry is an object of strings. JSON has no string that spans lines, so a string too long for
one line of 80 columns is written as a list of pieces, which joined with nothing between them are
the string. `entries` reads both forms. What an entry says comes first and the long quotation of
the rule last.

`python3 oracle_lists.py <file>...` rewrites the files in this layout. Ignite runs it on every
landing that changes one (`[format]` in ignite.toml), and `just fmt` runs it too, so nobody wraps
an entry by hand. Standard library only: it runs as a file, outside `vl`'s environment.
"""

from __future__ import annotations

import json
import re
import sys
from collections.abc import Iterable, Mapping
from pathlib import Path
from typing import cast

NAMES = ("oracle-divergences.json", "oracle-unconfirmed.json")
WIDTH = 80
FIELDS = ("oracle", "card", "scenario", "kind", "reason", "code", "cr")
# Where a string may be cut: after a space, or in a path after a slash or before a `#` or dot.
PART: re.Pattern[str] = re.compile(r"[^ ]* +|[^ ]+$")
PATH_PART: re.Pattern[str] = re.compile(r"[^/#]*/|[#.]?[^/#.]+|[#.]")
# A generated scenario's number, which any change to derivation can shift.
NUMBERED: re.Pattern[str] = re.compile(r"^generated \d+: ")


def unnumbered(scenario: str) -> str:
    """`scenario` as entries are matched against it: a generated scenario without its number,
    so that an entry still applies once the scenario is renumbered."""
    return NUMBERED.sub("generated: ", scenario)


def entries(path: Path) -> list[dict[str, str]]:
    """The entries of the file at `path`, each field a whole string. Raises `ValueError` where
    the file is not a list of objects."""
    found: object = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(found, list) or not all(isinstance(e, dict) for e in found):
        raise ValueError(f"{path.name} is not a list of entries")
    return [
        {k: joined(v) for k, v in entry.items()}
        for entry in cast(list[dict[str, object]], found)
    ]


def joined(value: object) -> str:
    if isinstance(value, list):
        return "".join(cast(list[str], value))
    return cast(str, value)


def quoted(text: str) -> str:
    return json.dumps(text, ensure_ascii=False)


def pieces(text: str, width: int) -> list[str]:
    """`text` cut into pieces that are each at most `width` columns as JSON strings, where its
    words and paths allow."""
    parts: list[str] = []
    for part in PART.findall(text):
        parts += [part] if len(quoted(part)) <= width else PATH_PART.findall(part)
    lines: list[str] = []
    for part in parts:
        if lines and len(quoted(lines[-1] + part)) <= width:
            lines[-1] += part
        else:
            lines.append(part)
    return lines


def layout(entry: Mapping[str, str]) -> dict[str, str | list[str]]:
    """`entry` in the order of `FIELDS`, with each field too long for its line in pieces."""
    order = [k for k in FIELDS if k in entry] + [k for k in entry if k not in FIELDS]
    laid_out: dict[str, str | list[str]] = {}
    for key in order:
        # The line is the indentation, the key, a colon, a space, the string and a comma.
        fits = 4 + len(quoted(key)) + 2 + len(quoted(entry[key])) + 1 <= WIDTH
        laid_out[key] = entry[key] if fits else pieces(entry[key], WIDTH - 7)
    return laid_out


def text(found: Iterable[Mapping[str, str]]) -> str:
    """The text of a file with the entries `found`."""
    laid_out = [layout(entry) for entry in found]
    return json.dumps(laid_out, indent=2, ensure_ascii=False) + "\n"


def write(path: Path, found: Iterable[Mapping[str, str]]) -> None:
    path.write_text(text(found), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    for name in sys.argv[1:]:
        write(Path(name), entries(Path(name)))
