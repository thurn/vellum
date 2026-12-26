"""Instructions that each opponent or each player follows.

Phase writes "each opponent loses 1 life" as one instruction with `player_scope`
`Opponent`, and "each player" as `All`. The instructions of `SCOPED` are read with the
scope as their player. Every other effect under a scope stays `Unsupported`, as does
anything that would differ from one player to the next, such as a count of "cards in
their hand" (a discard of the whole hand excepted, which names the hands themselves).

Phase writes a link of a sub-ability chain without a scope both for what the controller
does and, possibly, for what each of those players does. It is read as the controller's
only where the Oracle text says "you [verb]" or the bare imperative.
"""

from __future__ import annotations

import json
import re
from dataclasses import dataclass, replace
from typing import cast

from ..build import Build
from ..node import Json, Node, Unsupported, tag
from ..registry import PLAYER_SCOPES, Reader
from ..targets import filter_of

# The effects a scope's players can follow, by Phase `type`.
SCOPED = (
    "LoseLife",
    "GainLife",
    "Draw",
    "Discard",
    "Mill",
    "Sacrifice",
    "Token",
    "Scry",
)
# The effects an unscoped link may have, and the verb the controller does them with.
CONTROLLERS = {
    "GainLife": "gain",
    "LoseLife": "lose",
    "Draw": "draw",
    "Token": "create",
    "PutCounter": "put",
    "Mill": "mill",
    "Scry": "scry",
    "Surveil": "surveil",
}
# Each `Players` expression, and the words that name it as the subject of a verb.
SUBJECTS = {"each_opponent()": "each opponent", "each_player()": "each player"}
# Ability fields that would apply to each player in turn, which no reader here says.
PER_PLAYER = (
    "duration",
    "else_ability",
    "multi_target",
    "distribute",
    "optional",
    "optional_targeting",
    "optional_player",
    "optional_for",
    "starting_with",
    "repeat_for",
    "repeat_until",
    "unless_pay",
    "player_filter",
)
# Phase's references to the player being done for, or to what that player just did.
THEIRS: re.Pattern[str] = re.compile(r"ScopedPlayer|TrackedSet")
THEY: re.Pattern[str] = re.compile(r"\b(?:they|their|them|that player)\b", re.I)
HAND_SIZE: dict[str, object] = {
    "type": "Ref",
    "qty": {"type": "HandSize", "player": {"type": "ScopedPlayer"}},
}


def refused(field: str, why: str) -> Unsupported:
    return Unsupported(f"{field}: {why}", field)


def theirs(value: object) -> bool:
    return bool(THEIRS.search(json.dumps(value)))


def is_global_amount(value: object) -> bool:
    """Whether an `amount`/`count` is identical for every player (X or controller's zone)."""
    if theirs(value) or not isinstance(value, dict):
        return False
    node = cast(Json, value)
    if node.get("type") != "Ref":
        return False
    qty = node.get("qty")
    if not isinstance(qty, dict):
        return False
    qnode = cast(Json, qty)
    if qnode.get("type") == "Variable" and qnode.get("name") == "X":
        return True
    if qnode.get("type") == "ZoneCardCount" and qnode.get("scope") == "Controller":
        return True
    return False


def their_filter(value: object, build: Build) -> str:
    """Read a `Typed` filter whose `controller` is `ScopedPlayer` (stripped here)."""
    if not isinstance(value, dict):
        raise refused("effect:Sacrifice@theirs", "it differs by player")
    wanted = {**cast(Json, value), "controller": None}
    node = Node(wanted, "Sacrifice.target")
    node.expect("type", "Typed", required=True)
    drafted = filter_of(node, build)
    node.finish()
    return drafted


def follows_controller(link: object, text: str) -> None:
    """Rejects an unscoped link after a scoped one unless the controller certainly does
    it, up to the next link that has a scope of its own."""
    while isinstance(link, dict):
        node = cast(Json, link)
        if node.get("player_scope") is not None:
            return
        effect = cast(Json, node.get("effect") or {})
        kind = str(tag(effect))
        if kind not in CONTROLLERS:
            raise refused(
                f"ability.player_scope@then:{kind}", "a later link that may be theirs"
            )
        if theirs(effect) or theirs(node.get("condition")):
            raise refused(
                "ability.player_scope@then_theirs", "a link that reads theirs"
            )
        if node.get("condition") is not None:
            raise refused("ability.player_scope@then_condition", "a conditional link")
        verb = (
            r"(?:\byou (?:also )?|\band |(?:^|[.:—] |, (?:then )?|\bthen ))"
            rf"{CONTROLLERS[kind]}\b"
        )
        if not re.search(verb, text, re.IGNORECASE | re.MULTILINE):
            raise refused(
                "ability.player_scope@then_wording", "the text does not say you do"
            )
        link = node.get("sub_ability")


