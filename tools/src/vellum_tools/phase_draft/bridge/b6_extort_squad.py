"""Extort and squad, the keywords whose abilities read what was paid as a spell was cast.

Phase lists extort as the bare `"Extort"` and squad as `{"Squad": <Cost>}`, with no trigger
node spelling out either ability. Extort becomes `Ability::EXTORT`. Squad becomes
`CastingOption::squad(mana(..))` on the face's `.casting(&[..])` and `Ability::SQUAD`, its
entering trigger, which the squad line says. Each reader accepts only the line the keyword
prints without its reminder text (`Extort`, `Squad {2}`).

A squad cost with anything besides mana is rejected as `keyword:Squad.cost`. A face that also
has kicker or multikicker is rejected as `keyword:Squad+Kicker`, because both would count their
payments as the times the spell was kicked.
"""

from __future__ import annotations

from ..build import Ability, Build
from ..costs import mana_cost
from ..node import Node, Unsupported
from ..registry import KEYWORDS


def printed_line(build: Build, line: str, keyword: str) -> None:
    """Accepts `line` as the card prints it, without reminder text, or rejects the keyword."""
    if line not in build.oracle_lines:
        raise Unsupported(
            f"keyword:{keyword}: no Oracle line {line!r}", f"keyword:{keyword}.text"
        )
    build.description = line


def extort(value: object, build: Build) -> Ability:
    """Extort, a bare keyword: `Ability::EXTORT`."""
    if value is not None:
        raise Unsupported(f"keyword:Extort: unsupported {value!r}", "keyword:Extort")
    printed_line(build, "Extort", "Extort")
    return Ability("Ability::EXTORT")


def squad(value: object, build: Build) -> Ability:
    """Squad [cost]: the casting option paid any number of times and its entering trigger."""
    node = Node(value, "keyword:Squad.cost")
    if set(node.fields) - {"type", "generic", "shards"}:
        raise Unsupported(
            "keyword Squad: a cost of more than mana", "keyword:Squad.cost"
        )
    if any(
        line.startswith(("Kicker", "Multikicker")) for line in build.oracle_lines
    ) or any("Kicker" in option for option in build.casting):
        raise Unsupported(
            "keyword Squad: a face with kicker too", "keyword:Squad+Kicker"
        )
    mana = mana_cost(value)
    symbols = mana.removeprefix('mana("').removesuffix('")')
    printed_line(build, f"Squad {symbols}", "Squad")
    build.casting.append(f"CastingOption::squad({mana})")
    return Ability("Ability::SQUAD")


KEYWORDS.register("Extort", extort)
KEYWORDS.register("Squad", squad)
