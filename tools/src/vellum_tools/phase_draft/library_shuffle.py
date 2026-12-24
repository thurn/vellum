"""Phase writes "shuffle [cards] into your library" as two links: the move, marked
`library_shuffle`, and a `Shuffle` by the owners of the moved cards. Vellum says both with
one `Effect::ShuffleInto`, so the second link is folded into the first."""

from __future__ import annotations

from typing import cast

from .node import Json, Node

# The `library_shuffle` of a move whose shuffle link has been folded into it.
MERGED: dict[str, object] = {"type": "Merged"}
# Every field of the shuffle link but its own `sub_ability`. Any other value, or one more
# field, is something a merged move would not say.
SHUFFLE_LINK: dict[str, object] = {
    "kind": "Spell",
    "effect": {"type": "Shuffle", "target": {"type": "ScopedPlayer"}},
    "cost": None,
    "duration": None,
    "description": None,
    "target_prompt": None,
    "condition": None,
    "optional_targeting": False,
    "optional": False,
    "forward_result": False,
    "player_scope": {
        "type": "TrackedSetPossessor",
        "relation": {"type": "All"},
        "possession": "Owner",
        "filter": {"type": "Any"},
        "caused_by": "OwnerLibraryShuffleSubject",
    },
}


# The shuffle link of "shuffle the cards from your hand into your library", whose owner is you.
YOUR_SHUFFLE_LINK: dict[str, object] = {
    **{key: value for key, value in SHUFFLE_LINK.items() if key != "player_scope"},
    "effect": {"type": "Shuffle", "target": {"type": "Controller"}},
}


def merged_shuffle(body: Node, child: object) -> object:
    """The link after `body`'s: `child`, or what follows it when `child` is the shuffle of the
    move `body` makes, which `body` then records."""
    if (
        body.fields.get("type") != "ChangeZoneAll"
        or body.fields.get("destination") != "Library"
        or body.fields.get("library_shuffle") != {"type": "TerminalShuffle"}
        or not isinstance(child, dict)
    ):
        return child
    link = dict(cast(Json, child))
    after = link.pop("sub_ability", None)
    if link.get("sub_link") == "SequentialSibling":
        del link["sub_link"]
    # `shapes.card` writes this default on every link.
    if link.get("sorcery_speed") is False:
        del link["sorcery_speed"]
    yours = (
        body.fields.get("origin") == "Hand"
        and body.fields.get("target") == {"type": "Controller"}
        and link == YOUR_SHUFFLE_LINK
    )
    if link != SHUFFLE_LINK and not yours:
        return child
    body.fields["library_shuffle"] = MERGED
    return after
