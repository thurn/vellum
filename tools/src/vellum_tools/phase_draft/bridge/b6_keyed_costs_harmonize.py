"""Phase's harmonize keyword: a reduced casting cost from the graveyard.

Phase lists harmonize in `keywords` as `{"Harmonize": <Cost>}`. It becomes
`CastingOption::harmonize(<mana>)` on the face's `.casting(&[..])`, whose tap of up to one
untapped creature and exile are the keyword's own rules, not parts of the cost. A `Cost` with
anything besides `generic` and `shards` is rejected as `keyword:Harmonize.cost`.
"""

from __future__ import annotations

from ..build import Build
from ..costs import mana_cost
from ..node import Node, Unsupported
from ..registry import KEYWORDS


def harmonize(value: object, build: Build) -> None:
    """ "Harmonize [cost]": the cost's mana, cast from the graveyard."""
    node = Node(value, "keyword:Harmonize.cost")
    extra = set(node.fields) - {"type", "generic", "shards"}
    if extra:
        raise Unsupported(
            "keyword Harmonize: a cost of more than mana", "keyword:Harmonize.cost"
        )
    build.description = "Harmonize"
    build.casting.append(f"CastingOption::harmonize({mana_cost(value)})")
    return None


KEYWORDS.register("Harmonize", harmonize)
