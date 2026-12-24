"""The `TargetOnly` head of a sub-ability chain."""

from __future__ import annotations

import json
import re

from .build import Build
from .node import Node, Unsupported, tag
from .target_counts import TargetCounts
from .targets import target as read_target

# The opening of a sentence whose first link only names its target, after an activation cost.
CHOOSE_TARGET: re.Pattern[str] = re.compile(
    r"^(?:[^:]*: )?Choose target [^.,;:]+\.\s", re.IGNORECASE
)


def read_head(
    body: Node,
    build: Build,
    child: object,
    duration: object,
    up_to: TargetCounts | None,
    optional: bool,
    test: str,
) -> None:
    """A `TargetOnly` head, Phase's reading of "Choose target creature. ..." or of a chain
    whose first sentence only names its target: the head adds the ability's target spec and
    has no effect of its own, and the links after it name that target by `ParentTarget`.
    Phase drops clauses from these chains ("Target opponent chooses a creature", "Choose
    two target creatures", "who has more life than you"), so only a sentence that opens
    "Choose target ..." whose later link reads `ParentTarget`, with no tracked set, is
    accepted. "Choose up to two creatures" (no target word) and Phase's placeholder `Any`
    target stay rejected."""
    body.take("type")
    if (
        child is None
        or duration is not None
        or up_to
        or optional
        or test
        or not CHOOSE_TARGET.match(build.description)
        or '"ParentTarget"' not in json.dumps(child)
        or '"Tracked' in json.dumps(child)
    ):
        raise Unsupported(
            "effect: TargetOnly without a chain or a target word",
            "effect:TargetOnly",
        )
    raw = body.fields.get("target")
    if tag(raw) not in ("Typed", "Player", "Opponent"):
        raise Unsupported(
            "effect.target: TargetOnly of a placeholder target", "effect:TargetOnly"
        )
    chosen = read_target(body.take("target"), build)
    body.finish()
    if not chosen.spec:
        raise Unsupported(
            "effect.target: TargetOnly that nothing targets", "effect:TargetOnly"
        )
    build.add_target(chosen.spec)
