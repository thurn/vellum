"""Target properties for a creature's combat role: blocking, unblocked, and "attacking or
blocking".

Phase lists "attacking or blocking" as two properties of one `Typed` filter,
`[{"type": "Attacking"}, {"type": "Blocking"}]`, in that order. It uses the same list
shape for "and" elsewhere, so the pair is read as `Filter::AnyOf` only when the
ability's Oracle text says "attacking or blocking", and is rejected otherwise. A lone
`Attacking` property stays unsupported here, as it was before this module. Phase has no
`Blocked` property: Smite's "target blocked creature" is an empty `Typed` filter, which
the targets family rejects, so no reader produces `Filter::Blocked`.
"""

from __future__ import annotations

from ..build import Build
from ..node import Node, Unsupported, node_kind
from ..registry import PROPERTIES

ATTACKING_OR_BLOCKING = "Filter::AnyOf(&[Filter::Attacking, Filter::Blocking])"
PAIR = "properties:Attacking+Blocking"


def says_attacking_or_blocking(build: Build) -> bool:
    return "attacking or blocking" in build.description.lower()


def attacking(node: Node, build: Build) -> str:
    """The first of the pair says both roles; `blocking` then adds nothing."""
    if says_attacking_or_blocking(build):
        return ATTACKING_OR_BLOCKING
    if "blocking" in build.description.lower():
        raise Unsupported("target property: Attacking and Blocking without 'or'", PAIR)
    raise Unsupported(
        "target property.type: unsupported value 'Attacking'",
        node_kind("target_property", "Attacking"),
    )


def blocking(node: Node, build: Build) -> str:
    if says_attacking_or_blocking(build):
        return ""
    if "attacking" in build.description.lower():
        raise Unsupported("target property: Attacking and Blocking without 'or'", PAIR)
    return "Filter::Blocking"


def unblocked(node: Node, build: Build) -> str:
    return "Filter::Unblocked"


for _key, _reader in (
    ("Attacking", attacking),
    ("Blocking", blocking),
    ("Unblocked", unblocked),
):
    PROPERTIES.register(_key, _reader)
