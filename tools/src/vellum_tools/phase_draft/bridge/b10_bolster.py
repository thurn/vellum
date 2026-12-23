"""Phase's `Bolster` effect: the keyword action "bolster N", by you (CR 701.39a)."""

from __future__ import annotations

import re

from ..build import Build
from ..node import Node, Unsupported, fixed
from ..registry import EFFECTS

# `BOLSTER_MOST` in the vocabulary.
MOST = 10


def bolster(code: Node, build: Build) -> str:
    scope = build.scope
    if scope.duration is not None or scope.all_players:
        raise Unsupported("effect: Bolster with this scope", "effect:Bolster.scope")
    count = fixed(code.take("count"), 1, MOST)
    # "That player bolsters" is another player's action, which `bolster` does not say.
    if not re.search(rf"\bbolster {count}\b", build.description, re.IGNORECASE):
        raise Unsupported(
            "effect: the text does not say you bolster", "effect:Bolster.wording"
        )
    return f"bolster({count})"


EFFECTS.register("Bolster", bolster)
