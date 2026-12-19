"""A play permission that lasts "until the end of your next turn"
(`Duration::EndOfYourNextTurn`).

Phase writes that permission's `duration` as `UntilYourNextTurn` (Alania's Pathmaker:
"Exile the top card of your library. Until the end of your next turn, you may play that
card."), the tag it also gives a permission that ends as that turn begins. The two end a
whole turn apart, so the tag alone does not say which: the permission is read as
`Duration::EndOfYourNextTurn` only when the ability's wording says "until the end of your
next turn", and is rejected otherwise as `GrantCastingPermission.duration`.
"""

from __future__ import annotations

import re

from ..build import Build
from ..node import Unsupported
from ..registry import PERMISSION_DURATIONS

# The words of the duration, ahead of the permission or after it.
END_OF_NEXT_TURN: re.Pattern[str] = re.compile(
    r"\buntil the end of your next turn\b", re.I
)


def end_of_your_next_turn(value: object, build: Build) -> str:
    """`UntilYourNextTurn` on a permission whose sentence says "until the end of your next
    turn"."""
    if not END_OF_NEXT_TURN.search(build.description):
        raise Unsupported(
            f"permission.duration: {value!r} without the words of its end",
            "GrantCastingPermission.duration",
        )
    return "Duration::EndOfYourNextTurn"


PERMISSION_DURATIONS.register("UntilYourNextTurn", end_of_your_next_turn)
