"""Phase's `Named`, `ColorCount`, `Counters` and `WasDealtDamageThisTurn` filter properties.

- `Named`: Phase lowercases the name ("cards named avarax"), so it is matched against the
  card store without regard to case and written as the store prints it. It can also cut or
  extend a name ("Ancestral Anger in your graveyard"), so a name that is no card's is
  refused.
- `ColorCount`: none is `Filter::Colorless`, one or more is `Filter::Colored` and two or
  more is `Filter::Multicolored`. Exactly one, "monocolored", is refused
  (`target_property:ColorCount@monocolored`): the renderer has no word for it.
- `Counters`: "with a counter on it" is `with_any_counter()`, and a count of exactly none is
  its negation, of any kind or of one kind.
- `WasDealtDamageThisTurn`: `Filter::DealtDamageThisTurn`.

Every other comparator or count is refused.
"""

from __future__ import annotations

import json
from functools import cache

from ..build import Build
from ..effects_players import counter_name
from ..node import Node, Unsupported
from ..registry import PROPERTIES
from ..targets import card_names

# Each `ColorCount` comparison and number with its filter.
COLOR_COUNTS: dict[tuple[object, object], str] = {
    ("EQ", 0): "Filter::Colorless",
    ("GE", 1): "Filter::Colored",
    ("GE", 2): "Filter::Multicolored",
}


@cache
def printed_names() -> dict[str, tuple[str, ...]]:
    """The store's card names, by their case-folded form."""
    found: dict[str, tuple[str, ...]] = {}
    for name in sorted(card_names()):
        found[name.casefold()] = (*found.get(name.casefold(), ()), name)
    return found


def named(node: Node, build: Build) -> str:
    name = node.take("name")
    matches = printed_names().get(name.casefold(), ()) if isinstance(name, str) else ()
    if len(matches) != 1:
        raise Unsupported(
            f"target property.name: {name!r} is not one card's name",
            "target_property:Named",
        )
    return f"Filter::Named({json.dumps(matches[0], ensure_ascii=False)})"


def color_count(node: Node, build: Build) -> str:
    comparator = node.take("comparator")
    count = node.take("count")
    if type(count) is int and (comparator, count) in COLOR_COUNTS:
        return COLOR_COUNTS[(comparator, count)]
    why = "monocolored" if (comparator, count) == ("EQ", 1) else "count"
    raise Unsupported(
        f"target property: ColorCount {comparator} {count}",
        f"target_property:ColorCount@{why}",
    )


def counters(node: Node, build: Build) -> str:
    comparator = node.take("comparator")
    count = node.take("count")
    wanted = node.take("counters")
    number = count.get("value") if isinstance(count, dict) else None
    if count != {"type": "Fixed", "value": number} or (comparator, number) not in (
        ("GE", 1),
        ("EQ", 0),
    ):
        raise Unsupported(
            f"target property: Counters {comparator} {count!r}",
            "target_property:Counters@count",
        )
    if wanted == {"type": "Any"}:
        found = "with_any_counter()"
    elif (
        comparator == "EQ"
        and isinstance(wanted, dict)
        and wanted == {"type": "OfType", "data": wanted.get("data")}
    ):
        found = f"with_counter({counter_name(wanted['data'])})"
    else:
        raise Unsupported(
            f"target property: Counters of {wanted!r}",
            "target_property:Counters@kind",
        )
    return found if comparator == "GE" else f"Filter::Not(&{found})"


def dealt_damage(node: Node, build: Build) -> str:
    return "Filter::DealtDamageThisTurn"


PROPERTIES.register("Named", named)
PROPERTIES.register("ColorCount", color_count)
PROPERTIES.register("Counters", counters)
PROPERTIES.register("WasDealtDamageThisTurn", dealt_damage)
