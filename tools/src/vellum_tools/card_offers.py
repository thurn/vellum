"""Phrases, as card_words.PHRASES lists them, for an offer of damage that stops an instruction.

The rules that card_words applies first have already dropped each "'s".
"""

from __future__ import annotations

PHRASES: list[tuple[str, str]] = [
    # "Any player may have ~ deal 5 damage to them. If no one does, ..." offers each player
    # the damage, which the renderer says as the choice it is.
    (
        r"\bany player may have ~ deal (\d+) damage to them ?\. ?if no one does ?,",
        r"any player may ~ deals \1 damage to that player . otherwise ,",
    ),
    # "[Do this] to target creature unless its controller has ~ deal 2 damage to them": the
    # controller chooses first, and the instruction happens only if they refuse the damage.
    (
        r"(^|[.:] ?)([^.:]*?)\btarget (\w+) unless (?:its?|that \3(?:'s)?) controller has "
        r"(?:~|this creature) deal (\d+) damage to them ?\.",
        r"\1target \3 controller may ~ deals \4 damage to that player . otherwise , \2it .",
    ),
]
