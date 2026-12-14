"""Afflict N, melee, dethrone, training, ingest and poisonous N, the six triggered combat
keyword abilities.

Phase lists afflict and poisonous as `{"Afflict": n}` and `{"Poisonous": n}` and the other
four as bare strings (`"Melee"`, `"Dethrone"`, `"Training"`, `"Ingest"`), with no trigger
node spelling out the ability. Each reader accepts only the line the keyword prints, with
its reminder text stripped, and builds `Ability::afflict(n)` (up to `AFFLICT_MOST`),
`Ability::MELEE`, `Ability::DETHRONE`, `Ability::TRAINING`, `Ability::INGEST`, or
`Ability::poisonous(n)` (up to `POISONOUS_MOST`). Non-integer parameters, out-of-range N,
and parameters on bare keywords are rejected.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..node import Unsupported
from ..registry import KEYWORDS, KeywordReader

# `vellum_card::AFFLICT_MOST` and `vellum_card::POISONOUS_MOST`.
AFFLICT_MOST = 6
POISONOUS_MOST = 3


def printed_line(build: Build, line: str, keyword: str) -> str:
    """`line` as the card prints it, without reminder text, or a rejection."""
    if line not in build.oracle_lines:
        raise Unsupported(
            f"keyword:{keyword}: no Oracle line {line!r}", f"keyword:{keyword}.text"
        )
    build.description = line
    return line


def numbered(keyword: str, constructor: str, most: int) -> KeywordReader:
    def read(value: object, build: Build) -> Ability:
        if not isinstance(value, int) or isinstance(value, bool):
            raise Unsupported(
                f"keyword:{keyword}: unsupported {value!r}", f"keyword:{keyword}"
            )
        if not 1 <= value <= most:
            raise Unsupported(
                f"keyword:{keyword}: {value} is past the table", f"keyword:{keyword}.n"
            )
        printed_line(build, f"{keyword} {value}", keyword)
        return Ability(f"{constructor}({value})")

    return read


def bare(keyword: str, constant: str) -> KeywordReader:
    def read(value: object, build: Build) -> Ability:
        if value is not None:
            raise Unsupported(
                f"keyword:{keyword}: unsupported {value!r}", f"keyword:{keyword}"
            )
        printed_line(build, keyword, keyword)
        return Ability(constant)

    return read


KEYWORDS.register("Afflict", numbered("Afflict", "Ability::afflict", AFFLICT_MOST))
KEYWORDS.register("Melee", bare("Melee", "Ability::MELEE"))
KEYWORDS.register("Dethrone", bare("Dethrone", "Ability::DETHRONE"))
KEYWORDS.register("Training", bare("Training", "Ability::TRAINING"))
KEYWORDS.register("Ingest", bare("Ingest", "Ability::INGEST"))
KEYWORDS.register(
    "Poisonous", numbered("Poisonous", "Ability::poisonous", POISONOUS_MOST)
)
