"""`ParentTarget` in a triggered ability that has no target.

Phase names by `ParentTarget` what the sentence calls "it" or "that creature". Two shapes
are read here, after the older readers give up:

- the permanent an Aura or Equipment is attached to, after the instruction on it: "tap
  enchanted creature and remove all counters from it";
- the card with the ability, where the sentence names nothing else: "When ~ deals combat
  damage, return it to its owner's hand" (CR 201.5: text that refers to the object it's on
  by name means just that particular object).
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build, Target
from ..node import Json, Node, Unsupported, items, tag
from ..registry import TARGETS, TargetReader
from ..target_counts import TargetCounts
from .b13_later import CHAIN, parts

ATTACHED = ({"type": "EnchantedBy"}, {"type": "EquippedBy"})
# The instructions that leave the attached permanent the one the next "it" names.
# `shapes` writes `SetTapState` as `Tap` or `Untap`.
KEEPS_ATTACHED = ("Tap", "Untap")
# The whole sentences in which "it" can only be the card with the ability.
ITSELF: re.Pattern[str] = re.compile(
    r"^(?:when(?:ever)? (?:~|this \w+) deals (?:combat )?damage, return it to its owner's hand\."
    r"|at the beginning of your upkeep, if (?:~|this \w+) has no \w+ counters on it, return it to "
    r"its owner's hand\."
    r"|at the beginning of your upkeep, if this card is in your graveyard, you may pay "
    r"(?:\{\w\})+\. if you do, return (?:it|~) to your hand\.)$",
    re.I,
)


def attached(build: Build) -> Target | None:
    """What the instruction before acted on, where that is the attached permanent."""
    chain = build.noted.get(CHAIN)
    if not isinstance(chain, list) or not build.links:
        return None
    kind = build.links[-1][0]
    # A fold may have taken an earlier link of the chain, so the link is found by its
    # type, and only where the chain has one of it.
    named = [link for link in cast(list[object], chain) if parts(link)[0] == kind]
    if kind not in KEEPS_ATTACHED or len(named) != 1:
        return None
    _, _, acted = parts(named[0])
    if not isinstance(acted, dict) or tag(acted) != "Typed":
        return None
    properties = items(cast(Json, acted).get("properties") or [])
    if len(properties) != 1 or properties[0] not in ATTACHED:
        return None
    build.uses.add("use vellum_card::Objects;")
    return Target(objects="Objects::AttachedTo", kind="Parent")


def itself(build: Build) -> Target | None:
    if not build.trigger_mode or build.trigger_card is not None:
        return None
    if any(kind != "PayCost" for kind, _, _ in build.links):
        return None
    if not ITSELF.match(build.description):
        return None
    return Target(objects="this()", kind="Parent")


_older: TargetReader = TARGETS.reader("ParentTarget")


def parent_target(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    try:
        return _older(node, build, up_to)
    except Unsupported as error:
        if build.targets or error.node_kind != "target:ParentTarget@NoTarget":
            raise
        found = attached(build) or itself(build)
        if found is None:
            raise
        return found


TARGETS.readers["ParentTarget"] = parent_target
