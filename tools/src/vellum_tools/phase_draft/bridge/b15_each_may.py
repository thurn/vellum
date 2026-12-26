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
from ..node import Json, Node, Unsupported, tag
from ..registry import EFFECTS, PLAYER_SCOPES, PlayerScope, Reader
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
    "Scry": "scry",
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
# The mark `links` leaves on an offer whose "then each player who drew ... gains" it folded in.
THEN_GAIN = "then_gain"
# The mark `links` leaves on an offer whose "and draw N cards" it folded in.
AND_DRAW = "and_draw"
DREW_ALL: dict[str, object] = {
    "type": "PerformedActionThisWay",
    "relation": {"type": "All"},
    "action": "Draw",
}


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def drew_then_gain(link: Json, following: object) -> bool:
    """Whether `following` is "then each player who drew a card this way gains N life"."""
    if not isinstance(following, dict):
        return False
    node = cast(Json, following)
    eff = b15_each_player.plain(node.get("effect"))
    return (
        link.get("player_scope") == {"type": "All"}
        and tag(link.get("effect")) == "Draw"
        and node.get("player_scope") == DREW_ALL
        and isinstance(eff, dict)
        and tag(eff) == "GainLife"
        and not any(
            node.get(name) for name in ("sub_ability", "optional", "condition")
        )
    )


def discard_hand_then_draw(link: Json, following: object) -> bool:
    """Whether `following` is "and draw N cards" after "each player may discard their hand"."""
    if not isinstance(following, dict):
        return False
    node = cast(Json, following)
    eff = b15_each_player.plain(link.get("effect"))
    sub = b15_each_player.plain(node.get("effect"))
    return (
        link.get("player_scope") == {"type": "All"}
        and isinstance(eff, dict)
        and tag(eff) == "Discard"
        and eff.get("count") == b13_scope.HAND_SIZE
        and isinstance(sub, dict)
        and tag(sub) == "Draw"
        and tag(sub.get("count")) == "Fixed"
        and sub.get("target") == {"type": "Controller"}
        and not any(
            node.get(name)
            for name in ("sub_ability", "player_scope", "optional", "condition")
        )
    )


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
    if link.get("optional") is True and drew_then_gain(link, child):
        body.fields[THEN_GAIN] = cast(Json, child)["effect"]
        return None
    if link.get("optional") is True and discard_hand_then_draw(link, child):
        body.fields[AND_DRAW] = cast(Json, child)["effect"]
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
        if (
            following is not None
            and not yours_for_each(link, following)
            and not drew_then_gain(link, following)
            and not discard_hand_then_draw(link, following)
        ):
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
        verb = VERBS[self.kind]
        if players == "defending_player()":
            said = rf"\bdefending player may {verb}\b"
            if not re.search(said, build.description, re.IGNORECASE):
                raise reject(
                    "ability.optional@player_scope", "the text does not offer it"
                )
            scoped = b13_scope.Scoped(self.kind)
            drafted = scoped.followed(code, build, reader, players)
            build.may_by_other = True
            return f"may({players}, &{drafted})"
        if players not in OFFERED:
            raise reject("ability.optional@player_scope", "an offer to these players")
        who_does = code.take(WHO_DOES) is True
        then_gain = code.take(THEN_GAIN)
        and_draw = code.take(AND_DRAW)
        said = rf"\b{OFFERED[players]} may {verb}\b"
        if not re.search(said, build.description, re.IGNORECASE):
            raise reject("ability.optional@player_scope", "the text does not offer it")
        scope = build.scope
        build.scope = replace(scope, all_players="that_player()")
        try:
            scoped = b13_scope.Scoped(self.kind)
            drafted = scoped.followed(code, build, reader, "that_player()")
            if isinstance(and_draw, dict):
                draw_node = Node(dict(cast(Json, and_draw)), "effect:Draw")
                draw_node.expect("type", "Draw", required=True)
                draw_code = b13_scope.Scoped("Draw").followed(
                    draw_node, build, EFFECTS.reader("Draw"), "that_player()"
                )
                draw_node.finish()
                drafted = f"sequence(&[{drafted}, {draw_code}])"
            gain_code: str | None = None
            if isinstance(then_gain, dict):
                gain_node = Node(dict(cast(Json, then_gain)), "effect:GainLife")
                gain_node.expect("type", "GainLife", required=True)
                gain_code = b13_scope.Scoped("GainLife").followed(
                    gain_node, build, EFFECTS.reader("GainLife"), "that_player()"
                )
                gain_node.finish()
        finally:
            build.scope = scope
        build.may_by_other = True
        if isinstance(and_draw, dict):
            if not re.search(
                rf"\b{OFFERED[players]} may discard their hand and draw \w+ cards?\b",
                build.description,
                re.IGNORECASE,
            ):
                raise reject(
                    "ability.optional@player_scope", "the text differs"
                )
        offer = f"may(that_player(), &{drafted})"
        if gain_code is not None:
            if not re.search(
                r"\bthen each player who drew a card this way gains \d+ life\b",
                build.description,
                re.IGNORECASE,
            ):
                raise reject(
                    "ability.optional@player_scope", "the text differs"
                )
            offer = f"sequence(&[{offer}, if_then(Condition::Did, &{gain_code})])"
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
