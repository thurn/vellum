"""The property `Historic`: "historic permanent", "historic card", "historic creature".

CR 700.6: "The term historic refers to an object that has the legendary supertype, the
artifact card type, or the Saga subtype." It is `Filter::Historic` of a target, a cost, a
search, a dig and a static ability's subjects. `b13_casts` and `b2_targets_filter` read "a
historic spell" of a cast trigger, which must agree with the trigger's words.
"""

from __future__ import annotations

from ..build import Build
from ..node import Node
from ..registry import PROPERTIES


def historic(node: Node, build: Build) -> str:
    return "Filter::Historic"


def not_historic(node: Node, build: Build) -> str:
    """ "Each nonland permanent that's not historic"."""
    return "Filter::Not(&Filter::Historic)"


PROPERTIES.register("Historic", historic)
PROPERTIES.register("NotHistoric", not_historic)
