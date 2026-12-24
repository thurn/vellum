"""Commanders.

"Commander creatures you own have ..." is a `Typed` filter with Phase's `IsCommander`
property, which is `Filter::Commander` (CR 903.3: the designation is no characteristic of
the object). Ownership is the `Owned` property's, and a granted ability is read by the
`MODIFICATIONS` readers like any other.
"""

from __future__ import annotations

from ..build import Build
from ..node import Node
from ..registry import MODIFICATIONS, PROPERTIES
from ..statics import hoisted, static


def commander(node: Node, build: Build) -> str:
    return "Filter::Commander"


def grant_static(node: Node, build: Build) -> str:
    """A quoted static ability, which the creature has as its own."""
    definition = node.take("definition")
    return hoisted(build, lambda: static(definition, build))


PROPERTIES.register("IsCommander", commander)
MODIFICATIONS.register("GrantStaticAbility", grant_static)
