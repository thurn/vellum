"""{X} and hybrid mana in an activation cost: "{X}{G}{G}: ..." and "{X}{B/G}, {T}: ...".

Phase writes each as a shard of the mana cost: `X`, a pair of colors such as `BlackGreen`,
`Two<color>` or `Phyrexian<color>`. The ability's X is announced as it is activated, so the
amounts of its effect read it (`Amount::X`).

Only an activation cost is read here. An {X} paid as an effect resolves, a keyword's cost and
a printed additional cost mean other things, so `costs.mana_cost` still rejects the shard
there. A snow symbol has no vocabulary: a cost cannot hold {S}.
"""

from __future__ import annotations

from typing import cast

from ..build import Build
from ..costs import NONE, mana_cost
from ..node import COLORS, Json, Unsupported, items

# The two-color hybrid shards, in the order of the rules' allied and enemy pairs.
PAIRS: tuple[tuple[str, str], ...] = (
    ("White", "Blue"),
    ("Blue", "Black"),
    ("Black", "Red"),
    ("Red", "Green"),
    ("Green", "White"),
    ("White", "Black"),
    ("Blue", "Red"),
    ("Black", "Green"),
    ("Red", "White"),
    ("Green", "Blue"),
)
COLORED: tuple[str, ...] = ("White", "Blue", "Black", "Red", "Green")
SYMBOLS: dict[str, str] = {
    "X": "{X}",
    **{a + b: f"{{{COLORS[a]}/{COLORS[b]}}}" for a, b in PAIRS},
    **{f"Two{color}": f"{{2/{COLORS[color]}}}" for color in COLORED},
    **{f"Phyrexian{color}": f"{{{COLORS[color]}/P}}" for color in COLORED},
}


def activation_mana(value: object, build: Build) -> str:
    """The mana of a cost's `Mana` part, with {X} and hybrid symbols where the cost is an
    activated ability's."""
    if not build.cost_types or not isinstance(value, dict):
        return mana_cost(value)
    fields = cast(Json, value)
    shards = items(fields.get("shards", []))
    if "Snow" in shards:
        raise Unsupported(
            "mana cost.shards: a cost cannot hold 'Snow'", "mana cost.shards:Snow"
        )
    special = [
        SYMBOLS[shard]
        for shard in shards
        if isinstance(shard, str) and shard in SYMBOLS
    ]
    if not special:
        return mana_cost(fields)
    rest = mana_cost(
        {
            **fields,
            "shards": [
                shard
                for shard in shards
                if not (isinstance(shard, str) and shard in SYMBOLS)
            ],
        }
    )
    symbols = "" if rest == NONE else rest.removeprefix('mana("').removesuffix('")')
    return f'mana("{"".join(special)}{symbols}")'