def said(build: Build, players: str) -> None:
    """Rejects a scope that the Oracle text does not name as the subject of a verb, such
    as "each opponent who controls no creatures"."""
    subject = (
        rf"\b{SUBJECTS[players]} (?:also )?"
        r"(?:loses|gains|draws|discards|mills|sacrifices|creates|investigates"
        r"|gets|adds)\b"
    )
    if re.search(subject, build.description, re.IGNORECASE):
        return
    # A later link in the same sentence: "Each player exiles ..., then sacrifices ...".
    chained = (
        rf"\b{SUBJECTS[players]} [^.]*?\bthen "
        r"(?:loses|gains|draws|discards|mills|sacrifices|creates|investigates"
        r"|gets|adds)\b"
    )
    if not re.search(chained, build.description, re.IGNORECASE):
        raise refused("ability.player_scope@wording", "the text does not name them")


@dataclass(frozen=True)
class Scoped:
    """How one kind of effect is read for the players of a scope."""

    kind: str

    def check(self, link: Json, following: object, text: str) -> None:
        """What the ability node `link` and the links after it must be for its players to
        follow the instruction."""
        for field in PER_PLAYER:
            if link.get(field) not in (None, False):
                raise refused(f"ability.{field}@player_scope", "for each player")
        if theirs(link.get("condition")):
            raise refused(
                "ability.condition@player_scope", "a condition on each player"
            )
        follows_controller(following, text)

    def read(self, code: Node, build: Build, reader: Reader) -> str:
        players = str(build.scope.all_players)
        drafted = self.followed(code, build, reader, players)
        said(build, players)
        return drafted

    def followed(self, code: Node, build: Build, reader: Reader, players: str) -> str:
        fields = code.fields
        # "You" in a node under a scope is the player the instruction is done for.
        if fields.get("target") == {"type": "Controller"}:
            fields["target"] = None
        if self.kind == "Discard" and fields.get("count") == HAND_SIZE:
            return self.hand(code, build, players)
        if self.kind == "Discard" and isinstance(fields.get("count"), dict):
            cnode = cast(Json, fields["count"])
            if (
                tag(cnode) == "DivideRounded"
                and cnode.get("divisor") == 2
                and cnode.get("rounding") in ("Up", "Down")
                and cnode.get("inner") == HAND_SIZE
            ):
                return self.half_hand(code, build, players, str(cnode["rounding"]))
        if self.kind == "Sacrifice" and theirs(fields):
            return self.sacrifice_theirs(code, build, players)
        if self.kind == "Sacrifice":
            fields["target"] = chooser(fields.get("target"))
        if self.kind == "LoseLife" and theirs(fields):
            return self.lose_life_theirs(code, build, reader, players)
        if theirs(fields):
            raise refused(f"effect:{self.kind}@theirs", "it differs by player")
        for field in ("amount", "count"):
            value = fields.get(field)
            if (
                type(value) is not int
                and value is not None
                and tag(value) != "Fixed"
                and not is_global_amount(value)
            ):
                if THEY.search(build.description):
                    raise refused(f"effect:{self.kind}@theirs", "a count of theirs")
        if self.kind in ("LoseLife", "GainLife") and fields.get("player") == (
            "controller"
        ):
            del fields["player"]
        if self.kind == "Token":
            return tokens(code, build, reader, players)
        return reader(code, build)

    def lose_life_theirs(
        self, code: Node, build: Build, reader: Reader, players: str
    ) -> str:
        """ "Each player loses life equal to [amount of theirs]"."""
        from . import b14_scope

        if players not in SUBJECTS or players not in (
            "each_player()",
            "each_opponent()",
        ):
            raise refused("effect:LoseLife@theirs", "not each player or opponent")
        if code.fields.get("player") == "controller":
            del code.fields["player"]
        scope = build.scope
        build.scope = replace(scope, all_players="that_player()")
        try:
            with b14_scope.each_recipient():
                drafted = reader(code, build)
        finally:
            build.scope = scope
        return f"for_each_player({players}, &{drafted})"

    def sacrifice_theirs(self, code: Node, build: Build, players: str) -> str:
        """ "Each player sacrifices all/half the [permanents] they control"."""
        if players not in ("each_player()", "each_opponent()"):
            raise refused("effect:Sacrifice@theirs", "not each player or opponent")
        target = code.fields.get("target")
        count = code.fields.get("count")
        if not isinstance(target, dict) or tag(target) != "Typed":
            raise refused("effect:Sacrifice@theirs", "it differs by player")
        if cast(Json, target).get("controller") != "ScopedPlayer":
            raise refused("effect:Sacrifice@theirs", "it differs by player")
        # All matching permanents they control.
        if count == {"type": "Ref", "qty": {"type": "ObjectCount", "filter": target}}:
            if not re.search(
                r"\bsacrifices? all [^.]*?\bthey control\b", build.description, re.I
            ):
                raise refused("effect:Sacrifice@theirs", "the text does not say all")
            filtered = their_filter(code.take("target"), build)
            code.take("count")
            return f"for_each_player({players}, &sacrifice(permanents_controlled_by(&Players::ThatPlayer, {filtered})))"
        # Half matching permanents they control, rounded up or down.
        if isinstance(count, dict) and tag(count) == "DivideRounded":
            cnode = cast(Json, count)
            if (
                cnode.get("divisor") == 2
                and cnode.get("rounding") in ("Up", "Down")
                and cnode.get("inner")
                == {"type": "Ref", "qty": {"type": "ObjectCount", "filter": target}}
            ):
                rounding = str(cnode["rounding"])
                want = (
                    r"\bround(?:ed)? up\b"
                    if rounding == "Up"
                    else r"\bround(?:ed)? down\b"
                )
                if not re.search(r"\bhalf\b", build.description, re.I) or not re.search(
                    want, build.description, re.I
                ):
                    raise refused(
                        "effect:Sacrifice@theirs", "half/rounding wording differs"
                    )
                filtered = their_filter(code.take("target"), build)
                code.take("count")
                up = "true" if rounding == "Up" else "false"
                return (
                    f"for_each_player({players}, &sacrifice_half(that_player(), "
                    f"{filtered}, &Amount::Count(&permanents_controlled_by("
                    f"&Players::ThatPlayer, {filtered})), {up}))"
                )
        raise refused("effect:Sacrifice@theirs", "it differs by player")

    def half_hand(self, code: Node, build: Build, players: str, rounding: str) -> str:
        """ "Each player discards half the cards in their hand, rounded up/down"."""
        if players not in ("each_player()", "each_opponent()"):
            raise refused("effect:Discard@theirs", "not each player or opponent")
        want = r"\bround(?:ed)? up\b" if rounding == "Up" else r"\bround(?:ed)? down\b"
        if not re.search(
            r"\bdiscards? half the cards in their hand\b", build.description, re.I
        ) or not re.search(want, build.description, re.I):
            raise refused("effect:Discard@theirs", "half/rounding wording differs")
        code.expect("target", None)
        for field in ("unless_filter",):
            code.expect(field, None)
        filt = code.take("filter")
        if filt not in (
            None,
            {"type": "Typed", "type_filters": [], "controller": None, "properties": []},
        ):
            raise refused("effect:Discard@theirs", "a filtered discard")
        for field in ("self_ref", "random", "up_to"):
            code.expect(field, False)
        code.take("count")
        up = "true" if rounding == "Up" else "false"
        return (
            f"for_each_player({players}, &Effect::Discard {{ player: that_player(), "
            f"count: Amount::Half {{ of: &Amount::Count(&hand_of(&Players::ThatPlayer)), "
            f"round_up: {up} }} }})"
        )

    def hand(self, code: Node, build: Build, players: str) -> str:
        """ "Each player discards their hand"."""
        if not re.search(r"\bdiscards? their hands?\b", build.description):
            raise refused("effect:Discard@theirs", "the text does not say the hand")
        code.expect("target", None)
        for field in ("filter", "unless_filter"):
            code.expect(field, None)
        for field in ("self_ref", "random", "up_to"):
            code.expect(field, False)
        code.take("count")
        return f"discard_cards(hand_of(&{players}))"


def chooser(value: object) -> object:
    """The filter of "[players] sacrifice [permanents] of their choice", without the
    `controller` that only says they are the ones sacrificing."""
    if not isinstance(value, dict):
        return value
    target = cast(Json, value)
    if target.get("controller") != "You":
        return target
    if '"controller"' in json.dumps(target.get("properties", [])):
        raise refused(
            "effect:Sacrifice@theirs", "a property that compares their permanents"
        )
    return {**target, "controller": None}


def tokens(code: Node, build: Build, reader: Reader, players: str) -> str:
    """ "Each player creates a Treasure token": the controller's token, created by each of
    the players instead."""
    if code.fields.get("owner") != {"type": "Controller"}:
        raise refused("effect:Token@owner", "an owner under a scope")
    drafted = reader(code, build)
    made = re.fullmatch(r"(create(?:_tapped)?_tokens\()you\(\)(, .*)", drafted)
    if made is None:
        raise refused("effect:Token@player_scope", "a token effect for each player")
    return f"{made[1]}{players}{made[2]}"


for _kind in SCOPED:
    PLAYER_SCOPES.register(_kind, Scoped(_kind))
