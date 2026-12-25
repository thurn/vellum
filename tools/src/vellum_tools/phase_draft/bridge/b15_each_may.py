""" "Each player may ..." and "each opponent may ...".

`Effect::ForEachPlayer` around an `Effect::May` of "that player": the engine asks everyone in
turn order before anyone acts (CR 101.4). "For each opponent who does, you ..." is
`Condition::Did` inside the same pass. Every other chain after the offer stays refused.

`links` is what `compose` calls before it reads a scoped instruction: it folds the links
that one Vellum instruction says into that instruction.
"""

from __future__ import annotations

import re
from dataclasses import replace
from typing import cast

from ..build import Build
from ..node import Json, Node, Unsupported
from ..registry import PLAYER_SCOPES, PlayerScope, Reader
from . import b13_scope, b15_each_player

# The effects offered, by Phase `type`, and the verb the text offers them with.
VERBS = {
    "Draw": "draw",
    "Discard": "discard",
    "Sacrifice": "sacrifice",
    "Token": "create",
    "GainLife": "gain",
    "LoseLife": "lose",
    "Mill": "mill",
}
OFFERED = {
    "each_player()": "each player",
    "each_opponent()": "each opponent",
    "Players::EachOther(&Players::You)": "each other player",
}
# Ability fields that would change who is offered what, or when.
BESIDE: tuple[str, ...] = tuple(
    name for name in b13_scope.PER_PLAYER if name != "optional"
)
ACCEPTED: dict[str, object] = {
    "type": "Ref",
    "qty": {
        "type": "PlayerCount",
        "filter": {
            "type": "PerformedActionThisWay",
            "relation": {"type": "Opponent"},
            "action": "AcceptedOptionalEffect",
        },
    },
}
# The mark `links` leaves on an offer whose "for each opponent who does" it folded in.
WHO_DOES = "who_does"


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def yours_for_each(link: Json, following: object) -> bool:
    """Whether `following` is "for each opponent who does, you [do the same]"."""
    if not isinstance(following, dict):
        return False
    node = cast(Json, following)
    plain = b15_each_player.plain
    return (
        node.get("repeat_for") == ACCEPTED
        and node.get("repeat_timing") == "SimultaneousInstances"
        and link.get("player_scope") == {"type": "Opponent"}
        and plain(node.get("effect")) == plain(link.get("effect"))
        and not any(
            node.get(name)
            for name in ("sub_ability", "player_scope", "optional", "condition")
        )
    )


def links(body: Node, child: object, players: str | None, value: object) -> object:
    """The link after `body`'s: `child`, or what follows the links that `body` now says."""
    if players is None or not isinstance(value, dict):
        return child
    link = cast(Json, value)
    after = b15_each_player.after_shuffle(link, child)
    if after is not None:
        body.fields["also_graveyard"] = True
        return after
    if link.get("optional") is True and yours_for_each(link, child):
        body.fields[WHO_DOES] = True
        return None
    return child


class Offering:
    """A scoped effect that each of the players may also decline."""

    def __init__(self, kind: str, mandatory: PlayerScope) -> None:
        self.kind = kind
        self.mandatory = mandatory

    def check(self, link: Json, following: object, text: str) -> None:
        if link.get("optional") is not True:
            self.mandatory.check(link, following, text)
            return
        for field in BESIDE:
            if link.get(field) not in (None, False):
                raise reject(f"ability.{field}@player_scope", "for each player")
        if b13_scope.theirs(link.get("condition")):
            raise reject("ability.condition@player_scope", "a condition on each")
        if following is not None and not yours_for_each(link, following):
            raise reject("ability.optional@player_scope", "a chain after the offer")

    def drawn(self, code: Node, build: Build, reader: Reader) -> str:
        """The instruction nobody may decline. "Each player shuffles ..., then draws" names
        the players once for both instructions."""
        players = str(build.scope.all_players)
        then = rf"\b{OFFERED.get(players)} shuffles [^.]*?, then draws\b"
        if self.kind != "Draw" or not re.search(then, build.description, re.IGNORECASE):
            return self.mandatory.read(code, build, reader)
        scoped = b13_scope.Scoped(self.kind)
        return scoped.followed(code, build, reader, players)

    def read(self, code: Node, build: Build, reader: Reader) -> str:
        if not build.optional:
            return self.drawn(code, build, reader)
        players = str(build.scope.all_players)
        if players not in OFFERED:
            raise reject("ability.optional@player_scope", "an offer to these players")
        who_does = code.take(WHO_DOES) is True
        verb = VERBS[self.kind]
        said = rf"\b{OFFERED[players]} may {verb}\b"
        if not re.search(said, build.description, re.IGNORECASE):
            raise reject("ability.optional@player_scope", "the text does not offer it")
        scope = build.scope
        build.scope = replace(scope, all_players="that_player()")
        try:
            scoped = b13_scope.Scoped(self.kind)
            drafted = scoped.followed(code, build, reader, "that_player()")
        finally:
            build.scope = scope
        build.may_by_other = True
        offer = f"may(that_player(), &{drafted})"
        if who_does:
            yours = rf"\bfor each opponent who does, you {verb}\b"
            if not re.search(yours, build.description, re.IGNORECASE):
                raise reject("ability.repeat_for@player_scope", "the text differs")
            if drafted.count("that_player()") != 1:
                raise reject("ability.repeat_for@player_scope", "it reads the player")
            mine = drafted.replace("that_player()", "you()")
            offer = f"sequence(&[{offer}, if_then(Condition::Did, &{mine})])"
        return f"for_each_player({players}, &{offer})"


for _kind in VERBS:
    PLAYER_SCOPES.readers[_kind] = Offering(_kind, PLAYER_SCOPES.reader(_kind))
