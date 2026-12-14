"""Rampage N and provoke, the keyword abilities whose bonus or requirement is about the
creatures blocking their creature.

Phase lists rampage as `{"Rampage": n}` and provoke as the bare `"Provoke"`, with no trigger
node spelling out either ability. Each reader accepts only the line the keyword prints, with
its reminder text stripped (`Rampage 2`, `Provoke`), and builds `Ability::rampage(n)` (whose
table goes up to `RAMPAGE_MOST`) or `Ability::PROVOKE`. A Rampage with no number, or one past
the table, and a Provoke with a parameter are rejected.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Unsupported
from ..registry import KEYWORDS

# `vellum_card::RAMPAGE_MOST`, the largest N `Ability::rampage` has a table entry for.
RAMPAGE_MOST = 6


def printed_line(build: Build, line: str, keyword: str) -> str:
    """`line` as the card prints it, without reminder text, or a rejection."""
    if line not in build.oracle_lines:
        raise Unsupported(
            f"keyword:{keyword}: no Oracle line {line!r}", f"keyword:{keyword}.text"
        )
    build.description = line
    return line


def rampage(value: object, build: Build) -> Ability:
    if not isinstance(value, int) or isinstance(value, bool):
        raise Unsupported(f"keyword:Rampage: unsupported {value!r}", "keyword:Rampage")
    if not 1 <= value <= RAMPAGE_MOST:
        raise Unsupported(
            f"keyword:Rampage: {value} is past the table", "keyword:Rampage.n"
        )
    printed_line(build, f"Rampage {value}", "Rampage")
    return Ability(f"Ability::rampage({value})")


def provoke(value: object, build: Build) -> Ability:
    if value is not None:
        raise Unsupported(f"keyword:Provoke: unsupported {value!r}", "keyword:Provoke")
    printed_line(build, "Provoke", "Provoke")
    return Ability("Ability::PROVOKE")


for _key, _reader in (("Rampage", rampage), ("Provoke", provoke)):
    KEYWORDS.register(_key, _reader)
